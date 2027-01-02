//! Timelines: lanes of spans over time. Rows are either intervals, with a
//! start and an end or a duration, or state changes, where each state lasts
//! until its lane's next change.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::kit::table::Places;
use crate::plan::axes::text;
use crate::plan::pick::{Flag, LABELS, Picked, Picker, Rule};
use crate::plan::report::{self, ColumnUse};
use crate::plan::spans::{
    self, End, Ends, Key, LISTED_COLORS, Meaning, PALETTE, SpanRole, Times, natural_cmp,
};
use crate::plan::types::{
    self, Kind, LeavesOut, TypedColumn, TypedTable, columns_help, label, spelled_flag,
};
use crate::plan::xy::{differs, sharing_x, split_groups};
use crate::plan::{Error, Zone, names};

/// The most rows drawn, counting the extra rows of lanes whose spans
/// overlap, so the chart stays readable in a terminal 30 rows tall.
const MAX_ROWS: usize = 24;
/// The most rows one lane gets for spans that overlap.
const MAX_SUBLANES: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelinePlan {
    pub(crate) rows: usize,
    pub(crate) start: String,
    pub(crate) end: End,
    pub(crate) by: Vec<String>,
    pub(crate) color: Option<String>,
    pub(crate) columns: Vec<ColumnUse<Role>>,
    #[serde(flatten)]
    pub(crate) times: Times,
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
    /// State changes left out because another row in their lane has the same
    /// time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) replaced: Option<Replaced>,
    pub(crate) rows_without_start: usize,
    pub(crate) rows_ending_before_start: usize,
    /// Where the first of those is: `on line 4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) first_ending_before_start: Option<String>,
    /// What reading the input left out, and dates the starts lack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) input_warnings: Vec<String>,
    /// The options every chart takes, as given.
    #[serde(default, skip_serializing_if = "ChartOptions::is_default")]
    pub(crate) options: ChartOptions,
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

/// Rows whose state isn't drawn, as another row in their lane has the same
/// time and a different state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Replaced {
    pub(crate) rows: usize,
    /// The first time that's so, as the chart would show it.
    pub(crate) example: String,
    /// The columns to name the lanes by instead, if one more would tell apart
    /// more of the rows that share a lane and a time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) by: Vec<String>,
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

impl report::Role for Role {
    fn ignoring(why: String) -> Self {
        Role::Ignored(why)
    }

    fn ignored(&self) -> Option<&str> {
        match self {
            Role::Ignored(why) => Some(why),
            _ => None,
        }
    }

    fn is_time(&self) -> bool {
        matches!(self, Role::Start | Role::End)
    }

    fn leaves_out(&self) -> LeavesOut {
        match self {
            Role::Start | Role::End | Role::Duration => LeavesOut::Row,
            Role::By | Role::Color | Role::Ignored(_) => LeavesOut::Nothing,
        }
    }
}

impl SpanRole for Role {
    const START: Self = Role::Start;
    const END: Self = Role::End;
    const DURATION: Self = Role::Duration;
}

/// A row before it's laid out: its color value is an index into the
/// values seen, and an interval's missing end is `None`.
struct Raw {
    row: usize,
    start: f64,
    end: Option<f64>,
    value: Option<usize>,
}

pub(crate) fn plan(table: TypedTable, flags: &Flags) -> Result<TimelinePlan, Error> {
    let mut cols = table.columns;
    let roles = choose(&mut cols, flags, &table.zone, &table.places)?;
    let calendar = roles.end.calendar(&mut cols, roles.start, &table.zone);
    let calendar = calendar.map_err(|message| Error {
        chart: "timeline",
        message,
        help: Some(columns_help(&cols)),
    })?;
    let end = roles.end.end(&cols);

    let mut values: Vec<String> = Vec::new();
    let mut value_index: HashMap<String, usize> = HashMap::new();
    let (lane_of, _) = split(&cols, &roles.by);
    let mut lane_names: Vec<Option<String>> = Vec::new();
    let mut lane_index: HashMap<usize, usize> = HashMap::new();
    let mut raws: Vec<Vec<Raw>> = Vec::new();
    let (mut rows_without_start, mut rows_ending_before_start) = (0, 0);
    let mut first_ending_before_start = None;
    let mut misfits = false;
    for (r, &group) in lane_of.iter().enumerate() {
        if cols[roles.start].misfit(r) || roles.end.misfit(&cols, r) {
            misfits = true;
            continue;
        }
        let Some(start) = spans::time(&cols[roles.start], r) else {
            rows_without_start += 1;
            continue;
        };
        if roles.end.early(&cols, r, roles.start) {
            rows_ending_before_start += 1;
            first_ending_before_start.get_or_insert_with(|| table.places.of(r));
            continue;
        }
        let end = roles.end.at(&cols, r, roles.start);
        let value = roles.color.map(|i| {
            let value = label(&cols[i].cells[r]);
            let next = values.len();
            *value_index.entry(value).or_insert_with_key(|value| {
                values.push(value.clone());
                next
            })
        });
        let lane = *lane_index.entry(group).or_insert_with(|| {
            lane_names.push((!roles.by.is_empty()).then(|| lane_name(&cols, &roles.by, r)));
            raws.push(Vec::new());
            raws.len() - 1
        });
        raws[lane].push(Raw {
            row: r,
            start,
            end,
            value,
        });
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
        return Err(if misfits {
            Error {
                chart: "timeline",
                message: spans::nothing_fits(rows_ending_before_start > 0),
                help: Some(columns_help(&cols)),
            }
        } else if rows_ending_before_start > 0 {
            let dates = end.add_dates(&calendar);
            Error {
                chart: "timeline",
                message: format!("nothing to draw: every row ends before it starts{dates}"),
                help: None,
            }
        } else {
            let start = &cols[roles.start];
            let placeholders = start.caveats.placeholders.as_ref();
            Error {
                chart: "timeline",
                message: format!("nothing to draw: no row has a {}", start.name),
                help: placeholders.map(|p| p.placeholders_warning(&start.name)),
            }
        });
    }

    let newest_first = newest_first(&cols[roles.start].values);
    let mut lanes: Vec<_> = lane_names
        .into_iter()
        .zip(raws)
        .map(|(name, raws)| {
            let (spans, replaced) = match roles.end {
                Ends::Changes => changes(&in_order(raws, newest_first), last),
                _ => (
                    raws.into_iter()
                        .map(|raw| Span {
                            start: raw.start,
                            end: raw.end.unwrap_or(last),
                            key: raw.value,
                            open: raw.end.is_none(),
                        })
                        .collect(),
                    Vec::new(),
                ),
            };
            let (rows, at_once) = pack(spans);
            (Lane { name, rows }, at_once, replaced)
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
    let mut replaced = Vec::new();
    let mut used = 0;
    for (lane, at_once, rows) in lanes {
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
        replaced.extend(rows);
    }
    let keys = assign_keys(&mut kept, &values);
    let start = &cols[roles.start];
    let times = replaced.iter().filter_map(|&r| start.values[r]);
    let replaced = times.min_by(f64::total_cmp).map(|first| Replaced {
        rows: replaced.len(),
        example: match start.kind {
            Kind::Datetime => calendar.text(first as i64),
            kind => text(kind, first),
        },
        by: (roles.suggested.iter())
            .map(|&i| cols[i].name.clone())
            .collect(),
    });

    let spans = || kept.iter().flat_map(|l| &l.rows).flatten();
    let columns = roles.picked.report(&cols);
    let mut input_warnings = table.warnings;
    input_warnings.extend(spans::dates_warning(&cols, roles.start, &columns));
    let dates_only = spans().all(|s| calendar.starts_day(s.start) && calendar.starts_day(s.end));
    Ok(TimelinePlan {
        rows: table.rows,
        start: cols[roles.start].name.clone(),
        end,
        by: roles.by.iter().map(|&i| cols[i].name.clone()).collect(),
        color: roles.color.map(|i| cols[i].name.clone()),
        columns,
        times: Times::new(
            &cols,
            (roles.start, roles.end),
            calendar,
            (first, last),
            dates_only,
        ),
        domain: [first, last],
        lanes: kept,
        keys,
        left_out,
        crowded,
        replaced,
        rows_without_start,
        rows_ending_before_start,
        first_ending_before_start,
        input_warnings,
        options: ChartOptions::default(),
    })
}

/// Whether most of a table's steps from row to row go back in time, as in logs
/// that list the newest first.
fn newest_first(times: &[Option<f64>]) -> bool {
    let times: Vec<f64> = times.iter().copied().flatten().collect();
    let back = |pair: &[f64]| i64::from(pair[0] > pair[1]) - i64::from(pair[0] < pair[1]);
    times.windows(2).map(back).sum::<i64>() > 0
}

/// Sorts a lane's rows by time. Those at the same time stay in the table's
/// order, or the reverse if it's newest first, so that the latest is last.
fn in_order(mut raws: Vec<Raw>, newest_first: bool) -> Vec<Raw> {
    if newest_first {
        raws.reverse();
    }
    raws.sort_by(|a, b| a.start.total_cmp(&b.start));
    raws
}

/// A lane's states, from its rows in order: each lasts until the next row
/// with a different state, and the last runs to `last`, the end of the data.
/// Of rows at the same time, only the last is drawn. Also returns the row
/// numbers of the others whose state is different.
fn changes(raws: &[Raw], last: f64) -> (Vec<Span>, Vec<usize>) {
    let mut spans: Vec<Span> = Vec::new();
    let mut left_out = Vec::new();
    for raws in raws.chunk_by(|a, b| a.start == b.start) {
        let (raw, others) = raws.split_last().expect("a chunk has rows");
        let hidden = others.iter().filter(|other| other.value != raw.value);
        left_out.extend(hidden.map(|other| other.row));
        if let Some(span) = spans.last_mut() {
            if span.key == raw.value {
                continue;
            }
            span.end = raw.start;
            span.open = false;
        }
        spans.push(Span {
            start: raw.start,
            end: last,
            key: raw.value,
            open: true,
        });
    }
    (spans, left_out)
}

/// What to call the lane a row is in.
fn lane_name(cols: &[TypedColumn], by: &[usize], row: usize) -> String {
    let parts: Vec<String> = by.iter().map(|&i| label(&cols[i].cells[row])).collect();
    parts.join(" · ")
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
    debug_assert!(
        at_once > MAX_SUBLANES
            || rows
                .iter()
                .all(|row| row.is_sorted_by(|a, b| a.end <= b.start)),
        "spans in a row don't overlap"
    );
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
    let (keys, index) = spans::order_keys(&totals, values);
    for span in lanes.iter_mut().flat_map(|l| &mut l.rows).flatten() {
        span.key = span.key.map(|v| index[&v]);
    }
    keys
}

/// The columns the user gave for each role.
#[derive(Debug, Clone, Default)]
pub(crate) struct Flags<'a> {
    pub(crate) start: Option<&'a str>,
    pub(crate) end: Option<&'a str>,
    pub(crate) duration: Option<&'a str>,
    pub(crate) by: &'a [String],
    pub(crate) color: Option<&'a str>,
}

struct Roles {
    start: usize,
    end: Ends,
    by: Vec<usize>,
    color: Option<usize>,
    /// The columns to name the lanes by instead, if one more would tell apart
    /// more of the rows that share a lane and a time.
    suggested: Vec<usize>,
    picked: Picked<Role>,
}

fn choose(
    cols: &mut [TypedColumn],
    flags: &Flags,
    zone: &Zone,
    places: &Places,
) -> Result<Roles, Error> {
    let mut given = spans::time_flags(flags.start, flags.end, flags.duration);
    given.extend([
        Flag::new(Role::By, "by", flags.by)
            .takes(LABELS, "a label")
            .as_written(),
        Flag::new(Role::Color, "color", flags.color)
            .takes(LABELS, "a label")
            .as_written(),
    ]);
    let settled = spans::settle("timeline", cols, &given, zone, places)?;
    let cols = &*cols;
    let mut pick = Picker::new("timeline", cols, &given)?;
    let (start, end) = spans::pick_times(&mut pick, cols, &settled, |_| true)?;
    let Some(start) = start else {
        return Err(spans::no_start(&pick));
    };
    let changes = matches!(end, Ends::Changes);

    // Lanes and colors come from the columns left, whose values repeat. But
    // a column named like a state colors the spans even if no value repeats,
    // as in a short history where each change is to a new state.
    // IDs that are mostly numbers, such as 1, 2 and A, are text too.
    let text = Rule::of(
        &[Kind::String, Kind::Percent, Kind::Duration, Kind::Filesize],
        "text whose values repeat",
    )
    .as_written()
    .that(|c| c.kind == Kind::String || !c.fits() || c.text_quantity())
    .that(|c| !c.unique() && (c.fits() || names::is_id(&c.name)));
    let lane = text.clone().unless_named(names::is_state);
    let mut color = pick.first(Role::Color, &[spans::state()]);
    let by_given = !pick.given(Role::By).is_empty();
    let mut by = if by_given {
        pick.given(Role::By).to_vec()
    } else if changes && color.is_none() && pick.matching(&lane).len() < 2 {
        // A lone label is the state, not the lane.
        Vec::new()
    } else {
        let varied = lane.clone().that(|c| c.distinct > 1);
        pick.first(Role::By, &[varied, lane.clone()])
            .into_iter()
            .collect()
    };
    // Another label or bool that tells apart the rows of each lane.
    let bools = pick.matching(&Rule::of(&[Kind::Bool], "a bool").as_written());
    let labels: Vec<usize> = (pick.matching(&text).into_iter())
        .chain(bools.into_iter().filter(|&i| repeats(&cols[i])))
        .collect();
    let named = color;
    let state = |by: &[usize]| {
        named.or_else(|| {
            let (lanes, count) = split(cols, by);
            let differs = |&i: &usize| split_groups(&lanes, &cols[i].cells).1 > count;
            labels.iter().copied().find(differs)
        })
    };
    // Only one state is drawn of those at the same time in a lane, so a column
    // that tells them apart can name the lanes too.
    let sharing = |by: &[usize]| sharing_x(&split(cols, by).0, &cols[start]);
    let shared = if changes { sharing(&by) } else { Vec::new() };
    let mut suggested = Vec::new();
    if !shared.is_empty() {
        let numbers = Rule::of(&[Kind::Number], "whole numbers that repeat")
            .that(|c| c.integers)
            .that(repeats);
        let mut others = pick.matching(&numbers);
        // If no column is named like a state, text may be the states.
        if named.is_some() {
            others.splice(..0, pick.matching(&lane));
        }
        let with = |i: usize| [&by[..], &[i]].concat();
        let found = others.iter().copied().find(|&i| {
            !by_given
                && state(&with(i)).is_some_and(|color| names_lanes(cols, &by, &shared, color, i))
        });
        if let Some(i) = found {
            let why = "tells apart rows that share a lane and a time";
            pick.take(Role::By, i, why.to_owned());
            by.push(i);
        } else {
            // Suggest the column that leaves the fewest such rows, but not one
            // that gives most rows a lane of their own.
            let extra =
                |shared: &[Vec<usize>]| -> usize { shared.iter().map(|rows| rows.len() - 1).sum() };
            suggested = (others.into_iter().map(with))
                .filter(|by| state(by).is_some())
                .filter(|by| split(cols, by).1 * 2 <= cols[start].cells.len())
                .min_by_key(|by| extra(&sharing(by)))
                .filter(|by| extra(&sharing(by)) < extra(&shared))
                .unwrap_or_default();
        }
    }
    color = state(&by);
    if let Some(i) = color
        && named.is_none()
    {
        let what = match cols[i].kind {
            Kind::Bool => "a bool",
            _ => "text",
        };
        pick.take(Role::Color, i, format!("{what} that differs within a lane"));
    }
    if changes && color.is_none() {
        return Err(pick.fail(
            "nothing to draw: no column of states; use --color, or --end or --duration for intervals"
                .to_owned(),
        ));
    }
    Ok(Roles {
        start,
        end,
        by,
        color,
        suggested,
        picked: pick.done(),
    })
}

/// Whether a column can name the lanes along with `by`, as it tells apart all
/// the rows in `shared`, which share a lane and a time. It can't if it
/// - has more values in the average lane than the most rows that share a lane
///   and a time, as readings such as temperatures do;
/// - follows from the lane and the state, as an alarm that's 1 in one state
///   and 0 in the others does.
fn names_lanes(
    cols: &[TypedColumn],
    by: &[usize],
    shared: &[Vec<usize>],
    color: usize,
    column: usize,
) -> bool {
    let cells = &cols[column].cells;
    let (lanes, count) = split(cols, by);
    let (states, pairs) = split_groups(&lanes, &cols[color].cells);
    let most = shared.iter().map(Vec::len).max().unwrap_or(0);
    differs(&cols[column], shared)
        && split_groups(&lanes, cells).1 <= count * most
        && split_groups(&states, cells).1 > pairs
}

/// Whether any value is in more than one row.
fn repeats(c: &TypedColumn) -> bool {
    let present = c.cells.iter().filter(|c| !types::is_empty(c));
    let distinct: HashSet<String> = present.map(label).collect();
    distinct.len() < c.present
}

/// The lane each row is in by the `by` columns' values, and how many there
/// are.
fn split(cols: &[TypedColumn], by: &[usize]) -> (Vec<usize>, usize) {
    let rows = cols.first().map_or(0, |c| c.cells.len());
    by.iter().fold((vec![0; rows], 1), |(lanes, _), &i| {
        split_groups(&lanes, &cols[i].cells)
    })
}

impl TimelinePlan {
    fn spans(&self) -> impl Iterator<Item = &Span> {
        self.lanes.iter().flat_map(|l| &l.rows).flatten()
    }

    /// Color values past the palette, which share one color.
    fn others(&self) -> usize {
        self.keys
            .iter()
            .filter(|k| k.meaning == Meaning::Other)
            .count()
    }
}

impl Report for TimelinePlan {
    fn options(&self) -> &ChartOptions {
        &self.options
    }

    /// The plan without its spans, in plain strings and numbers.
    fn explain(&self) -> Value {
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
        self.times.explain(&self.start, &mut out);
        report::explain_columns(&mut out, &self.columns);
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

    fn summary(&self) -> String {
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

    fn info(&self) -> Vec<String> {
        let mut info: Vec<String> = report::ignored_info(&self.columns, &[])
            .into_iter()
            .collect();
        let numbers = self
            .keys
            .iter()
            .filter(|k| types::parse_number(&k.value).is_some())
            .count();
        if self.others() > 0 && numbers * 2 > self.keys.len() {
            let color = self.color.as_deref().unwrap_or_default();
            info.push(format!(
                "most {color} values are numbers: try render linechart"
            ));
        }
        info
    }

    fn warnings(&self) -> Vec<String> {
        let mut notes =
            report::column_warnings(&self.input_warnings, self.times.calendar(), &self.columns);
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
            let lane = if lane.is_empty() { "the lane" } else { lane };
            notes.push(format!(
                "{lane} has up to {at_once} spans at once, drawn on {MAX_SUBLANES} rows, so some overlap"
            ));
        }
        if let Some(Replaced { rows, example, by }) = &self.replaced {
            let (s, their) = if *rows == 1 {
                ("", "its")
            } else {
                ("s", "their")
            };
            let split = by.last().map_or_else(String::new, |column| {
                let flag = spelled_flag("--by", &by.join(","));
                format!(". If {column} names the lanes, try {flag}")
            });
            notes.push(format!(
                "left out {rows} row{s} with the same {} as another row in {their} lane, \
                 such as {example}{split}",
                self.start
            ));
        }
        let others = self.others();
        if others > 0 {
            let color = self.color.as_deref().unwrap_or_default();
            notes.push(format!(
                "{color} has {} values; the {others} after the {PALETTE} longest share one color",
                self.keys.len()
            ));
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
            let first = self.first_ending_before_start.as_deref();
            let place = self.end.early_place(n, first, self.times.calendar());
            notes.push(format!(
                "left out {n} row{s} that {ends} before {they}{place}"
            ));
        }
        notes
    }
}
