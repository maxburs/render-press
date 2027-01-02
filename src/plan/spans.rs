//! What timelines and flame charts share: which columns say when each span
//! starts and ends, and colors with fixed meanings for common states.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::counting::Counting;
use super::names;
use super::pick::{Flag, Picker, Rule};
use super::report::{ColumnUse, MOST_LISTED, Role};
use super::times::Calendar;
use super::types::{Kind, TypedColumn, go_together, is_stamp, spelled, spelled_flag};
use super::{Error, Zone};
use crate::kit::table::Places;

/// Values without a fixed meaning that get colors of their own, longest
/// first; the rest share one color.
pub(crate) const PALETTE: usize = 7;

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
    /// What `--explain` calls it. A palette color only tells values apart.
    fn name(self) -> Option<&'static str> {
        match self {
            Meaning::Good => Some("good"),
            Meaning::Off => Some("off"),
            Meaning::Bad => Some("bad"),
            Meaning::Unknown => Some("unknown"),
            Meaning::Palette(_) => None,
            Meaning::Other => Some("other"),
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

/// Adds the color values to `--explain`'s output, if there are any: what
/// each one's color means, if anything, and how many spans have it. `spans`
/// has an index into `keys` for each span.
pub(crate) fn explain_colors(
    keys: &[Key],
    spans: impl Iterator<Item = Option<usize>>,
    out: &mut Map<String, Value>,
) {
    let mut counts = vec![0; keys.len()];
    spans.flatten().for_each(|key| counts[key] += 1);
    let colors: Vec<Value> = (keys.iter().zip(counts).take(MOST_LISTED))
        .map(|(key, spans)| {
            let mut color = Map::new();
            color.insert("value".into(), json!(key.value));
            if let Some(meaning) = key.meaning.name() {
                color.insert("meaning".into(), json!(meaning));
            }
            color.insert("spans".into(), json!(spans));
            color.into()
        })
        .collect();
    if keys.len() > colors.len() {
        out.insert("colors_not_listed".into(), json!(keys.len() - colors.len()));
    }
    if !colors.is_empty() {
        out.insert("colors".into(), colors.into());
    }
}

/// Compares names with their runs of digits as numbers, so `switch_2`
/// comes before `switch_10`. Only the same name is equal, as names kept in a
/// hash map come in a different order each run.
pub(crate) fn natural_cmp(left: &str, right: &str) -> Ordering {
    let (mut a, mut b) = (left, right);
    loop {
        let digits = |s: &str| s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        match (a.chars().next(), b.chars().next()) {
            (None, None) => return left.cmp(right),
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

/// Row `r`'s start or end in milliseconds: since 1970, or an offset since
/// the run started.
pub(crate) fn time(c: &TypedColumn, r: usize) -> Option<f64> {
    Some(c.values[r]? / per_ms(c))
}

/// How many of a column's times are in a millisecond: datetimes are in
/// microseconds, and durations in nanoseconds.
fn per_ms(c: &TypedColumn) -> f64 {
    if c.kind == Kind::Duration { 1e6 } else { 1e3 }
}

impl Ends {
    /// Row `r`'s end in milliseconds, for a span that starts at its time in
    /// the column `start`.
    ///
    /// A length is added in the start's own unit, which is exact where
    /// milliseconds wouldn't be, so a span that starts where another ends
    /// doesn't overlap it.
    pub(crate) fn at(self, cols: &[TypedColumn], r: usize, start: usize) -> Option<f64> {
        match self {
            Ends::Column(i) => time(&cols[i], r),
            Ends::Duration(i) => {
                let per_ms = per_ms(&cols[start]);
                let length = cols[i].values[r]? / (1e6 / per_ms);
                Some((cols[start].values[r]? + length) / per_ms)
            }
            Ends::Changes => None,
        }
    }

    /// Whether row `r` ends before it starts: its end is earlier, or its
    /// length is negative, however short.
    pub(crate) fn early(self, cols: &[TypedColumn], r: usize, start: usize) -> bool {
        match self {
            Ends::Duration(i) => cols[i].values[r].is_some_and(|length| length < 0.0),
            _ => (self.at(cols, r, start).zip(time(&cols[start], r)))
                .is_some_and(|(end, start)| end < start),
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

    /// The title of an axis of offsets, without the units its columns are
    /// named with, as the axis may use another: `start → end` for `start_ms`
    /// and `end_ms`. None if it's the same with them.
    fn title_without_units(self, cols: &[TypedColumn], start: usize) -> Option<String> {
        let title = |i: usize| cols[i].name_without_unit().to_owned();
        let end = match self {
            Ends::Column(i) => End::Column { column: title(i) },
            Ends::Duration(i) => End::Duration { column: title(i) },
            Ends::Changes => End::Changes,
        };
        let short = end.title(&title(start));
        let same = match self {
            Ends::Column(i) | Ends::Duration(i) => title(i) == title(start),
            Ends::Changes => false,
        };
        (!same && short != self.end(cols).title(&cols[start].name)).then_some(short)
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
        if cols[end].values.iter().all(Option::is_none) {
            // Every span is still going.
            cols[end].calendar = from.clone();
        }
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

/// How a plan of spans shows its times, which it keeps in milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "expected a known time zone and a format, or a unit of durations"
)]
pub(crate) enum Times {
    /// Since 1970-01-01.
    Datetimes {
        #[serde(rename = "zone", default)]
        calendar: Calendar,
        /// The strftime format of the tick labels.
        format: String,
    },
    /// Since something the table doesn't say, such as the start of a run.
    Offsets {
        #[serde(flatten)]
        counting: Counting,
        /// The axis's title, if it's not the columns' whole names.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        axis_title: Option<String>,
    },
}

impl Times {
    /// How times from `first` to `last` are shown. `calendar` is the start
    /// and end columns', and `dates_only` says every datetime starts a day.
    pub(crate) fn new(
        cols: &[TypedColumn],
        (start, ends): (usize, Ends),
        calendar: Calendar,
        (first, last): (f64, f64),
        dates_only: bool,
    ) -> Times {
        if cols[start].kind == Kind::Duration {
            let counting = Counting::over(first * 1e6, last * 1e6);
            return Times::Offsets {
                counting: Counting {
                    from: counting.from.map(|_| first),
                    ..counting
                },
                axis_title: ends.title_without_units(cols, start),
            };
        }
        Times::Datetimes {
            format: calendar.format(last - first, dates_only).to_owned(),
            calendar,
        }
    }

    /// How datetimes are shown. Offsets have no zone, and are never dates.
    pub(crate) fn calendar(&self) -> &Calendar {
        match self {
            Times::Datetimes { calendar, .. } => calendar,
            Times::Offsets { .. } => &Calendar::Written,
        }
    }

    /// The axis's title before its zone or unit: `start → end`.
    pub(crate) fn axis_title(&self, start: &str, end: &End) -> String {
        match self {
            Times::Offsets {
                axis_title: Some(title),
                ..
            } => title.clone(),
            _ => end.title(start),
        }
    }

    /// The zone `times` are shown in, unless they're offsets or dates.
    pub(crate) fn zone_name(&self, times: impl Iterator<Item = f64>) -> Option<String> {
        match self {
            Times::Datetimes { calendar, .. } => calendar.zone_name(times),
            Times::Offsets { .. } => None,
        }
    }
}

/// Why every row was left out, so there's nothing to draw.
#[derive(Debug, Default)]
pub(crate) struct LeftOut<'a> {
    /// Some have a start or end that doesn't fit its column's type.
    pub(crate) misfits: bool,
    /// Some end before they start.
    pub(crate) early: bool,
    /// The columns that some have nothing in.
    pub(crate) without: Vec<&'a str>,
}

/// The error when every row was left out.
pub(crate) fn nothing_to_draw(
    chart: &'static str,
    cols: &[TypedColumn],
    start: usize,
    end: &End,
    calendar: &Calendar,
    rows: &LeftOut,
) -> Error {
    let start = &cols[start];
    let why = match &rows.without[..] {
        [one] if !rows.misfits && !rows.early => format!("no row has a {one}"),
        without if !rows.misfits && !rows.early => {
            format!("no row has both a {}", without.join(" and a "))
        }
        without => {
            let misfits = "has a start or end that can't be read".to_owned();
            let early = format!("ends before it starts{}", end.add_dates(calendar));
            let mut why: Vec<String> = (rows.misfits.then_some(misfits).into_iter())
                .chain(without.iter().map(|name| format!("has no {name}")))
                .chain(rows.early.then_some(early))
                .collect();
            if let [_, .., last] = &mut why[..] {
                last.insert_str(0, "or ");
            }
            format!("every row {}", why.join(", "))
        }
    };
    let message = format!("nothing to draw: {why}");
    if rows.misfits {
        return Error::about(cols, chart, message);
    }
    let placeholders = start.caveats.placeholders.as_ref();
    let warning = (placeholders.filter(|_| rows.without.contains(&start.name.as_str())))
        .map(|p| p.placeholders_warning(&start.name));
    Error {
        warnings: warning.into_iter().collect(),
        ..Error::new(chart, message)
    }
}

/// The kinds a start or an end can be. Durations are offsets, which count from
/// when a run started.
const TIMES: &[Kind] = &[Kind::Datetime, Kind::Duration];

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
        Flag::new(R::START, start).takes(TIMES, "a datetime or a duration"),
        Flag::new(R::END, end).takes(TIMES, "a datetime or a duration"),
        Flag::new(R::DURATION, duration).takes(&[Kind::Duration], "a duration"),
    ]
}

/// Named like when something starts, for an offset. One named like a length,
/// such as `time_to_start_ms`, isn't.
fn starts_offsets(name: &str) -> bool {
    (names::is_start(name) || is_stamp(name)) && !names::is_length(name)
}

fn ends_offsets(name: &str) -> bool {
    names::is_end(name) && !names::is_length(name)
}

/// What spans start and end at.
pub(crate) struct Settled {
    /// A datetime, or a duration for offsets.
    kind: Kind,
    /// The start and end to draw, if it took both to say so.
    pair: Option<[usize; 2]>,
    /// The columns that would have made it the other kind if all their values
    /// fit.
    left_out: Vec<usize>,
}

/// A kind for starts and ends, and what said so.
struct Decided {
    kind: Kind,
    /// The column that the others are like.
    like: usize,
    /// The start and end it took, which `like` is one of.
    pair: Option<[usize; 2]>,
}

impl Decided {
    fn by(kind: Kind, like: usize) -> Decided {
        Decided {
            kind,
            like,
            pair: None,
        }
    }

    fn by_pair(kind: Kind, like: usize, pair: [usize; 2]) -> Decided {
        Decided {
            kind,
            like,
            pair: Some(pair),
        }
    }

    fn columns(&self) -> Vec<usize> {
        self.pair.map_or_else(|| vec![self.like], Vec::from)
    }
}

/// Decides whether spans start and end at datetimes or at offsets, and reads
/// the columns whose values don't say which as the same kind. Fails if the
/// flags give one of each.
///
/// A datetime named like a start makes them datetimes. Otherwise a duration
/// named like one makes them offsets, if another is named like an end or
/// there are no datetimes, so `cold_start_ms` beside `timestamp` doesn't.
/// Clocks in both a start and an end settle it between them, unless another
/// start and end have dates.
pub(crate) fn settle<R: SpanRole>(
    chart: &'static str,
    cols: &mut [TypedColumn],
    flags: &[Flag<R>],
    zone: &Zone,
    places: &Places,
) -> Result<Settled, Error> {
    let name = |i: usize| cols[i].name.as_str();
    let given = |role: R| (0..cols.len()).find(|&i| flags.iter().any(|f| f.gives(&role, name(i))));
    let free: Vec<usize> = (0..cols.len())
        .filter(|&i| !flags.iter().any(|f| f.reserves(name(i))))
        .collect();
    let named = |like: fn(&str) -> bool| free.iter().copied().filter(move |&i| like(name(i)));
    let is = |i: usize, kind: Kind| {
        cols[i].kind == kind && !cols[i].undecided && cols[i].unclear_clock().is_none()
    };
    let settled = |i: &usize| TIMES.iter().any(|&kind| is(*i, kind));

    let (start, end) = (given(R::START), given(R::END));
    let (from, to) = (start.filter(settled), end.filter(settled));
    if let (Some(from), Some(to)) = (from, to)
        && cols[from].kind != cols[to].kind
    {
        let message = mixed(("--start ", &cols[from]), ("--end ", &cols[to]));
        return Err(Error::about(cols, chart, message));
    }

    // Those named like a start are likelier than stamps, such as `ts_ms`.
    let starts = start.map_or_else(
        || {
            let (starts, stamps): (Vec<usize>, Vec<usize>) =
                named(starts_offsets).partition(|&i| names::is_start(name(i)));
            [starts, stamps].concat()
        },
        |i| vec![i],
    );
    let timed = given(R::DURATION).is_some();
    let ends = match end {
        Some(i) => vec![i],
        None if timed => Vec::new(),
        None => named(ends_offsets).collect(),
    };
    // With the start given, only an end can say it's something else. With the
    // length given, no end can.
    let others = match start {
        Some(_) => ends.clone(),
        None => (free.iter().copied())
            .filter(|&i| !(timed && names::is_end(name(i))))
            .collect(),
    };
    // What the times are, and the columns that say so, the surest first.
    let decide = |usable: fn(&TypedColumn) -> bool| -> Option<Decided> {
        let is = |i: usize, kind: Kind| usable(&cols[i]) && is(i, kind);
        let recording = |i: usize| usable(&cols[i]) && cols[i].starts_recording();
        let clocks = |i: usize| usable(&cols[i]) && cols[i].undecided_clocks();
        let offset = |i: usize| is(i, Kind::Duration) || usable(&cols[i]) && cols[i].undecided;
        // Undecided columns have the kind their name says, or for clocks, the
        // one that the first says.
        let likely = |i: usize| {
            offset(i) && (cols[i].kind == Kind::Duration || starts.contains(&i) && recording(i))
        };
        let pairs = || {
            let starts = starts.iter().filter(|&&s| cols[s].has_times());
            let pairs = starts.flat_map(|&s| ends.iter().map(move |&e| [s, e]));
            pairs.filter(|[s, _]| !ends.contains(s))
        };

        // What the first start says, unless `--type` does, for any.
        let typed = |i: usize| cols[i].typed_clocks();
        let (asked, rest): (Vec<_>, Vec<_>) =
            pairs().partition(|pair| pair.iter().any(|&i| typed(i)));
        let clock_pair = asked.into_iter().chain(rest).find_map(|pair| {
            let mut given = pair.into_iter().filter(|&i| typed(i));
            let (like, kind) = match given.next() {
                Some(like) => (like, cols[like].kind),
                None if recording(pair[0]) => (pair[0], Kind::Duration),
                None => (pair[0], Kind::Datetime),
            };
            let agree = given.all(|i| cols[i].kind == kind);
            (agree && pair.into_iter().all(|i| clocks(i) || typed(i)))
                .then(|| Decided::by_pair(kind, like, pair))
        });
        let (recorded, scheduled) = match clock_pair {
            Some(pair) if pair.kind == Kind::Duration => (Some(pair), None),
            pair => (None, pair),
        };
        let dated = |i: usize| is(i, Kind::Datetime) && !cols[i].is_undated();
        let dated_pair = pairs().find(|pair| pair.iter().all(|&i| dated(i)));
        let dated_start = || named(names::is_start).find(|&i| is(i, Kind::Datetime));
        let time_of_day = |i: usize| clocks(i) && !recording(i);
        let datetime = (others.iter().copied())
            .find(|&i| is(i, Kind::Datetime) || starts.contains(&i) && time_of_day(i));
        // Beside a datetime, `cold_start_ms` and `end_to_end_ms` are more
        // likely lengths, as is a number of seconds beside a time of day.
        let named = start.is_some() || end.is_some();
        let together = |[s, e]: [usize; 2]| {
            (named || datetime.is_none() || go_together(name(s), name(e)))
                && (!time_of_day(s) || cols[e].has_clocks())
        };
        let offsets = || {
            let pairs = pairs().filter(|&[s, e]| offset(s) && offset(e));
            pairs.filter(|&pair| together(pair)).find_map(|pair| {
                let firm = pair.into_iter().find(|&i| is(i, Kind::Duration));
                let like = firm.or_else(|| pair.into_iter().find(|&i| likely(i)))?;
                Some(Decided::by_pair(Kind::Duration, like, pair))
            })
        };
        let lone = || starts.iter().copied().find(|&i| likely(i));

        if let Some(clocks) = recorded {
            Some(match dated_pair {
                Some(pair) if !cols[clocks.like].asked => {
                    Decided::by_pair(Kind::Datetime, pair[0], pair)
                }
                _ => clocks,
            })
        } else if (scheduled.as_ref()).is_some_and(|pair| cols[pair.like].asked) {
            scheduled
        } else if let Some(i) = dated_start().filter(|_| start.is_none()) {
            Some(Decided::by(Kind::Datetime, i))
        } else if scheduled.is_some() {
            scheduled
        } else if let Some(pair) = offsets() {
            Some(pair)
        } else if let Some(i) = lone().filter(|_| datetime.is_none()) {
            Some(Decided::by(Kind::Duration, i))
        } else {
            datetime.map(|i| Decided::by(Kind::Datetime, i))
        }
    };
    let (decided, left_out) = if let Some(i) = from.or(to) {
        (Some(Decided::by(cols[i].kind, i)), Vec::new())
    } else {
        let (any, usable) = (decide(|_| true), decide(TypedColumn::fits));
        let other = match (&any, &usable) {
            (Some(any), Some(usable)) if any.kind != usable.kind => any.columns(),
            _ => Vec::new(),
        };
        let left_out = other.into_iter().filter(|&i| !cols[i].fits()).collect();
        (usable.or(any), left_out)
    };
    let kind = decided.as_ref().map_or(Kind::Datetime, |d| d.kind);
    let like = (decided.as_ref()).map_or_else(String::new, |d| name(d.like).to_owned());
    let pair = decided.and_then(|d| d.pair);

    let time: fn(&str) -> bool =
        |name| names::is_start(name) || names::is_end(name) || is_stamp(name);
    let open: Vec<usize> = named(time).chain(start).chain(end).collect();
    for i in open {
        cols[i].settle(kind, &like, zone, places);
    }
    // Clocks that are still times of day are schedules, which need no warning.
    for c in cols.iter_mut().filter(|c| c.is_undated()) {
        c.caveats.doubt = None;
    }
    Ok(Settled {
        kind,
        pair,
        left_out,
    })
}

/// Why a start and an end of different kinds can't be drawn. Each has what goes
/// before its name.
fn mixed(start: (&str, &TypedColumn), end: (&str, &TypedColumn)) -> String {
    let has = |(flag, c): (&str, &TypedColumn)| format!("{flag}{} has {}s", c.name, c.kind.name());
    let both = [start.1, end.1];
    let sized = both.iter().all(|c| c.sized_by_numbers());
    let fix = both.into_iter().find_map(|c| {
        let (what, name) = match c.unix_if_sized() {
            _ if c.is_undated() => ("durations", "duration"),
            Some(unix) if sized && c.kind == Kind::Duration => ("Unix times", unix),
            _ => return None,
        };
        let flag = spelled(&c.name, name);
        Some(format!("; if {} has {what}, add {flag}", c.name))
    });
    let fix = fix.unwrap_or_default();
    format!(
        "{} and {}: a start and an end are both datetimes or both durations{fix}",
        has(start),
        has(end)
    )
}

/// The error when no column can be the start, with how to say that one is, if
/// one looks like it.
pub(crate) fn no_start<R: SpanRole>(pick: &Picker<R>) -> Error {
    let columns = |kind: Kind| -> Vec<&TypedColumn> {
        pick.of_kind(kind)
            .filter(|c| !names::is_id(&c.name))
            .collect()
    };
    let like_start = |c: &&TypedColumn| {
        starts_offsets(&c.name)
            || names::is_time(c.name_without_unit()) && !names::is_length(c.name_without_unit())
    };
    let like_end = |c: &&TypedColumn| names::is_end(&c.name) || names::is_length(&c.name);

    let (durations, datetimes) = (columns(Kind::Duration), columns(Kind::Datetime));
    let start = durations.iter().find(|c| starts_offsets(&c.name));
    let end = datetimes.iter().find(|c| names::is_end(&c.name));
    if let (Some(start), Some(end)) = (start, end) {
        return pick.fail(format!(
            "nothing to draw: {}",
            mixed(("", start), ("", end))
        ));
    }

    let numbers = columns(Kind::Number);
    let (mut likely, mut rest) = (Vec::new(), Vec::new());
    for c in &numbers {
        if like_start(c) {
            &mut likely
        } else {
            &mut rest
        }
        .push(*c);
    }
    let unix = |c: &TypedColumn| Some(format!("{}={}", c.name, c.unix_by_size()?));
    let start = (likely.iter().chain(&rest)).find(|c| unix(c).is_some() && !like_end(c));
    let start = start.or_else(|| numbers.iter().find(|c| unix(c).is_some()));
    let end = numbers
        .iter()
        .find(|c| unix(c).is_some() && names::is_end(&c.name));
    let end = end.filter(|end| start.is_some_and(|start| start.name != end.name));
    let unix: Vec<String> = [start, end]
        .into_iter()
        .flatten()
        .filter_map(|c| unix(c))
        .collect();
    let named = |name: &str| spelled_flag("--start", name);

    let mut message =
        "nothing to draw: no datetime for the start, and no duration named like one; \
                       use --start"
            .to_owned();
    if !unix.is_empty() {
        let flag = spelled_flag("--type", &unix.join(","));
        message.push_str(&format!(", or for Unix times, --type, as in {flag}"));
    } else if let Some(start) = likely.first() {
        let end = numbers.iter().copied().filter(|c| c.name != start.name);
        let end =
            (end.clone().find(|c| names::is_end(&c.name))).or_else(|| end.clone().find(like_end));
        let types: Vec<String> = ([Some(*start), end].into_iter().flatten())
            .map(|c| format!("{}={}", c.name, c.likely_unit()))
            .collect();
        let flag = spelled_flag("--type", &types.join(","));
        let start = match starts_offsets(&start.name) {
            true => String::new(),
            false => named(&start.name) + " ",
        };
        message.push_str(&format!(
            ", or for durations, give their unit, as in {start}{flag}"
        ));
    } else if let Some(c) = durations.iter().find(|c| like_start(c)) {
        message.push_str(&format!(", as in {}", named(&c.name)));
    }
    pick.fail(message)
}

/// Picks the start column, if there's one of the kind [`settle`] decided, and
/// how spans end.
///
/// An interval needs an end named like one, or a duration. Otherwise the
/// rows are state changes, as with Home Assistant's last_changed and
/// last_updated, where neither is an end.
///
/// Any datetime can be a start, but only a duration named like one is an
/// offset, as most durations are lengths.
pub(crate) fn pick_times<R: SpanRole>(
    pick: &mut Picker<R>,
    cols: &[TypedColumn],
    settled: &Settled,
    is_length: fn(&TypedColumn) -> bool,
) -> Result<(Option<usize>, Ends), Error> {
    let duration_given = !pick.given(R::DURATION).is_empty();
    if duration_given && !pick.given(R::END).is_empty() {
        return Err(pick.fail("give --end or --duration, not both".to_owned()));
    }
    for &i in &settled.left_out {
        pick.skip(i);
    }
    let offsets = settled.kind == Kind::Duration;
    let time = if offsets {
        Rule::of(&[Kind::Duration], "a duration")
    } else {
        Rule::of(&[Kind::Datetime], "a datetime")
    };
    let like_end = if offsets { ends_offsets } else { names::is_end };
    let named_end = (time.clone().named(like_end, "an end")).leaving(R::START, &time);
    let any_duration = Rule::of(&[Kind::Duration], "a duration")
        .that(|c| !c.text_quantity() || !names::is_state(&c.name))
        .that(is_length)
        .unless_named(names::is_id);
    // An offset, such as `end_ms`, isn't a length, but `time_to_complete` is.
    let duration = any_duration.clone().that(|c| {
        names::is_length(&c.name)
            || !(names::is_start(&c.name) || names::is_end(&c.name) || is_stamp(&c.name))
    });
    // `completion_time_s` beside a datetime is one too, if no end is a
    // datetime and no offset is the start it goes with.
    let completion = any_duration.named(ends_offsets, "an end, with no start to go with");
    let free: Vec<usize> = (0..cols.len()).filter(|&i| pick.free(i)).collect();
    let is_completion = |i: usize| {
        let ends_or_starts_it = |&other: &usize| {
            let c = &cols[other];
            match c.kind {
                Kind::Datetime => names::is_end(&c.name),
                Kind::Duration => {
                    other != i && starts_offsets(&c.name) && go_together(&c.name, &cols[i].name)
                }
                _ => false,
            }
        };
        !offsets && !free.iter().any(ends_or_starts_it)
    };
    let end = if duration_given {
        None
    } else {
        // One with dates can't end spans that start at times of day.
        let given = pick.given(R::START);
        let starts: Vec<usize> = (0..cols.len())
            .filter(|i| match given {
                [] => {
                    let c = &cols[*i];
                    c.kind == settled.kind && c.fits() && names::is_start(&c.name)
                }
                given => given.contains(i),
            })
            .collect();
        let alike = |i: usize| {
            (starts.iter()).any(|&s| s != i && cols[s].is_undated() == cols[i].is_undated())
        };
        let likely = |i: usize, rank: usize| match rank {
            0 => settled.pair.is_some_and(|[_, end]| end == i),
            1 => alike(i),
            _ => true,
        };
        let rules = [0, 1, 2].map(|rank| (&named_end, move |i: usize| likely(i, rank)));
        pick.first_where(R::END, rules)
    };
    let ends = if let Some(i) = end {
        Ends::Column(i)
    } else if let Some(i) = pick.first(R::DURATION, &[duration]) {
        Ends::Duration(i)
    } else if let Some(i) = pick.first_where(R::DURATION, [(&completion, is_completion)]) {
        Ends::Duration(i)
    } else {
        Ends::Changes
    };
    let rules = if offsets {
        offset_starts(&time)
    } else {
        // An end that the size of its numbers made a Unix time can't stand in
        // for a start that it made an offset.
        let offset = Rule::of(&[Kind::Duration], "a duration")
            .named(names::is_start, "a start")
            .that(TypedColumn::sized_by_numbers)
            .as_written();
        let time = match pick.matching(&offset).is_empty() {
            true => time,
            false => time.that(|c| !(c.sized_by_numbers() && names::is_end(&c.name))),
        };
        datetime_starts(&time, ends, cols)
    };
    // One with no values only if there's no other, for the error to name it.
    let full = |rule: &Rule<R>| (rule.clone()).that(|c| c.values.iter().any(Option::is_some));
    let starts: Vec<Rule<R>> = rules
        .iter()
        .map(full)
        .chain(rules.iter().cloned())
        .collect();
    let paired = match (settled.pair, ends) {
        (Some([start, end]), Ends::Column(i)) if i == end => Some(start),
        _ => None,
    };
    let first =
        (paired.iter()).flat_map(|&start| rules.iter().map(move |rule| (rule, Some(start))));
    let rules = first.chain(starts.iter().map(|rule| (rule, None)));
    let rules = rules.map(|(rule, only)| (rule, move |i| only.is_none_or(|start| start == i)));
    Ok((pick.first_where(R::START, rules), ends))
}

/// What can start spans at offsets, best first.
fn offset_starts<R: SpanRole>(offset: &Rule<R>) -> Vec<Rule<R>> {
    let offset = offset.clone().unless_named(names::is_length);
    vec![
        offset.clone().named(names::is_start, "a start"),
        offset.named(is_stamp, "a time"),
    ]
}

/// What can start spans at datetimes, best first.
///
/// Times with no date only start spans that end at one, or where no others
/// can, so `date` starts them rather than `time`.
fn datetime_starts<R: SpanRole>(
    datetime: &Rule<R>,
    ends: Ends,
    cols: &[TypedColumn],
) -> Vec<Rule<R>> {
    // Clocks in `end` can't stand in for a missing start.
    let datetime = (datetime.clone()).that(|c| !(c.is_undated() && names::is_end(&c.name)));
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
    starts
}

/// `date's 2 dates are drawn over one day, as start has no date: …`, if the
/// chart doesn't use a column of dates that would tell its days apart, or of
/// times that go with its dates.
pub(crate) fn dates_warning<R: Role>(
    cols: &[TypedColumn],
    start: usize,
    columns: &[ColumnUse<R>],
) -> Option<String> {
    let start = &cols[start];
    let mut unused = (cols.iter().zip(columns))
        .filter(|(c, used)| used.role.ignored().is_some() && c.kind == Kind::Datetime)
        .map(|(c, _)| c);
    let clocks = start.may_be_clocks();
    if !(clocks || start.is_undated()) {
        let times: Vec<&TypedColumn> = unused.filter(|c| c.is_undated()).collect();
        let times = (times.iter().find(|c| names::is_start(&c.name)))
            .or_else(|| {
                let time = |name: &str| names::is_time(name) && !names::is_end(name);
                times.iter().find(|c| time(&c.name))
            })
            .filter(|_| start.days().is_some())?;
        return Some(format!(
            "{}'s times aren't drawn, as {} has only dates: combine the two columns to draw them",
            times.name, start.name
        ));
    }
    let (dates, days) = unused.find_map(|c| Some((c, c.days().filter(|&days| days > 1)?)))?;
    let (dates, start) = (&dates.name, &start.name);
    Some(if clocks {
        format!(
            "if {start} has times of day, {dates}'s {days} dates are drawn over one day: \
             combine the two columns to keep them apart"
        )
    } else {
        format!(
            "{dates}'s {days} dates are drawn over one day, as {start} has no date: \
             combine the two columns to keep them apart"
        )
    })
}

/// A column named like a state, whose values color the spans.
pub(crate) fn state<R>() -> Rule<R> {
    Rule::of(
        &[Kind::String, Kind::Number, Kind::Bool, Kind::Percent],
        "a column",
    )
    .named(names::is_state, "a state")
    // `result_bytes` is a measurement, even if some of its values aren't.
    .that(|c| !matches!(c.kind, Kind::Duration | Kind::Filesize) || c.text_quantity())
    .unless_named(names::is_id)
    .as_written()
}

impl End {
    /// The title of an axis of spans that start at `start`, before its zone
    /// or unit.
    fn title(&self, start: &str) -> String {
        match self {
            End::Column { column } => format!("{start} → {column}"),
            End::Duration { column } => format!("{start} + {column}"),
            End::Changes => start.to_owned(),
        }
    }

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
        let sorted = ["light", "switch_1", "switch_02", "switch_2", "switch_10"];
        let mut names = sorted;
        names.reverse();
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, sorted);
    }
}
