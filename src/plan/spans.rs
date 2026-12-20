//! What timelines and flame charts share: which columns say when each span
//! starts and ends, and colors with fixed meanings for common states.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::names;
use super::typed::{Caveats, Kind, TypedColumn};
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
    /// A duration column, and the nanoseconds in its unit.
    Duration(usize, f64),
    Changes,
}

impl Ends {
    pub(crate) fn column(self) -> Option<usize> {
        match self {
            Ends::Column(i) | Ends::Duration(i, _) => Some(i),
            Ends::Changes => None,
        }
    }

    /// Row `r`'s end in milliseconds, for a span starting at `start`.
    pub(crate) fn at(self, cols: &[TypedColumn], r: usize, start: f64) -> Option<f64> {
        match self {
            Ends::Column(i) => cols[i].values[r].map(|v| v / 1000.0),
            Ends::Duration(i, unit) => cols[i].values[r].map(|d| start + d * unit / 1e6),
            Ends::Changes => None,
        }
    }

    pub(crate) fn end(self, cols: &[TypedColumn]) -> End {
        match self {
            Ends::Column(i) => End::Column {
                column: cols[i].name.clone(),
            },
            Ends::Duration(i, _) => End::Duration {
                column: cols[i].name.clone(),
            },
            Ends::Changes => End::Changes,
        }
    }

    /// Whether times are shown as written: the start, and an end column if
    /// there is one, have no offsets.
    pub(crate) fn naive(self, cols: &[TypedColumn], start: usize) -> bool {
        cols[start].naive && !matches!(self, Ends::Column(i) if !cols[i].naive)
    }

    /// When only one of the start and end columns has offsets, reads the
    /// other's times as local times in `zone`, so both hold instants.
    pub(crate) fn match_offsets(self, cols: &mut [TypedColumn], start: usize, zone: &Zone) {
        let Ends::Column(end) = self else { return };
        if cols[start].naive == cols[end].naive {
            return;
        }
        let naive = if cols[start].naive { start } else { end };
        cols[naive].caveats.local = cols[naive].values.iter().flatten().count();
        for v in cols[naive].values.iter_mut().flatten() {
            *v = zone.instant(*v as i64) as f64;
        }
        cols[naive].naive = false;
    }

    /// The zone a chart's times are shown in, or `None` to show them as
    /// written.
    pub(crate) fn zone(self, cols: &[TypedColumn], start: usize, zone: &Zone) -> Option<Zone> {
        (!self.naive(cols, start)).then(|| zone.clone())
    }
}

/// The time columns the user gave, checked.
pub(crate) struct GivenTimes {
    pub(crate) start: Option<usize>,
    pub(crate) end: Option<usize>,
    /// The column, and the nanoseconds in its unit.
    pub(crate) duration: Option<(usize, f64)>,
}

/// `a datetime column`, `an empty column`: what a column holds, for errors.
pub(crate) fn a_kind(c: &TypedColumn) -> String {
    match c.kind {
        Kind::Empty => "an empty column".to_owned(),
        k => format!("a {} column", k.name()),
    }
}

/// Checks the time columns given: a start and an end are datetimes, and a
/// duration is a duration, or a number with a unit in its name.
pub(crate) fn check_times(
    cols: &[TypedColumn],
    start: Option<usize>,
    end: Option<usize>,
    duration: Option<usize>,
    fail: &dyn Fn(String) -> Error,
) -> Result<GivenTimes, Error> {
    for (flag, i) in [("start", start), ("end", end)] {
        if let Some(i) = i
            && cols[i].kind != Kind::Datetime
        {
            return Err(fail(format!(
                "--{flag} {} is {}, not a datetime",
                cols[i].name,
                a_kind(&cols[i])
            )));
        }
    }
    let duration = match duration {
        None => None,
        Some(i) => Some(match cols[i].kind {
            Kind::Duration => (i, 1.0),
            Kind::Number => {
                let unit = names::duration_unit(&cols[i].name).ok_or_else(|| {
                    fail(format!(
                        "--duration {0} is a number with no unit in its name; name it like {0}_s, or make it a duration",
                        cols[i].name
                    ))
                })?;
                (i, unit)
            }
            _ => {
                return Err(fail(format!(
                    "--duration {} is {}, not a duration or number",
                    cols[i].name,
                    a_kind(&cols[i])
                )));
            }
        }),
    };
    Ok(GivenTimes {
        start,
        end,
        duration,
    })
}

/// The start column, if there's a datetime for it, and how spans end, from
/// the columns given and the `free` ones: those no flag named.
///
/// An interval needs an end named like one, or a duration. Otherwise the
/// rows are state changes, as with Home Assistant's last_changed and
/// last_updated, where neither is an end.
pub(crate) fn choose_times(
    cols: &[TypedColumn],
    given: &GivenTimes,
    free: impl Fn(usize) -> bool,
) -> (Option<usize>, Ends) {
    let kind = |i: usize| cols[i].kind;
    let all = || 0..cols.len();
    let datetimes: Vec<usize> = all()
        .filter(|&i| kind(i) == Kind::Datetime)
        .filter(|&i| free(i))
        .collect();
    let end = if let Some(i) = given.end {
        Ends::Column(i)
    } else if let Some((i, unit)) = given.duration {
        Ends::Duration(i, unit)
    } else {
        let room_for_start = given.start.is_some() || datetimes.len() > 1;
        let named_end = datetimes
            .iter()
            .copied()
            .find(|&i| names::is_end(&cols[i].name))
            .filter(|_| room_for_start);
        let duration = || {
            all()
                .filter(|&i| free(i))
                .filter(|&i| !names::is_id(&cols[i].name))
                .find_map(|i| match kind(i) {
                    Kind::Duration => Some((i, 1.0)),
                    Kind::Number => names::duration_unit(&cols[i].name).map(|unit| (i, unit)),
                    _ => None,
                })
        };
        match (named_end, duration()) {
            (Some(i), _) => Ends::Column(i),
            (None, Some((i, unit))) => Ends::Duration(i, unit),
            (None, None) => Ends::Changes,
        }
    };
    let changes = matches!(end, Ends::Changes);
    let end_col = end.column();

    let start = given.start.or_else(|| {
        let candidates: Vec<usize> = datetimes
            .iter()
            .copied()
            .filter(|&i| Some(i) != end_col)
            .collect();
        let named =
            |like: fn(&str) -> bool| candidates.iter().copied().find(|&i| like(&cols[i].name));
        let preferred = if changes {
            named(names::is_change).or_else(|| named(names::is_start))
        } else {
            named(names::is_start)
        };
        preferred
            .or_else(|| named(names::is_time))
            .or(candidates.first().copied())
    });
    (start, end)
}

/// Why a column no role took was left out.
pub(crate) fn why_ignored(c: &TypedColumn) -> &'static str {
    if names::is_id(&c.name) && c.kind != Kind::String {
        return "named like an ID";
    }
    match c.kind {
        Kind::String if c.unique() => "unique labels",
        Kind::String if c.distinct == 1 => "one value",
        Kind::Datetime => "another datetime",
        Kind::Nested | Kind::Mixed | Kind::Empty => c.kind.name(),
        _ => "not needed",
    }
}

/// Whether a column kept as text by a few words could have been a time or
/// a duration, and so is worth a warning.
pub(crate) fn almost_warning(column: &str, caveats: &Caveats) -> Option<String> {
    let almost = caveats.almost.as_ref()?;
    (almost.kind == Kind::Datetime || names::duration_unit(column).is_some())
        .then(|| almost.warning(column))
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
