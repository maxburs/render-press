//! What timelines and flame charts share: which columns say when each span
//! starts and ends, and colors with fixed meanings for common states.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::names;
use super::pick::{Flag, Picker, Rule};
use super::report::{ColumnUse, Role};
use super::times::Calendar;
use super::types::{Kind, TypedColumn, spelled};
use super::{Error, Zone};

/// Values without a fixed meaning that get colors of their own, longest
/// first; the rest share one color.
pub(crate) const PALETTE: usize = 7;
/// The most colors `--explain` lists.
pub(crate) const LISTED_COLORS: usize = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(crate) enum End {
    Column {
        column: String,
    },
    Duration {
        column: String,
    },
    /// Each state lasts until the lane's next change.
    Changes,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Key {
    pub(crate) value: String,
    pub(crate) meaning: Meaning,
}

/// What a value's color says. Common states have fixed meanings; other
/// values get the palette in turn, and values past it share one color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Meaning {
    Good,
    Off,
    Bad,
    Unknown,
    Palette(usize),
    Other,
}

impl Meaning {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Meaning::Good => "good",
            Meaning::Off => "off",
            Meaning::Bad => "bad",
            Meaning::Unknown => "unknown",
            Meaning::Palette(_) => "palette",
            Meaning::Other => "other",
        }
    }
}

/// The fixed meaning of a common state, if it has one.
pub(crate) fn meaning_of(value: &str) -> Option<Meaning> {
    let value = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    Some(match value.as_str() {
        "on" | "ok" | "okay" | "success" | "succeeded" | "successful" | "pass" | "passed"
        | "passing" | "home" | "open" | "up" | "online" | "healthy" => Meaning::Good,
        "off" | "closed" | "not_home" | "away" | "idle" | "standby" | "inactive" | "disabled"
        | "skipped" | "canceled" | "cancelled" | "stopped" => Meaning::Off,
        "unavailable" | "error" | "errored" | "failed" | "failure" | "fail" | "failing"
        | "down" | "offline" | "unhealthy" | "critical" | "timeout" | "timed_out" | "crashed"
        | "broken" => Meaning::Bad,
        "unknown" | "null" | "none" | "(none)" | "pending" => Meaning::Unknown,
        _ => return None,
    })
}

/// Orders the color values by their total time, longest first, and gives
/// each a meaning. `totals` maps an index into `values` to its total.
/// Returns the keys, and where each value's index went.
pub(crate) fn order_keys(
    totals: &HashMap<usize, f64>,
    values: &[String],
) -> (Vec<Key>, HashMap<usize, usize>) {
    let mut order: Vec<usize> = totals.keys().copied().collect();
    order.sort_by(|&a, &b| {
        totals[&b]
            .total_cmp(&totals[&a])
            .then_with(|| natural_cmp(&values[a], &values[b]))
    });
    let mut palette = 0;
    let keys = order
        .iter()
        .map(|&v| {
            let meaning = meaning_of(&values[v]).unwrap_or_else(|| {
                palette += 1;
                if palette <= PALETTE {
                    Meaning::Palette(palette - 1)
                } else {
                    Meaning::Other
                }
            });
            Key {
                value: values[v].clone(),
                meaning,
            }
        })
        .collect();
    let index = order.iter().enumerate().map(|(k, &v)| (v, k)).collect();
    (keys, index)
}

/// Compares names with their runs of digits as numbers, so `switch_2`
/// comes before `switch_10`.
pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a, b);
    loop {
        let digits = |s: &str| s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        match (a.chars().next(), b.chars().next()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (na, nb) = (digits(a), digits(b));
                let (da, db) = (
                    a[..na].trim_start_matches('0'),
                    b[..nb].trim_start_matches('0'),
                );
                let order = da.len().cmp(&db.len()).then_with(|| da.cmp(db));
                if order != Ordering::Equal {
                    return order;
                }
                (a, b) = (&a[na..], &b[nb..]);
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(&y);
                }
                (a, b) = (&a[x.len_utf8()..], &b[y.len_utf8()..]);
            }
        }
    }
}

/// How each span ends.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Ends {
    Column(usize),
    /// A duration column.
    Duration(usize),
    Changes,
}

impl Ends {
    /// Row `r`'s end in milliseconds, for a span starting at `start`.
    pub(crate) fn at(self, cols: &[TypedColumn], r: usize, start: f64) -> Option<f64> {
        match self {
            Ends::Column(i) => cols[i].values[r].map(|v| v / 1000.0),
            Ends::Duration(i) => cols[i].values[r].map(|nanos| start + nanos / 1e6),
            Ends::Changes => None,
        }
    }

    /// Whether row `r`, starting at `start`, ends before it starts: its end
    /// is earlier, or its length is negative, however short.
    pub(crate) fn early(self, cols: &[TypedColumn], r: usize, start: f64) -> bool {
        match self {
            Ends::Duration(i) => cols[i].values[r].is_some_and(|length| length < 0.0),
            _ => self.at(cols, r, start).is_some_and(|end| end < start),
        }
    }

    /// Row `r`'s end or duration doesn't fit its column's type, so where
    /// its span ends isn't known. An empty one means it's still going.
    pub(crate) fn misfit(self, cols: &[TypedColumn], r: usize) -> bool {
        match self {
            Ends::Column(i) | Ends::Duration(i) => cols[i].misfit(r),
            Ends::Changes => false,
        }
    }

    pub(crate) fn end(self, cols: &[TypedColumn]) -> End {
        match self {
            Ends::Column(i) => End::Column {
                column: cols[i].name.clone(),
            },
            Ends::Duration(i) => End::Duration {
                column: cols[i].name.clone(),
            },
            Ends::Changes => End::Changes,
        }
    }

    /// How a chart shows its times. Where only one of the start and end
    /// columns has offsets, the other's times are read as local times in
    /// `zone`, so both hold instants. Fails if only one has dates, or neither
    /// does and their offsets differ.
    pub(crate) fn calendar(
        self,
        cols: &mut [TypedColumn],
        start: usize,
        zone: &Zone,
    ) -> Result<Calendar, String> {
        let from = cols[start].calendar.clone();
        let Ends::Column(end) = self else {
            return Ok(from);
        };
        // Ends pass midnight when starts do, or their row is left out, which
        // has its own warning.
        cols[end].caveats.midnight = None;
        let to = cols[end].calendar.clone();
        if from == to {
            return Ok(from);
        }
        let (written, calendar) = match (&from, &to) {
            (Calendar::Written, Calendar::Zone(_)) => (start, to),
            (Calendar::Zone(_), Calendar::Written) => (end, from),
            _ => {
                let (from_name, to_name) = (&cols[start].name, &cols[end].name);
                return Err(match (from.has_dates(), to.has_dates()) {
                    (true, _) => format!(
                        "{from_name} has dates and {to_name} doesn't: add dates to {to_name}"
                    ),
                    (_, true) => format!(
                        "{to_name} has dates and {from_name} doesn't: add dates to {from_name}"
                    ),
                    _ => format!(
                        "{from_name} and {to_name} have different offsets from UTC, \
                         and no dates to convert them with: add dates to both"
                    ),
                });
            }
        };
        let column = &mut cols[written];
        column.caveats.local = column.values.iter().flatten().count();
        for v in column.values.iter_mut().flatten() {
            *v = zone.instant(*v as i64) as f64;
        }
        column.calendar = calendar.clone();
        Ok(calendar)
    }
}

/// Why there's nothing to draw when every row was left out, some of them for
/// a start or end that doesn't fit its column's type.
pub(crate) fn nothing_fits(some_end_early: bool) -> String {
    let early = if some_end_early {
        ", or ends before it starts"
    } else {
        ""
    };
    format!("nothing to draw: every row has a start or end that can't be read{early}")
}

/// The roles that say when spans start and end.
pub(crate) trait SpanRole: Role {
    const START: Self;
    const END: Self;
    const DURATION: Self;
}

/// The flags for the time columns.
pub(crate) fn time_flags<R: SpanRole>(
    start: Option<&str>,
    end: Option<&str>,
    duration: Option<&str>,
) -> Vec<Flag<R>> {
    vec![
        Flag::new(R::START, "start", start).takes(&[Kind::Datetime], "a datetime"),
        Flag::new(R::END, "end", end).takes(&[Kind::Datetime], "a datetime"),
        Flag::new(R::DURATION, "duration", duration).takes(&[Kind::Duration], "a duration"),
    ]
}

/// The error when no column can be the start.
pub(crate) fn no_start<R: SpanRole>(pick: &Picker<R>, cols: &[TypedColumn]) -> Error {
    let mut message = "nothing to draw: no datetime column for the start; use --start".to_owned();
    let number = Rule::of(&[Kind::Number, Kind::Duration], "a number").unless_named(names::is_id);
    let named = (number.clone()).that(|c| names::is_start(&c.name) || names::is_time(&c.name));
    let first = |rule: &Rule<R>, unix: fn(&TypedColumn) -> Option<&'static str>| {
        let mut columns = pick.matching(rule).into_iter().map(|i| &cols[i]);
        columns.find_map(|c| Some(spelled(&c.name, unix(c)?)))
    };
    let flag =
        first(&named, TypedColumn::unix_type).or_else(|| first(&number, TypedColumn::unix_by_size));
    if let Some(flag) = flag {
        message.push_str(&format!(", or for Unix times, --type, as in {flag}"));
    }
    pick.fail(message)
}

/// Picks the start column, if there's a datetime for it, and how spans end.
///
/// An interval needs an end named like one, or a duration. Otherwise the
/// rows are state changes, as with Home Assistant's last_changed and
/// last_updated, where neither is an end.
///
/// Times with no date only start spans that end at one, or where no others
/// can, so `date` starts them rather than `time`.
pub(crate) fn pick_times<R: SpanRole>(
    pick: &mut Picker<R>,
    cols: &[TypedColumn],
    is_length: fn(&TypedColumn) -> bool,
) -> Result<(Option<usize>, Ends), Error> {
    let duration_given = !pick.given(R::DURATION).is_empty();
    if duration_given && !pick.given(R::END).is_empty() {
        return Err(pick.fail("give --end or --duration, not both".to_owned()));
    }
    let datetime = Rule::of(&[Kind::Datetime], "a datetime");
    let named_end = datetime
        .clone()
        .named(names::is_end, "an end")
        .leaving(R::START, &datetime);
    // An offset, such as `end_ms`, isn't a length, but `time_to_complete` is.
    let duration = Rule::of(&[Kind::Duration], "a duration")
        .that(|c| !c.text_quantity() || !names::is_state(&c.name))
        .that(is_length)
        .unless_named(names::is_id)
        .that(|c| {
            names::is_length(&c.name) || !(names::is_start(&c.name) || names::is_end(&c.name))
        });
    let end = if duration_given {
        None
    } else {
        pick.first(R::END, &[named_end])
    };
    let ends = if let Some(i) = end {
        Ends::Column(i)
    } else if let Some(i) = pick.first(R::DURATION, &[duration]) {
        Ends::Duration(i)
    } else {
        Ends::Changes
    };

    // Clocks in `end` can't stand in for a missing start.
    let datetime = datetime.that(|c| !(c.is_undated() && names::is_end(&c.name)));
    let alike = match ends {
        Ends::Column(i) if cols[i].is_undated() => datetime.clone().that(TypedColumn::is_undated),
        _ => datetime.clone().that(|c| !c.is_undated()),
    };
    let mut starts = vec![
        alike.clone().named(names::is_start, "a start"),
        datetime.clone().named(names::is_start, "a start"),
        alike.clone().named(names::is_time, "a time"),
        alike,
        datetime.clone(),
    ];
    if matches!(ends, Ends::Changes) {
        starts.insert(0, datetime.named(names::is_change, "a change"));
    }
    Ok((pick.first(R::START, &starts), ends))
}

/// `date's 2 dates are drawn over one day, as start has no date: …`, if the
/// chart doesn't use a column of dates that would tell its days apart.
pub(crate) fn dates_warning<R: Role>(
    cols: &[TypedColumn],
    start: usize,
    columns: &[ColumnUse<R>],
) -> Option<String> {
    let start = Some(&cols[start]).filter(|c| c.is_undated())?;
    let unused = cols.iter().zip(columns);
    unused
        .filter(|(c, used)| used.role.ignored().is_some() && c.kind == Kind::Datetime)
        .find_map(|(c, _)| {
            let times: HashSet<i64> = c.values.iter().flatten().map(|&t| t as i64).collect();
            let dates_only = times
                .iter()
                .all(|&t| c.calendar.starts_day(t as f64 / 1000.0));
            (dates_only && times.len() > 1).then(|| {
                format!(
                    "{}'s {} dates are drawn over one day, as {} has no date: \
                     combine the two columns to keep them apart",
                    c.name,
                    times.len(),
                    start.name
                )
            })
        })
}

/// A column named like a state, whose values color the spans.
pub(crate) fn state<R>() -> Rule<R> {
    Rule::of(
        &[
            Kind::String,
            Kind::Number,
            Kind::Bool,
            Kind::Duration,
            Kind::Filesize,
            Kind::Percent,
        ],
        "a column",
    )
    .named(names::is_state, "a state")
    .that(|c| !matches!(c.kind, Kind::Duration | Kind::Filesize) || c.text_quantity())
    .unless_named(names::is_id)
    .as_written()
}

impl End {
    /// `; add dates if they pass midnight`, for rows that end before they
    /// start, whose times have no date.
    pub(crate) fn add_dates(&self, calendar: &Calendar) -> &'static str {
        match self {
            End::Column { .. } if !calendar.has_dates() => "; add dates if they pass midnight",
            _ => "",
        }
    }

    /// Where the first of `count` rows that end before they start is, with
    /// how to draw them if their times have no date.
    pub(crate) fn early_place(
        &self,
        count: usize,
        first: Option<&str>,
        calendar: &Calendar,
    ) -> String {
        first_place(count, first) + self.add_dates(calendar)
    }
}

/// `, on line 4`, or `, first on line 4` for the first of several rows, for
/// a warning about them. A plan saved by an older `render` doesn't say.
fn first_place(count: usize, first: Option<&str>) -> String {
    match first {
        Some(place) if count == 1 => format!(", {place}"),
        Some(place) => format!(", first {place}"),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_sort_with_numbers_in_order() {
        let mut names = vec!["switch_10", "switch_2", "light", "switch_1", "switch_02x"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            names,
            ["light", "switch_1", "switch_2", "switch_02x", "switch_10"]
        );
    }
}
