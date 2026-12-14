//! Timelines: lanes of spans over time. Rows are either intervals, with a
//! start and an end or a duration, or state changes, where each state lasts
//! until its lane's next change.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::kinds::{self, Kind, Typed, label};
use super::names;
use super::times::{DAY_MS, time_format};
use super::{Error, Options};
use crate::input::Table;

/// The most rows drawn, counting the extra rows of lanes whose spans
/// overlap, so the chart stays readable in a terminal 30 rows tall.
const MAX_ROWS: usize = 24;
/// The most rows one lane gets for spans that overlap.
const MAX_SUBLANES: usize = 6;
/// Values without a fixed meaning that get colors of their own, longest
/// first; the rest share one color.
const PALETTE: usize = 7;
/// The most colors `--explain` lists.
const LISTED_COLORS: usize = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelinePlan {
    pub(crate) rows: usize,
    pub(crate) start: String,
    pub(crate) end: End,
    pub(crate) by: Vec<String>,
    pub(crate) color: Option<String>,
    pub(crate) columns: Vec<ColumnUse>,
    /// Times are milliseconds since 1970 in UTC or, when naive, as written.
    pub(crate) naive: bool,
    /// The chrono format of every tick label.
    pub(crate) format: String,
    /// The first start and the end of the data: the last start or end.
    pub(crate) domain: [f64; 2],
    /// Sorted by name.
    pub(crate) lanes: Vec<Lane>,
    /// The values of the color column, longest in total first.
    pub(crate) keys: Vec<Key>,
    /// Lanes left out by the row limit.
    pub(crate) left_out: Vec<String>,
    /// Lanes with more spans at once than they have rows, and the most at
    /// once.
    pub(crate) crowded: Vec<(String, usize)>,
    pub(crate) rows_without_start: usize,
    pub(crate) rows_ending_before_start: usize,
}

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
pub(crate) struct Lane {
    /// `None` when there's no lane column.
    pub(crate) name: Option<String>,
    /// Rows of spans that don't overlap, each sorted by start.
    pub(crate) rows: Vec<Vec<Span>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Span {
    pub(crate) start: f64,
    pub(crate) end: f64,
    /// Index into `keys`, if there's a color column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) key: Option<usize>,
    /// Still going at the end of the data, where `end` is: a lane's last
    /// state, or an interval with no end.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) open: bool,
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
    fn name(self) -> &'static str {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ColumnUse {
    pub(crate) column: String,
    pub(crate) kind: Kind,
    /// Read from text by type detection.
    pub(crate) converted: bool,
    #[serde(rename = "use")]
    pub(crate) role: Role,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    Start,
    End,
    Duration,
    By,
    Color,
    Ignored(String),
}

/// The fixed meaning of a common state, if it has one.
fn meaning_of(value: &str) -> Option<Meaning> {
    let value = value.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    Some(match value.as_str() {
        "on" | "ok" | "okay" | "success" | "succeeded" | "successful" | "pass" | "passed"
        | "passing" | "home" | "open" | "up" | "online" | "healthy" => Meaning::Good,
        "off" | "closed" | "not_home" | "away" | "idle" | "standby" | "inactive" | "disabled"
        | "skipped" | "canceled" | "cancelled" | "stopped" => Meaning::Off,
        "unavailable" | "error" | "errored" | "failed" | "failure" | "fail" | "failing"
        | "down" | "offline" | "unhealthy" | "critical" | "timeout" | "timed_out" | "crashed"
        | "broken" => Meaning::Bad,
        "unknown" | "null" | "none" | "pending" => Meaning::Unknown,
        _ => return None,
    })
}

/// A row before it's laid out: its color value is an index into the
/// values seen, and an interval's missing end is `None`.
struct Raw {
    start: f64,
    end: Option<f64>,
    value: Option<usize>,
}

pub(super) fn plan(table: &Table, flags: &Flags, options: Options) -> Result<TimelinePlan, Error> {
    let cols: Vec<Typed> = table
        .columns
        .iter()
        .map(|c| kinds::detect(c, options.detect_types))
        .collect();
    let roles = choose(table, &cols, flags)?;
    let ms = |i: usize, r: usize| cols[i].values[r].map(|v| v / 1000.0);

    let mut values: Vec<String> = Vec::new();
    let mut value_index: HashMap<String, usize> = HashMap::new();
    let mut lane_names: Vec<Option<String>> = Vec::new();
    let mut lane_index: HashMap<Option<String>, usize> = HashMap::new();
    let mut raws: Vec<Vec<Raw>> = Vec::new();
    let (mut rows_without_start, mut rows_ending_before_start) = (0, 0);
    for r in 0..table.rows {
        let Some(start) = ms(roles.start, r) else {
            rows_without_start += 1;
            continue;
        };
        let end = match roles.end {
            Ends::Column(i) => ms(i, r),
            Ends::Duration(i, unit) => cols[i].values[r].map(|d| start + d * unit / 1e6),
            Ends::Changes => None,
        };
        if end.is_some_and(|end| end < start) {
            rows_ending_before_start += 1;
            continue;
        }
        let value = roles.color.map(|i| {
            let value = label(&table.columns[i].cells[r]);
            let next = values.len();
            *value_index.entry(value).or_insert_with_key(|value| {
                values.push(value.clone());
                next
            })
        });
        let name = (!roles.by.is_empty()).then(|| {
            let parts: Vec<String> = roles
                .by
                .iter()
                .map(|&i| label(&table.columns[i].cells[r]))
                .collect();
            parts.join(" · ")
        });
        let next = lane_names.len();
        let lane = *lane_index.entry(name).or_insert_with_key(|name| {
            lane_names.push(name.clone());
            raws.push(Vec::new());
            next
        });
        raws[lane].push(Raw { start, end, value });
    }
    let times = || {
        raws.iter()
            .flatten()
            .flat_map(|raw| [Some(raw.start), raw.end])
            .flatten()
    };
    let first = times().fold(f64::INFINITY, f64::min);
    let last = times().fold(f64::NEG_INFINITY, f64::max);
    if first > last {
        return Err(Error {
            chart: "timeline",
            message: "nothing to draw: every row ends before it starts".to_owned(),
            help: None,
        });
    }

    let mut lanes: Vec<(Lane, usize)> = lane_names
        .into_iter()
        .zip(raws)
        .map(|(name, raws)| {
            let spans = match roles.end {
                Ends::Changes => changes(raws, last),
                _ => raws
                    .into_iter()
                    .map(|raw| Span {
                        start: raw.start,
                        end: raw.end.unwrap_or(last),
                        key: raw.value,
                        open: raw.end.is_none(),
                    })
                    .collect(),
            };
            let (rows, at_once) = pack(spans);
            (Lane { name, rows }, at_once)
        })
        .collect();
    lanes.sort_by(|a, b| match (&a.0.name, &b.0.name) {
        (Some(a), Some(b)) => natural_cmp(a, b),
        _ => Ordering::Equal,
    });

    // As many lanes as fit in MAX_ROWS rows, in order.
    let mut kept = Vec::new();
    let mut left_out = Vec::new();
    let mut crowded = Vec::new();
    let mut used = 0;
    for (lane, at_once) in lanes {
        let name = lane.name.clone().unwrap_or_default();
        if !left_out.is_empty() || (used + lane.rows.len() > MAX_ROWS && !kept.is_empty()) {
            left_out.push(name);
            continue;
        }
        if at_once > lane.rows.len() {
            crowded.push((name, at_once));
        }
        used += lane.rows.len();
        kept.push(lane);
    }
    let keys = assign_keys(&mut kept, &values);

    let spans = || kept.iter().flat_map(|l| &l.rows).flatten();
    let dates_only =
        spans().all(|s| s.start.rem_euclid(DAY_MS) == 0.0 && s.end.rem_euclid(DAY_MS) == 0.0);
    let end_col = match roles.end {
        Ends::Column(i) | Ends::Duration(i, _) => Some(i),
        Ends::Changes => None,
    };
    let columns = cols
        .iter()
        .enumerate()
        .map(|(i, c)| ColumnUse {
            column: c.name.clone(),
            kind: c.kind,
            converted: c.converted,
            role: if i == roles.start {
                Role::Start
            } else if Some(i) == end_col {
                match roles.end {
                    Ends::Duration(..) => Role::Duration,
                    _ => Role::End,
                }
            } else if roles.by.contains(&i) {
                Role::By
            } else if roles.color == Some(i) {
                Role::Color
            } else {
                Role::Ignored(why_ignored(c).to_owned())
            },
        })
        .collect();
    let naive = cols[roles.start].naive && !matches!(roles.end, Ends::Column(i) if !cols[i].naive);
    Ok(TimelinePlan {
        rows: table.rows,
        start: cols[roles.start].name.clone(),
        end: match roles.end {
            Ends::Column(i) => End::Column {
                column: cols[i].name.clone(),
            },
            Ends::Duration(i, _) => End::Duration {
                column: cols[i].name.clone(),
            },
            Ends::Changes => End::Changes,
        },
        by: roles.by.iter().map(|&i| cols[i].name.clone()).collect(),
        color: roles.color.map(|i| cols[i].name.clone()),
        columns,
        naive,
        format: time_format(last - first, dates_only).to_owned(),
        domain: [first, last],
        lanes: kept,
        keys,
        left_out,
        crowded,
        rows_without_start,
        rows_ending_before_start,
    })
}

/// A lane's states, from its rows in any order: each lasts until the next
/// row with a different state, and the last runs to `last`, the end of the
/// data. Of rows at the same time, the last one given wins.
fn changes(mut raws: Vec<Raw>, last: f64) -> Vec<Span> {
    raws.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut spans: Vec<Span> = Vec::new();
    for raw in raws {
        match spans.last_mut() {
            Some(span) if span.start == raw.start => span.key = raw.value,
            Some(span) if span.key == raw.value => continue,
            Some(span) => {
                span.end = raw.start;
                span.open = false;
                spans.push(Span {
                    start: raw.start,
                    end: last,
                    key: raw.value,
                    open: true,
                });
            }
            None => spans.push(Span {
                start: raw.start,
                end: last,
                key: raw.value,
                open: true,
            }),
        }
        // A state replaced at the same time may now continue the one before.
        if let [.., before, span] = spans.as_slice()
            && before.key == span.key
        {
            let span = spans.pop().unwrap();
            let before = spans.last_mut().unwrap();
            before.end = span.end;
            before.open = span.open;
        }
    }
    spans
}

/// Puts spans on as few rows as keep them apart, up to MAX_SUBLANES; past
/// that, a span goes on the row that frees up first, overlapping. Returns
/// the rows and the most spans at once. Spans that only touch don't
/// overlap.
fn pack(mut spans: Vec<Span>) -> (Vec<Vec<Span>>, usize) {
    spans.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut ends: Vec<f64> = Vec::new();
    for span in &spans {
        match ends.iter().position(|&end| end <= span.start) {
            Some(row) => ends[row] = span.end,
            None => ends.push(span.end),
        }
    }
    let at_once = ends.len();
    let mut rows: Vec<Vec<Span>> = Vec::new();
    ends.clear();
    for span in spans {
        let row = match ends.iter().position(|&end| end <= span.start) {
            Some(row) => row,
            None if rows.len() < MAX_SUBLANES => {
                rows.push(Vec::new());
                ends.push(f64::NEG_INFINITY);
                rows.len() - 1
            }
            None => (0..ends.len())
                .min_by(|&a, &b| ends[a].total_cmp(&ends[b]))
                .unwrap(),
        };
        ends[row] = ends[row].max(span.end);
        rows[row].push(span);
    }
    (rows, at_once)
}

/// Orders the color values the kept lanes use by their total time, gives
/// each a meaning, and points the spans at them.
fn assign_keys(lanes: &mut [Lane], values: &[String]) -> Vec<Key> {
    let mut totals: HashMap<usize, f64> = HashMap::new();
    for span in lanes.iter().flat_map(|l| &l.rows).flatten() {
        if let Some(v) = span.key {
            *totals.entry(v).or_default() += span.end - span.start;
        }
    }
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
    let index: HashMap<usize, usize> = order.iter().enumerate().map(|(k, &v)| (v, k)).collect();
    for span in lanes.iter_mut().flat_map(|l| &mut l.rows).flatten() {
        span.key = span.key.map(|v| index[&v]);
    }
    keys
}

/// Compares names with their runs of digits as numbers, so `switch_2`
/// comes before `switch_10`.
fn natural_cmp(a: &str, b: &str) -> Ordering {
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

/// The columns the user gave for each role.
#[derive(Debug, Clone, Default)]
pub(super) struct Flags<'a> {
    pub(super) start: Option<&'a str>,
    pub(super) end: Option<&'a str>,
    pub(super) duration: Option<&'a str>,
    pub(super) by: &'a [String],
    pub(super) color: Option<&'a str>,
}

enum Ends {
    Column(usize),
    /// A duration column, and the nanoseconds in its unit.
    Duration(usize, f64),
    Changes,
}

struct Roles {
    start: usize,
    end: Ends,
    by: Vec<usize>,
    color: Option<usize>,
}

fn choose(table: &Table, cols: &[Typed], flags: &Flags) -> Result<Roles, Error> {
    let fail = |message: String| Error {
        chart: "timeline",
        message,
        help: Some(kinds::columns_help(cols)),
    };
    let find = |name: &str| {
        cols.iter()
            .position(|c| c.name == name)
            .ok_or_else(|| fail(format!("no column named '{name}'")))
    };
    let start_given = flags.start.map(find).transpose()?;
    let end_given = flags.end.map(find).transpose()?;
    let duration_given = flags.duration.map(find).transpose()?;
    let by_given = flags
        .by
        .iter()
        .map(|n| find(n))
        .collect::<Result<Vec<_>, _>>()?;
    let color_given = flags.color.map(find).transpose()?;
    if end_given.is_some() && duration_given.is_some() {
        return Err(fail("give --end or --duration, not both".to_owned()));
    }
    let mut given: Vec<usize> = [start_given, end_given, duration_given, color_given]
        .into_iter()
        .flatten()
        .chain(by_given.iter().copied())
        .collect();
    given.sort_unstable();
    if let Some(w) = given.windows(2).find(|w| w[0] == w[1]) {
        return Err(fail(format!("'{}' is given twice", cols[w[0]].name)));
    }

    let kind = |i: usize| cols[i].kind;
    let a_kind = |i: usize| match kind(i) {
        Kind::Empty => "an empty column".to_owned(),
        k => format!("a {} column", k.name()),
    };
    for (flag, i) in [("start", start_given), ("end", end_given)] {
        if let Some(i) = i
            && kind(i) != Kind::Datetime
        {
            return Err(fail(format!(
                "--{flag} {} is {}, not a datetime",
                cols[i].name,
                a_kind(i)
            )));
        }
    }
    let duration_given = match duration_given {
        None => None,
        Some(i) => Some(match kind(i) {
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
                    a_kind(i)
                )));
            }
        }),
    };
    for (flag, i) in by_given
        .iter()
        .map(|&i| ("by", i))
        .chain(color_given.map(|i| ("color", i)))
    {
        if kind(i) == Kind::Nested {
            return Err(fail(format!(
                "--{flag} {} is a nested column, not a label",
                cols[i].name
            )));
        }
    }

    let all = || 0..cols.len();
    let free = |i: &usize| !given.contains(i);
    let datetimes: Vec<usize> = all()
        .filter(|&i| kind(i) == Kind::Datetime)
        .filter(free)
        .collect();
    // An interval needs an end named like one, or a duration. Otherwise the
    // rows are state changes, as with Home Assistant's last_changed and
    // last_updated, where neither is an end.
    let end = if let Some(i) = end_given {
        Ends::Column(i)
    } else if let Some((i, unit)) = duration_given {
        Ends::Duration(i, unit)
    } else {
        let room_for_start = start_given.is_some() || datetimes.len() > 1;
        let named_end = datetimes
            .iter()
            .copied()
            .find(|&i| names::is_end(&cols[i].name))
            .filter(|_| room_for_start);
        let duration = || {
            all()
                .filter(free)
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
    let end_col = match end {
        Ends::Column(i) | Ends::Duration(i, _) => Some(i),
        Ends::Changes => None,
    };

    let start = start_given.or_else(|| {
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
    let Some(start) = start else {
        return Err(fail(
            "nothing to draw: no datetime column for the start; use --start".to_owned(),
        ));
    };

    // Lanes and colors come from the columns left, whose values repeat.
    let used = |i: usize| i == start || Some(i) == end_col || given.contains(&i);
    let repeats = |i: usize| {
        let cells = &table.columns[i].cells;
        let present = cells.iter().filter(|c| !kinds::is_empty(c)).count();
        let distinct: HashSet<String> = cells
            .iter()
            .filter(|c| !kinds::is_empty(c))
            .map(label)
            .collect();
        present > 1 && distinct.len() < present
    };
    let labels: Vec<usize> = all()
        .filter(|&i| !used(i) && kind(i) == Kind::String && repeats(i))
        .collect();
    let state_named = |i: &usize| names::is_state(&cols[*i].name);
    let lane_from = |exclude: Option<usize>| {
        let candidates = || {
            labels
                .iter()
                .copied()
                .filter(|i| !state_named(i) && Some(*i) != exclude)
        };
        candidates()
            .find(|&i| cols[i].distinct > 1)
            .or_else(|| candidates().next())
    };
    // A column named like a state colors the spans even if no value repeats,
    // as in a short history where each change is to a new state.
    let state = || {
        all().filter(|&i| !used(i)).find(|i| {
            state_named(i)
                && !names::is_id(&cols[*i].name)
                && matches!(kind(*i), Kind::String | Kind::Number | Kind::Bool)
        })
    };
    // Another label or bool that tells apart the rows of each lane.
    let other = |by: &[usize]| {
        let lanes = groups(table, by, None);
        labels
            .iter()
            .copied()
            .chain(all().filter(|&i| !used(i) && kind(i) == Kind::Bool && repeats(i)))
            .filter(|i| !by.contains(i))
            .find(|&i| groups(table, by, Some(i)) > lanes.max(1))
    };

    let mut color = color_given.or_else(|| state().filter(|i| !by_given.contains(i)));
    let by = if !by_given.is_empty() {
        by_given
    } else if changes && color.is_none() && labels.iter().filter(|i| !state_named(i)).count() < 2 {
        // A lone label is the state, not the lane.
        Vec::new()
    } else {
        lane_from(color).into_iter().collect()
    };
    color = color.or_else(|| other(&by));
    if changes && color.is_none() {
        return Err(fail(
            "nothing to draw: no column of states; use --color, or --end or --duration for intervals"
                .to_owned(),
        ));
    }
    Ok(Roles {
        start,
        end,
        by,
        color,
    })
}

/// How many groups the rows fall into by the `by` columns' values, and by
/// `extra`'s too.
fn groups(table: &Table, by: &[usize], extra: Option<usize>) -> usize {
    let keys: HashSet<Vec<String>> = (0..table.rows)
        .map(|r| {
            by.iter()
                .chain(&extra)
                .map(|&i| label(&table.columns[i].cells[r]))
                .collect()
        })
        .collect();
    keys.len()
}

fn why_ignored(c: &Typed) -> &'static str {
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

impl TimelinePlan {
    fn spans(&self) -> impl Iterator<Item = &Span> {
        self.lanes.iter().flat_map(|l| &l.rows).flatten()
    }

    fn ignored(&self) -> Vec<(&str, &str)> {
        self.columns
            .iter()
            .filter_map(|c| match &c.role {
                Role::Ignored(why) => Some((c.column.as_str(), why.as_str())),
                _ => None,
            })
            .collect()
    }

    /// The plan without its spans, in plain strings and numbers.
    pub(super) fn explain(&self) -> Value {
        let join = |items: Vec<String>| items.join(", ");
        let mut out = Map::new();
        out.insert("chart".into(), json!("timeline"));
        out.insert("rows".into(), json!(self.rows));
        let drawn_as = match self.end {
            End::Changes => "state changes",
            _ => "intervals",
        };
        out.insert("drawn_as".into(), json!(drawn_as));
        out.insert("start".into(), json!(self.start));
        let end = match &self.end {
            End::Column { column } => column.clone(),
            End::Duration { column } => format!("{} + {column}", self.start),
            End::Changes => "the lane's next change".to_owned(),
        };
        out.insert("end".into(), json!(end));
        out.insert("by".into(), json!(self.by.join(", ")));
        out.insert(
            "color".into(),
            json!(self.color.clone().unwrap_or_default()),
        );
        let zone = if self.naive {
            "none, shown as written"
        } else {
            "UTC"
        };
        out.insert("time_zone".into(), json!(zone));
        out.insert("time_labels".into(), json!(self.format));
        let types = self
            .columns
            .iter()
            .map(|c| format!("{}: {}", c.column, c.kind.name()));
        out.insert("types".into(), json!(join(types.collect())));
        let converted = self.columns.iter().filter(|c| c.converted);
        out.insert(
            "converted".into(),
            json!(join(converted.map(|c| c.column.clone()).collect())),
        );
        let ignored = self.ignored().into_iter();
        out.insert(
            "ignored".into(),
            json!(join(
                ignored.map(|(c, why)| format!("{c} ({why})")).collect()
            )),
        );
        let lanes: Vec<Value> = self
            .lanes
            .iter()
            .map(|lane| {
                let spans = || lane.rows.iter().flatten();
                json!({
                    "lane": lane.name,
                    "rows": lane.rows.len(),
                    "spans": spans().count(),
                    "open": spans().filter(|s| s.open).count(),
                })
            })
            .collect();
        out.insert("lanes".into(), Value::Array(lanes));
        let mut counts = vec![0; self.keys.len()];
        for k in self.spans().filter_map(|s| s.key) {
            counts[k] += 1;
        }
        let colors: Vec<Value> = self
            .keys
            .iter()
            .zip(counts)
            .take(LISTED_COLORS)
            .map(|(key, spans)| {
                json!({"value": key.value, "meaning": key.meaning.name(), "spans": spans})
            })
            .collect();
        out.insert("colors".into(), Value::Array(colors));
        out.insert(
            "colors_not_listed".into(),
            json!(self.keys.len().saturating_sub(LISTED_COLORS)),
        );
        out.insert(
            "open".into(),
            json!(self.spans().filter(|s| s.open).count()),
        );
        out.insert("rows_without_start".into(), json!(self.rows_without_start));
        out.insert(
            "rows_ending_before_start".into(),
            json!(self.rows_ending_before_start),
        );
        out.insert("left_out".into(), json!(self.left_out.join(", ")));
        Value::Object(out)
    }

    pub(super) fn summary(&self) -> String {
        let mut parts = vec![format!("start={}", self.start)];
        match &self.end {
            End::Column { column } => parts.push(format!("end={column}")),
            End::Duration { column } => parts.push(format!("duration={column}")),
            End::Changes => {}
        }
        if !self.by.is_empty() {
            parts.push(format!("by={}", self.by.join(" · ")));
        }
        if let Some(color) = &self.color {
            parts.push(format!("color={color}"));
        }
        let s = if self.rows == 1 { "" } else { "s" };
        parts.push(format!("{} row{s}", self.rows));
        parts.join(", ")
    }

    pub(super) fn notes(&self) -> Option<String> {
        let mut notes = Vec::new();
        let ignored = self.ignored();
        if !ignored.is_empty() {
            let names: Vec<&str> = ignored.iter().map(|(c, _)| *c).collect();
            notes.push(format!("ignored: {}", names.join(", ")));
        }
        if !self.left_out.is_empty() {
            let mut names: Vec<&str> = self.left_out.iter().take(5).map(String::as_str).collect();
            if self.left_out.len() > 5 {
                names.push("…");
            }
            let n = self.left_out.len();
            let s = if n == 1 { "" } else { "s" };
            notes.push(format!("left out {n} lane{s}: {}", names.join(", ")));
        }
        for (lane, at_once) in &self.crowded {
            let rows = self
                .lanes
                .iter()
                .find(|l| l.name.as_deref().unwrap_or_default() == lane)
                .map_or(0, |l| l.rows.len());
            let lane = if lane.is_empty() { "the lane" } else { lane };
            notes.push(format!(
                "{lane} has up to {at_once} spans at once, drawn on {rows} rows, so some overlap"
            ));
        }
        let others = self
            .keys
            .iter()
            .filter(|k| k.meaning == Meaning::Other)
            .count();
        if others > 0 {
            let color = self.color.as_deref().unwrap_or_default();
            let mut note = format!(
                "{color} has {} values; the {others} after the {PALETTE} longest share one color",
                self.keys.len()
            );
            let numbers = self
                .keys
                .iter()
                .filter(|k| kinds::parse_number(&k.value).is_some())
                .count();
            if numbers * 2 > self.keys.len() {
                note.push_str(", and most are numbers: try render linechart");
            }
            notes.push(note);
        }
        let s = |n: usize| if n == 1 { "" } else { "s" };
        if self.rows_without_start > 0 {
            let n = self.rows_without_start;
            notes.push(format!("left out {n} row{} with no {}", s(n), self.start));
        }
        if self.rows_ending_before_start > 0 {
            let n = self.rows_ending_before_start;
            let (s, ends, they) = if n == 1 {
                ("", "ends", "it starts")
            } else {
                ("s", "end", "they start")
            };
            notes.push(format!("left out {n} row{s} that {ends} before {they}"));
        }
        (!notes.is_empty()).then(|| notes.join("; "))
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
