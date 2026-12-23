//! Line charts: which columns are x, y and by, which lines are kept, which
//! measures share an axis, and where lines break or step.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::charts::linechart::options::{Axes, ends_in_own_units, ends_in_unit};
use crate::plan::columns::Columns;
use crate::plan::report::{self, ColumnUse};
use crate::plan::times::{DAY_MS, time_format, zone_name};
use crate::plan::typed::{Kind, TypedColumn, TypedTable, label};
use crate::plan::units::Unit;
use crate::plan::{Error, Zone, names};

/// The most lines drawn: series times measures.
const MAX_LINES: usize = 10;
/// Plain numbers share an axis when their largest values are within this
/// factor of each other.
const SHARE_RATIO: f64 = 10.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinePlan {
    pub(crate) rows: usize,
    /// Rows left out because their x is empty.
    pub(crate) rows_without_x: usize,
    pub(crate) x: X,
    pub(crate) y: Vec<Measure>,
    pub(crate) by: Vec<String>,
    pub(crate) columns: Vec<ColumnUse<Role>>,
    /// Stacked panels sharing the x axis, top first, each holding the
    /// indexes into `y` of the measures that share its y axis.
    pub(crate) panels: Vec<Vec<usize>>,
    /// A line per measure for each series kept, in the order first seen.
    pub(crate) lines: Vec<Line>,
    /// Series left out by the line limit.
    pub(crate) left_out: Vec<String>,
    /// Measures left out by the line limit, as in a wide table with a column
    /// per device.
    pub(crate) y_left_out: Vec<String>,
    pub(crate) spacing: Spacing,
    /// Draw step-after lines rather than straight ones.
    pub(crate) steps: bool,
    /// What reading the input left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) input_warnings: Vec<String>,
    /// The options every chart takes, as given.
    #[serde(default, skip_serializing_if = "ChartOptions::is_default")]
    pub(crate) options: ChartOptions,
    /// The axes' titles, ranges and scales, as given.
    #[serde(default, skip_serializing_if = "Axes::is_default")]
    pub(crate) axes: Axes,
    /// Rows left out because a log scale can't show their x, outside the
    /// series the line limit left out.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) x_log_left_out: usize,
    /// For each measure, its points in the lines drawn that a log scale
    /// can't show; empty if there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) y_log_left_out: Vec<usize>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(crate) enum X {
    /// No x column: the row number, from 0.
    Row,
    Number {
        column: String,
    },
    Duration {
        column: String,
        unit: Unit,
    },
    /// Milliseconds since 1970 in UTC or, with no zone, as written.
    Datetime {
        column: String,
        /// The zone times are shown in, or `None` to show them as written.
        zone: Option<Zone>,
        /// The strftime format of every tick label.
        format: String,
    },
}

impl X {
    pub(crate) fn column(&self) -> Option<&str> {
        match self {
            X::Row => None,
            X::Number { column } | X::Duration { column, .. } | X::Datetime { column, .. } => {
                Some(column)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Measure {
    pub(crate) column: String,
    pub(crate) kind: Kind,
    /// The unit of a duration's or file size's values.
    pub(crate) unit: Option<Unit>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    X,
    Y,
    By,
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
        *self == Role::X
    }
}

/// Whether datetime x values are evenly spaced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "spacing", rename_all = "lowercase")]
pub(crate) enum Spacing {
    /// x isn't a datetime.
    Unchecked,
    /// Fewer than 4 distinct times, taken as regular.
    Few,
    /// Every time is on a grid of `step` milliseconds. `gaps` counts the
    /// grid times each series misses; its lines break there.
    Regular { step: f64, gaps: usize },
    /// Drawn as steps.
    Irregular,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Line {
    pub(crate) series: Option<String>,
    /// Index into `y`.
    pub(crate) measure: usize,
    /// Runs of `[x, y]` points to join, sorted by x. A run of one point is
    /// drawn as a dot.
    pub(crate) segments: Vec<Vec<[f64; 2]>>,
    /// Points that share their x with another point of the line, drawn as
    /// dots rather than joined.
    pub(crate) dots: Vec<[f64; 2]>,
}

impl Line {
    fn points(&self) -> usize {
        self.segments.iter().map(Vec::len).sum::<usize>() + self.dots.len()
    }
}

pub(crate) fn plan(
    mut table: TypedTable,
    x: Option<&str>,
    y: &[String],
    by: &[String],
    axes: Axes,
) -> Result<LinePlan, Error> {
    let mut roles = choose(table.rows, &table.columns, x, y, by)?;
    let rows_without_x = roles.x.map_or(0, |i| {
        table.columns[i]
            .values
            .iter()
            .filter(|v| v.is_none())
            .count()
    });
    // Whether a row has both an x and a value: a point to draw. A chart
    // with none fails, saying what left them out.
    let rows = table.rows;
    let has_point = |cols: &[TypedColumn]| {
        (0..rows).any(|r| {
            roles.x.is_none_or(|i| cols[i].values[r].is_some())
                && roles.y.iter().any(|&j| cols[j].values[r].is_some())
        })
    };
    let had_point = has_point(&table.columns);
    let had_value = (roles.y.iter()).any(|&j| table.columns[j].values.iter().any(Option::is_some));
    let had_above_0 = roles.y.iter().any(|&j| {
        let c = &table.columns[j];
        c.kind != Kind::Bool && c.values.iter().flatten().any(|&v| v > 0.0)
    });
    // Values a log scale can't show are left out first, so they don't take
    // the place of ones it can, and are counted once: the rows left out of
    // each column.
    let mut log_left_out: Vec<Vec<usize>> = vec![Vec::new(); table.columns.len()];
    let x_log = if axes.x_log {
        let i = log_x(&table.columns, roles.x)?;
        log_left_out[i] = at_or_below_zero(&mut table.columns[i]);
        Some(i)
    } else {
        None
    };
    // A row with no x to draw it at takes its measures with it, so they
    // don't pick lines they aren't drawn in.
    if let Some(i) = roles.x {
        let x = &table.columns[i].values;
        let rows: Vec<usize> = (0..table.rows).filter(|&r| x[r].is_none()).collect();
        for &j in &roles.y {
            table.columns[j].leave_out(&rows);
        }
    }
    if !has_point(&table.columns) {
        let cols = &table.columns;
        let names = or_list(roles.y.iter().map(|&j| cols[j].name.as_str()));
        let message = match (had_point, x_log, roles.x) {
            (true, Some(i), _) if cols[i].values.iter().all(Option::is_none) => {
                format!(
                    "--x-log leaves nothing to draw: no {} is above 0",
                    cols[i].name
                )
            }
            (true, Some(i), _) => format!(
                "--x-log leaves nothing to draw: no row with {} above 0 has a value",
                cols[i].name
            ),
            (_, _, Some(i)) if had_value => format!(
                "nothing to draw: the rows with a value of {names} have no {}",
                cols[i].name
            ),
            _ => format!("nothing to draw: no row has a value of {names}"),
        };
        return Err(Columns::new("linechart", cols).fail(message));
    }
    if axes.y_log {
        for &i in &roles.y {
            if table.columns[i].kind != Kind::Bool {
                log_left_out[i] = at_or_below_zero(&mut table.columns[i]);
            }
        }
        if !has_point(&table.columns) {
            let cols = &table.columns;
            let names = or_list(
                (roles.y.iter())
                    .filter(|&&j| cols[j].kind != Kind::Bool)
                    .map(|&j| cols[j].name.as_str()),
            );
            // Values above 0 were left out with their rows.
            let why = match roles.x {
                Some(i) if had_above_0 && x_log.is_some() => format!(
                    "no row with {} above 0 has a value of {names} above 0",
                    cols[i].name
                ),
                Some(i) if had_above_0 => format!(
                    "the rows with a value of {names} above 0 have no {}",
                    cols[i].name
                ),
                _ => format!("no value of {names} is above 0"),
            };
            return Err(Columns::new("linechart", cols)
                .fail(format!("--y-log leaves nothing to draw: {why}")));
        }
    }
    let cols = &table.columns;
    let y_left_out = keep_measures(&mut roles.y, cols);
    let x_col = roles.x.map(|i| &cols[i]);
    let x_kind = x_col.map(|c| c.kind);

    // A log scale keeps durations in nanoseconds, labeling each tick in its
    // own unit.
    let x_unit = x_col.filter(|c| c.kind == Kind::Duration).map(|c| {
        if axes.x_log {
            Unit::Nanoseconds
        } else {
            Unit::for_duration(largest(c.values.iter().flatten().copied()))
        }
    });
    let xs: Vec<Option<f64>> = match x_col {
        None => (0..table.rows).map(|i| Some(i as f64)).collect(),
        Some(c) => {
            let size = match c.kind {
                Kind::Datetime => 1000.0,
                _ => x_unit.map_or(1.0, Unit::size),
            };
            c.values.iter().map(|v| v.map(|v| v / size)).collect()
        }
    };

    // Series, in the order first seen among rows that have an x.
    let series_name = |row: usize| {
        roles
            .by
            .iter()
            .map(|&i| label(&cols[i].cells[row]))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let mut series_names: Vec<String> = Vec::new();
    let mut series_of: Vec<Option<usize>> = vec![None; table.rows];
    let mut index: HashMap<String, usize> = HashMap::new();
    for row in (0..table.rows).filter(|&r| xs[r].is_some()) {
        let name = series_name(row);
        let next = series_names.len();
        let s = *index.entry(name).or_insert_with_key(|name| {
            series_names.push(name.clone());
            next
        });
        series_of[row] = Some(s);
    }

    // At most MAX_LINES lines: the largest series by total when the first
    // measure adds up, otherwise the first seen.
    let room = (MAX_LINES / roles.y.len()).max(1);
    let mut kept = vec![true; series_names.len()];
    let mut left_out = Vec::new();
    if series_names.len() > room {
        let first = &cols[roles.y[0]];
        let present = || {
            first
                .values
                .iter()
                .zip(&series_of)
                .filter_map(|(v, s)| Some((*v, (*s)?)))
        };
        let mut order: Vec<usize> = (0..series_names.len()).collect();
        if adds_up(first) {
            let mut totals = vec![0.0; series_names.len()];
            for (v, s) in present() {
                totals[s] += v.unwrap_or(0.0);
            }
            order.sort_by(|&a, &b| totals[b].total_cmp(&totals[a]));
        }
        // Series with no points, as a log scale can leave, go last.
        let mut has_points = vec![false; series_names.len()];
        for (r, s) in series_of.iter().enumerate() {
            if let Some(s) = *s
                && roles.y.iter().any(|&i| cols[i].values[r].is_some())
            {
                has_points[s] = true;
            }
        }
        order.sort_by_key(|&s| !has_points[s]);
        for &s in &order[room..] {
            kept[s] = false;
            left_out.push(series_names[s].clone());
        }
    }
    let drawn: Vec<usize> = (0..table.rows)
        .filter(|&r| series_of[r].is_some_and(|s| kept[s]))
        .collect();
    // What a log scale left out of the lines drawn.
    let x_log_left_out = roles.x.map_or(0, |i| {
        log_left_out[i]
            .iter()
            .filter(|&&r| index.get(&series_name(r)).is_none_or(|&s| kept[s]))
            .count()
    });
    let mut is_drawn = vec![false; table.rows];
    for &r in &drawn {
        is_drawn[r] = true;
    }
    let mut y_log_left_out: Vec<usize> = roles
        .y
        .iter()
        .map(|&i| log_left_out[i].iter().filter(|&&r| is_drawn[r]).count())
        .collect();
    if y_log_left_out.iter().all(|&n| n == 0) {
        y_log_left_out.clear();
    }

    let mut measures: Vec<Measure> = roles
        .y
        .iter()
        .map(|&i| Measure {
            column: cols[i].name.clone(),
            kind: cols[i].kind,
            unit: None,
        })
        .collect();
    axes.check(|kind| measures.iter().any(|m| m.kind == kind))?;
    let panels = axis_groups(&roles.y, cols, &drawn, &mut measures, &axes);

    let zone = x_col
        .filter(|c| c.kind == Kind::Datetime && !c.naive)
        .map(|_| table.zone.clone());
    let calendar = zone.clone().unwrap_or_default();
    let mut local_grid = false;
    let spacing = match x_col {
        Some(c) if c.kind == Kind::Datetime => {
            // A daily series is regular in local time even across a
            // daylight saving change, when a day is 23 or 25 hours long.
            let times = |local: bool, rows: &mut dyn Iterator<Item = &usize>| {
                let mut t: Vec<i64> = rows
                    .map(|&r| c.values[r].unwrap() as i64)
                    .map(|t| if local { calendar.wall(t) } else { t })
                    .collect();
                t.sort_unstable();
                t.dedup();
                t
            };
            const DAY_US: i64 = 86_400_000_000;
            let all = times(false, &mut drawn.iter());
            let found = grid_step(&all).map(|step| (step, false)).or_else(|| {
                let step = grid_step(&times(true, &mut drawn.iter()))?;
                (step >= DAY_US).then_some((step, true))
            });
            match found {
                None if all.len() < 4 => Spacing::Few,
                None => Spacing::Irregular,
                Some((step, local)) => {
                    local_grid = local;
                    let all = times(local, &mut drawn.iter());
                    let grid = ((all[all.len() - 1] - all[0]) / step + 1) as usize;
                    let gaps = (0..series_names.len())
                        .filter(|&s| kept[s])
                        .map(|s| {
                            let mut rows = drawn.iter().filter(|&&r| series_of[r] == Some(s));
                            grid - times(local, &mut rows).len()
                        })
                        .sum();
                    Spacing::Regular {
                        step: step as f64 / 1000.0,
                        gaps,
                    }
                }
            }
        }
        _ => Spacing::Unchecked,
    };
    // Lines break at gaps in the times the grid was found in.
    let break_after = match spacing {
        Spacing::Regular { step, .. } => Some(step * 1.5),
        _ => None,
    };
    let grid_x = |x: f64| {
        if local_grid {
            calendar.wall((x * 1000.0) as i64) as f64 / 1000.0
        } else {
            x
        }
    };

    let mut rows_of: Vec<Vec<usize>> = vec![Vec::new(); series_names.len()];
    for &r in &drawn {
        rows_of[series_of[r].unwrap()].push(r);
    }
    let mut lines = Vec::new();
    for (s, rows) in rows_of.iter_mut().enumerate().filter(|(s, _)| kept[*s]) {
        rows.sort_by(|&a, &b| xs[a].unwrap().total_cmp(&xs[b].unwrap()));
        for (m, &i) in roles.y.iter().enumerate() {
            let size = measures[m].unit.map_or(1.0, Unit::size);
            let points: Vec<(f64, Option<f64>)> = rows
                .iter()
                .map(|&r| (xs[r].unwrap(), cols[i].values[r].map(|v| v / size)))
                .collect();
            let (segments, dots) = split_line(&points, break_after, grid_x);
            lines.push(Line {
                series: (!roles.by.is_empty()).then(|| series_names[s].clone()),
                measure: m,
                segments,
                dots,
            });
        }
    }

    let x_out = match (x_col, x_kind) {
        (Some(c), Some(Kind::Datetime)) => {
            // From the points, as the axis is: a lone one is drawn a day
            // wide, half each side.
            let point_x = || {
                lines
                    .iter()
                    .flat_map(|l| l.segments.iter().flatten().chain(&l.dots))
                    .map(|p| p[0])
            };
            let span = point_x().fold(f64::NEG_INFINITY, f64::max)
                - point_x().fold(f64::INFINITY, f64::min);
            let span = if span > 0.0 { span } else { DAY_MS };
            let dates_only = point_x().all(|t| calendar.starts_day(t));
            X::Datetime {
                column: c.name.clone(),
                zone: zone.clone(),
                format: time_format(span, dates_only).to_owned(),
            }
        }
        (Some(c), Some(Kind::Duration)) => X::Duration {
            column: c.name.clone(),
            unit: x_unit.unwrap(),
        },
        (Some(c), _) => X::Number {
            column: c.name.clone(),
        },
        (None, _) => X::Row,
    };
    let steps = spacing == Spacing::Irregular || measures.iter().all(|m| m.kind == Kind::Bool);
    let columns = cols
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let role = if roles.x == Some(i) {
                Role::X
            } else if roles.y.contains(&i) {
                Role::Y
            } else if roles.by.contains(&i) {
                Role::By
            } else if y_left_out.contains(&c.name) {
                Role::Ignored(OVER_LIMIT.to_owned())
            } else {
                Role::Ignored(why_ignored(c, &roles).to_owned())
            };
            ColumnUse::new(c, role)
        })
        .collect();
    Ok(LinePlan {
        rows: table.rows,
        rows_without_x,
        x: x_out,
        y: measures,
        by: roles.by.iter().map(|&i| cols[i].name.clone()).collect(),
        columns,
        panels,
        lines,
        left_out,
        y_left_out,
        spacing,
        steps,
        input_warnings: table.warnings,
        options: ChartOptions::default(),
        axes,
        x_log_left_out,
        y_log_left_out,
    })
}

/// Empties a column's values at or below 0, which a log scale can't show,
/// returning their rows.
fn at_or_below_zero(c: &mut TypedColumn) -> Vec<usize> {
    let rows: Vec<usize> = (c.values.iter().enumerate())
        .filter(|(_, v)| v.is_some_and(|v| v <= 0.0))
        .map(|(r, _)| r)
        .collect();
    c.leave_out(&rows);
    rows
}

/// Names as `a`, `a or b`, or `a, b or c`.
fn or_list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// The x column a log scale can be drawn for: one of numbers or durations.
fn log_x(cols: &[TypedColumn], x: Option<usize>) -> Result<usize, Error> {
    let fail = |message: String| Columns::new("linechart", cols).fail(message);
    match x {
        None => Err(fail(
            "--x-log needs an x of numbers or durations, not the row number; name one with --x"
                .to_owned(),
        )),
        Some(i) if cols[i].kind == Kind::Datetime => Err(fail(format!(
            "--x-log needs an x of numbers or durations, but {} is a datetime column",
            cols[i].name
        ))),
        Some(i) => Ok(i),
    }
}

struct Roles {
    x: Option<usize>,
    y: Vec<usize>,
    by: Vec<usize>,
    y_given: bool,
    by_given: bool,
}

/// Whether a measure's values add up to a total that ranks it: durations,
/// file sizes and counts.
fn adds_up(c: &TypedColumn) -> bool {
    matches!(c.kind, Kind::Duration | Kind::Filesize)
        || (c.kind == Kind::Number && c.integers && c.values.iter().flatten().all(|v| *v >= 0.0))
}

/// Keeps at most MAX_LINES measures, in column order: the largest by total
/// when they all add up, otherwise the first. Returns the names of the rest.
fn keep_measures(y: &mut Vec<usize>, cols: &[TypedColumn]) -> Vec<String> {
    if y.len() <= MAX_LINES {
        return Vec::new();
    }
    let mut order = y.clone();
    if y.iter().all(|&i| adds_up(&cols[i])) {
        let total = |i: usize| cols[i].values.iter().flatten().sum::<f64>();
        order.sort_by(|&a, &b| total(b).total_cmp(&total(a)));
    }
    // Measures with no points, as a log scale can leave, go last.
    order.sort_by_key(|&i| cols[i].values.iter().all(Option::is_none));
    let left_out = order.split_off(MAX_LINES);
    y.retain(|i| !left_out.contains(i));
    left_out.iter().map(|&i| cols[i].name.clone()).collect()
}

fn choose(
    rows: usize,
    cols: &[TypedColumn],
    x: Option<&str>,
    y: &[String],
    by: &[String],
) -> Result<Roles, Error> {
    let columns = Columns::new("linechart", cols);
    let fail = |message: String| columns.fail(message);
    let x_given = columns.find_given(x)?;
    let y_given = columns.find_all(y)?;
    let by_given = columns.find_all(by)?;
    columns.given_once(x_given.iter().chain(&y_given).chain(&by_given).copied())?;
    let kind = |i: usize| cols[i].kind;
    let a_kind = |i: usize| match kind(i) {
        Kind::Empty => "an empty column".to_owned(),
        k => format!("a {} column", k.name()),
    };
    if let Some(i) = x_given
        && !matches!(kind(i), Kind::Datetime | Kind::Number | Kind::Duration)
    {
        return Err(fail(format!(
            "--x {} is {}, not a datetime, number or duration",
            cols[i].name,
            a_kind(i)
        )));
    }
    if let Some(&i) = y_given
        .iter()
        .find(|&&i| !kind(i).is_measure() && kind(i) != Kind::Bool)
    {
        return Err(fail(format!(
            "--y {} is {}, not a number, duration, file size or bool",
            cols[i].name,
            a_kind(i)
        )));
    }

    let all = || 0..cols.len();
    let named_id = |i: usize| names::is_id(&cols[i].name);
    // x: the first datetime, preferring time names; then a sorted measure,
    // if another is left for y; otherwise the row number.
    let x = x_given.or_else(|| {
        let free = |i: &usize| !y_given.contains(i) && !by_given.contains(i);
        let datetimes: Vec<usize> = all()
            .filter(|&i| kind(i) == Kind::Datetime)
            .filter(free)
            .collect();
        let datetime = datetimes
            .iter()
            .find(|&&i| names::is_time(&cols[i].name))
            .or(datetimes.first());
        if let Some(&i) = datetime {
            return Some(i);
        }
        let measures = all()
            .filter(|&i| kind(i).is_measure() && !named_id(i))
            .count();
        let sorted = all().filter(free).find(|&i| {
            matches!(kind(i), Kind::Number | Kind::Duration)
                && !named_id(i)
                && cols[i].values.iter().flatten().is_sorted()
        });
        sorted.filter(|_| measures > 1)
    });

    // y: every measure left that isn't named like an ID, else the bools.
    let y_was_given = !y_given.is_empty();
    let y = if y_given.is_empty() {
        let free = |i: &usize| Some(*i) != x && !by_given.contains(i);
        let measures: Vec<usize> = all()
            .filter(free)
            .filter(|&i| kind(i).is_measure() && !named_id(i))
            .collect();
        if measures.is_empty() {
            all()
                .filter(free)
                .filter(|&i| kind(i) == Kind::Bool)
                .collect()
        } else {
            measures
        }
    } else {
        y_given
    };
    if y.is_empty() {
        return Err(fail(
            "nothing to plot: no number, duration or file-size column; use --y".to_owned(),
        ));
    }

    // by: repeating strings, each kept only if it splits the rows further.
    let by = if by_given.is_empty() {
        let mut kept = Vec::new();
        let mut groups = vec![0; rows];
        let mut count = 1;
        for i in all().filter(|&i| {
            kind(i) == Kind::String
                && Some(i) != x
                && !y.contains(&i)
                && cols[i].distinct > 1
                && !cols[i].unique()
        }) {
            let (split, n) = split_groups(&groups, &cols[i].cells);
            if n > count {
                kept.push(i);
                groups = split;
                count = n;
            }
        }
        kept
    } else {
        by_given.clone()
    };
    Ok(Roles {
        x,
        y,
        by,
        y_given: y_was_given,
        by_given: !by_given.is_empty(),
    })
}

/// Splits each row's group by a column's values: the new groups and their
/// number.
fn split_groups(groups: &[usize], cells: &[Value]) -> (Vec<usize>, usize) {
    let mut ids: HashMap<(usize, Option<&str>), usize> = HashMap::new();
    let split = groups
        .iter()
        .zip(cells)
        .map(|(&g, cell)| {
            let value = cell.as_str().filter(|s| !s.is_empty());
            let next = ids.len();
            *ids.entry((g, value)).or_insert(next)
        })
        .collect();
    (split, ids.len())
}

/// Groups measures that can share an axis, greedily from the largest, and
/// sets each duration's and file size's unit from its axis's range: the
/// ends given and the values inside them, or, on a log scale, nanoseconds
/// and bytes.
fn axis_groups(
    y: &[usize],
    cols: &[TypedColumn],
    drawn: &[usize],
    measures: &mut [Measure],
    axes: &Axes,
) -> Vec<Vec<usize>> {
    let tops: Vec<f64> = y
        .iter()
        .map(|&i| largest(drawn.iter().filter_map(|&r| cols[i].values[r])))
        .collect();
    let mut by_top: Vec<usize> = (0..y.len()).collect();
    by_top.sort_by(|&a, &b| tops[b].total_cmp(&tops[a]));
    let one_number_panel = axes.one_number_panel();
    let mut groups: Vec<(Kind, f64, Vec<usize>)> = Vec::new();
    for m in by_top {
        let kind = measures[m].kind;
        // A measure that's all zero can share any axis of its kind.
        let shares = |g: &&mut (Kind, f64, Vec<usize>)| {
            g.0 == kind
                && (kind != Kind::Number
                    || one_number_panel
                    || tops[m] == 0.0
                    || g.1 <= tops[m] * SHARE_RATIO)
        };
        match groups.iter_mut().find(shares) {
            Some(group) => group.2.push(m),
            None => groups.push((kind, tops[m], vec![m])),
        }
    }
    groups
        .into_iter()
        .map(|(kind, _, mut members)| {
            let (min, max) = axes.y_range(kind, None);
            let inside = |v: &f64| min.is_none_or(|lo| *v >= lo) && max.is_none_or(|hi| *v <= hi);
            let values = members
                .iter()
                .flat_map(|&m| drawn.iter().filter_map(move |&r| cols[y[m]].values[r]))
                .filter(inside);
            let top = largest(values.chain(min).chain(max));
            // A log scale keeps durations and sizes in nanoseconds and
            // bytes, labeling each tick in its own unit.
            let unit = match kind {
                Kind::Duration if axes.y_log => Some(Unit::Nanoseconds),
                Kind::Filesize if axes.y_log => Some(Unit::Bytes),
                Kind::Duration => Some(Unit::for_duration(top)),
                Kind::Filesize => Some(Unit::for_filesize(top)),
                _ => None,
            };
            members.sort_unstable();
            for &m in &members {
                measures[m].unit = unit;
            }
            members
        })
        .collect()
}

/// The step of a regular grid that sorted, distinct times lie on, if they
/// do: the most common step among the first 501, spanning no more than 1.25
/// steps per time, with under a fifth of the grid missing.
fn grid_step(times: &[i64]) -> Option<i64> {
    if times.len() < 4 {
        return None;
    }
    let mut counts: HashMap<i64, (usize, usize)> = HashMap::new();
    for (i, w) in times[..times.len().min(501)].windows(2).enumerate() {
        counts.entry(w[1] - w[0]).or_insert((0, i)).0 += 1;
    }
    // Ties go to the step seen first latest, as the prototype's sort did.
    let (&step, _) = counts.iter().max_by_key(|(_, v)| **v)?;
    let span = times[times.len() - 1] - times[0];
    if span as f64 / step as f64 > times.len() as f64 * 1.25 {
        return None;
    }
    if times.iter().any(|t| (t - times[0]) % step != 0) {
        return None;
    }
    let grid = span / step + 1;
    let missing = grid - times.len() as i64;
    (missing as f64 <= grid as f64 / 5.0).then_some(step)
}

/// Splits a line's points, sorted by x, into runs to join: a line breaks at
/// an empty y, at a gap wider than `break_after` between x values mapped by
/// `grid_x`, and around points that share an x, which become dots.
fn split_line(
    points: &[(f64, Option<f64>)],
    break_after: Option<f64>,
    grid_x: impl Fn(f64) -> f64,
) -> (Vec<Vec<[f64; 2]>>, Vec<[f64; 2]>) {
    let mut segments = Vec::new();
    let mut dots = Vec::new();
    let mut run: Vec<[f64; 2]> = Vec::new();
    let mut i = 0;
    while i < points.len() {
        let x = points[i].0;
        let same = points[i..].iter().take_while(|p| p.0 == x).count();
        let gap = run
            .last()
            .zip(break_after)
            .is_some_and(|(last, limit)| grid_x(x) - grid_x(last[0]) > limit);
        if same > 1 || points[i].1.is_none() || gap {
            segments.extend((!run.is_empty()).then(|| std::mem::take(&mut run)));
        }
        if same > 1 {
            dots.extend(
                points[i..i + same]
                    .iter()
                    .filter_map(|&(x, y)| Some([x, y?])),
            );
        } else if let Some(y) = points[i].1 {
            run.push([x, y]);
        }
        i += same;
    }
    segments.extend((!run.is_empty()).then_some(run));
    (segments, dots)
}

/// The largest absolute value, or 0.
fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.map(f64::abs).fold(0.0, f64::max)
}

/// Why a column the flags made unnecessary is ignored. `--explain` lists these,
/// but `--verbose` doesn't print them: the user chose to leave them out.
const NOT_NEEDED: &str = "not needed";
/// Why a measure past the line limit is ignored. The warning names these, so
/// `--verbose` doesn't print them again.
const OVER_LIMIT: &str = "over the line limit";

fn why_ignored(c: &TypedColumn, roles: &Roles) -> &'static str {
    if names::is_id(&c.name) && c.kind != Kind::String {
        return "named like an ID";
    }
    match c.kind {
        Kind::String if c.unique() => "unique labels",
        Kind::String if c.distinct == 1 => "one value",
        Kind::String if roles.by_given => NOT_NEEDED,
        Kind::String => "doesn't split the lines further",
        Kind::Datetime => "another datetime",
        Kind::Nested | Kind::Mixed | Kind::Empty => c.kind.name(),
        Kind::Bool if !roles.y_given => "a bool beside measures",
        _ => NOT_NEEDED,
    }
}

impl LinePlan {
    fn x_name(&self) -> &str {
        self.x.column().unwrap_or("row")
    }

    fn y_names(&self, sep: &str) -> String {
        let names: Vec<&str> = self.y.iter().map(|m| m.column.as_str()).collect();
        names.join(sep)
    }

    /// The y range given for a measure, in its unit.
    pub(crate) fn y_range(&self, measure: usize) -> (Option<f64>, Option<f64>) {
        let m = &self.y[measure];
        self.axes.y_range(m.kind, m.unit)
    }

    /// For each measure and end, how many of its points lie past the end,
    /// such as `5 points of latency below 1 s`.
    fn clipped(&self) -> Vec<String> {
        let ys = |m: usize| {
            (self.lines.iter())
                .filter(move |l| l.measure == m)
                .flat_map(|l| l.segments.iter().flatten().chain(&l.dots))
                .map(|p| p[1])
        };
        let mut notes = Vec::new();
        for (m, measure) in self.y.iter().enumerate() {
            let (min, max) = self.y_range(m);
            let below = min.map_or(0, |end| ys(m).filter(|&v| v < end).count());
            let above = max.map_or(0, |end| ys(m).filter(|&v| v > end).count());
            // Written from every point of the panel, so its measures'
            // notes give an end the same digits.
            let panel: Vec<f64> = (self.panels.iter()).find(|p| p.contains(&m)).map_or_else(
                || ys(m).collect(),
                |p| p.iter().flat_map(|&n| ys(n)).collect(),
            );
            let ends = if self.axes.y_log {
                ends_in_own_units([min, max], &panel, measure.unit)
            } else {
                ends_in_unit([min, max], &panel, measure.unit)
            };
            let counts = [("below", below), ("above", above)];
            for ((word, n), end) in counts.into_iter().zip(ends) {
                if let (Some(end), true) = (end, n > 0) {
                    let s = if n == 1 { "" } else { "s" };
                    notes.push(format!("{n} point{s} of {} {word} {end}", measure.column));
                }
            }
        }
        notes
    }
}

impl Report for LinePlan {
    fn options(&self) -> &ChartOptions {
        &self.options
    }

    fn explain_options(&self) -> Map<String, Value> {
        let mut out = self.options.explain();
        self.axes.explain(&mut out);
        out
    }

    /// The plan without its points, in plain strings and numbers.
    fn explain(&self) -> Value {
        let join = |items: Vec<String>| items.join(", ");
        let mut out = Map::new();
        out.insert("chart".into(), json!("linechart"));
        out.insert("rows".into(), json!(self.rows));
        out.insert("x".into(), json!(self.x_name()));
        out.insert("y".into(), json!(self.y_names(", ")));
        out.insert("by".into(), json!(self.by.join(", ")));
        let x_kind = match &self.x {
            X::Row => "row number",
            X::Number { .. } => "number",
            X::Duration { .. } => "duration",
            X::Datetime { .. } => "datetime",
        };
        out.insert("x_kind".into(), json!(x_kind));
        if let X::Datetime { zone, format, .. } = &self.x {
            out.insert("time_zone".into(), json!(zone_name(zone.as_ref())));
            out.insert("time_labels".into(), json!(format));
        }
        let units = self
            .y
            .iter()
            .filter_map(|m| Some(format!("{}: {}", m.column, m.unit?.name())));
        let x_unit = match &self.x {
            X::Duration { column, unit } => Some(format!("{column}: {}", unit.name())),
            _ => None,
        };
        out.insert(
            "units".into(),
            json!(join(x_unit.into_iter().chain(units).collect())),
        );
        report::explain_columns(&mut out, &self.columns);
        let panels: Vec<String> = self
            .panels
            .iter()
            .map(|p| join(p.iter().map(|&m| self.y[m].column.clone()).collect()))
            .collect();
        out.insert("panels".into(), json!(panels.join(" | ")));
        let spacing = match &self.spacing {
            Spacing::Unchecked => "not checked".to_owned(),
            Spacing::Few => "too few times to check".to_owned(),
            Spacing::Regular { step, .. } => format!("every {}", duration_text(*step)),
            Spacing::Irregular => "irregular".to_owned(),
        };
        out.insert("spacing".into(), json!(spacing));
        let gaps = match self.spacing {
            Spacing::Regular { gaps, .. } => gaps,
            _ => 0,
        };
        out.insert("gaps".into(), json!(gaps));
        out.insert(
            "drawn_as".into(),
            json!(if self.steps { "steps" } else { "lines" }),
        );
        out.insert("rows_without_x".into(), json!(self.rows_without_x));
        let lines: Vec<Value> = self
            .lines
            .iter()
            .map(|line| {
                let mut l = Map::new();
                if let Some(series) = &line.series {
                    l.insert("series".into(), json!(series));
                }
                l.insert("y".into(), json!(self.y[line.measure].column));
                l.insert("points".into(), json!(line.points()));
                l.insert("segments".into(), json!(line.segments.len()));
                l.insert("dots".into(), json!(line.dots.len()));
                Value::Object(l)
            })
            .collect();
        out.insert("lines".into(), Value::Array(lines));
        out.insert("left_out".into(), json!(self.left_out.join(", ")));
        out.insert("y_left_out".into(), json!(self.y_left_out.join(", ")));
        Value::Object(out)
    }

    fn summary(&self) -> String {
        let mut parts = vec![
            format!("x={}", self.x_name()),
            format!("y={}", self.y_names(",")),
        ];
        if !self.by.is_empty() {
            parts.push(format!("by={}", self.by.join(" · ")));
        }
        let s = if self.rows == 1 { "" } else { "s" };
        parts.push(format!("{} row{s}", self.rows));
        parts.join(", ")
    }

    fn info(&self) -> Vec<String> {
        report::ignored_info(&self.columns, &[NOT_NEEDED, OVER_LIMIT])
            .into_iter()
            .chain(self.clipped())
            .collect()
    }

    fn warnings(&self) -> Vec<String> {
        let list = |items: &[String]| {
            let mut names: Vec<&str> = items.iter().take(5).map(String::as_str).collect();
            if items.len() > 5 {
                names.push("…");
            }
            names.join(", ")
        };
        let zone = match &self.x {
            X::Datetime { zone, .. } => zone.as_ref(),
            _ => None,
        };
        // A column of numbers or times kept as text is never x or y.
        let mut notes =
            report::column_warnings(&self.input_warnings, zone, &self.columns, |column, c| {
                Some(c.almost.as_ref()?.warning(column))
            });
        if !self.y_left_out.is_empty() {
            let n = self.y_left_out.len();
            let s = if n == 1 { "" } else { "s" };
            notes.push(format!(
                "left out {n} column{s}: {}",
                list(&self.y_left_out)
            ));
        }
        if !self.left_out.is_empty() {
            let n = self.left_out.len();
            let what = match (self.y.len(), n) {
                (1, 1) => "line".to_owned(),
                (1, _) => "lines".to_owned(),
                (m, 1) => format!("series ({m} lines)"),
                (m, _) => format!("series ({} lines)", n * m),
            };
            notes.push(format!("left out {n} {what}: {}", list(&self.left_out)));
        }
        if self.rows_without_x > 0 {
            let s = if self.rows_without_x == 1 { "" } else { "s" };
            notes.push(format!(
                "left out {} row{s} with no {}",
                self.rows_without_x,
                self.x_name()
            ));
        }
        const LOG: &str = "at or below 0, which a log scale can't show";
        if self.x_log_left_out > 0 {
            let n = self.x_log_left_out;
            let s = if n == 1 { "" } else { "s" };
            notes.push(format!("left out {n} row{s} with {} {LOG}", self.x_name()));
        }
        let counts: Vec<(usize, &str)> = self
            .y_log_left_out
            .iter()
            .zip(&self.y)
            .filter(|(n, _)| **n > 0)
            .map(|(n, m)| (*n, m.column.as_str()))
            .collect();
        match counts.as_slice() {
            [] => {}
            [(n, column)] => {
                let s = if *n == 1 { "" } else { "s" };
                notes.push(format!("left out {n} point{s} of {column} {LOG}"));
            }
            _ => {
                let total: usize = counts.iter().map(|(n, _)| n).sum();
                let each: Vec<String> = counts.iter().map(|(n, c)| format!("{n} of {c}")).collect();
                notes.push(format!(
                    "left out {total} points {LOG}: {}",
                    each.join(", ")
                ));
            }
        }
        let kinds: Vec<Kind> = self.y.iter().map(|m| m.kind).collect();
        notes.extend(self.axes.warnings(&kinds, self.panels.len()));
        notes
    }
}

/// A step in milliseconds, such as `1 day` or `15 min`.
fn duration_text(ms: f64) -> String {
    let units = [
        (DAY_MS, "day", "days"),
        (3_600_000.0, "h", "h"),
        (60_000.0, "min", "min"),
        (1000.0, "s", "s"),
    ];
    for (size, one, many) in units {
        if ms >= size && (ms / size).fract() == 0.0 {
            let n = ms / size;
            return format!("{n} {}", if n == 1.0 { one } else { many });
        }
    }
    format!("{ms} ms")
}
