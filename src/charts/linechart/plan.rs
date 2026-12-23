//! Line charts: which columns are x, y and by, which lines are kept, which
//! measures share an axis, and where lines break or step.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::charts::linechart::options::{Axes, ends_in_own_units, ends_in_unit};
use crate::plan::pick::{Flag, MEASURES, NOT_NEEDED, Picked, Picker, Rule};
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
    pub(crate) fn points(&self) -> impl Iterator<Item = &[f64; 2]> + Clone {
        self.segments.iter().flatten().chain(&self.dots)
    }
}

pub(crate) fn plan(
    table: TypedTable,
    x: Option<&str>,
    y: &[String],
    by: &[String],
    axes: Axes,
) -> Result<LinePlan, Error> {
    let roles = choose("linechart", table.rows, &table.columns, x, y, by)?;
    let rows = Rows::new(table, roles, &axes)?;
    let (x_log_left_out, y_log_left_out) = rows.left_out_by_log();
    let (measures, panels) = rows.panels(&axes)?;
    let (lines, spacing) = rows.lines(&measures);
    let x = rows.x(lines.iter().flat_map(Line::points).map(|p| p[0]));
    let steps = spacing == Spacing::Irregular || measures.iter().all(|m| m.kind == Kind::Bool);
    let Rows {
        table,
        roles,
        without_x,
        measures_left_out: y_left_out,
        series_left_out: left_out,
        ..
    } = rows;
    let cols = &table.columns;
    Ok(LinePlan {
        rows: table.rows,
        rows_without_x: without_x,
        x,
        y: measures,
        by: roles.by.iter().map(|&i| cols[i].name.clone()).collect(),
        columns: roles.picked.report(cols),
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

/// The rows of a table that can be drawn on the x–y plane, with each one's x
/// and series. Draws at most MAX_LINES lines, but still has the others' rows.
pub(crate) struct Rows {
    pub(crate) table: TypedTable,
    pub(crate) roles: Roles,
    /// How many rows have an empty x.
    pub(crate) without_x: usize,
    /// The names of the measures and series left out to draw at most
    /// MAX_LINES lines.
    pub(crate) measures_left_out: Vec<String>,
    pub(crate) series_left_out: Vec<String>,
    /// For each column, the rows whose value a log scale can't show.
    log_left_out: Vec<Vec<usize>>,
    /// Each row's x: a duration in `x_unit`, a datetime in milliseconds.
    xs: Vec<Option<f64>>,
    x_unit: Option<Unit>,
    /// The zone an x of datetimes is shown in, or `None` as in `X`.
    zone: Option<Zone>,
    /// The series, in the order first seen among rows that have an x, and
    /// each one's index by its name.
    series_names: Vec<String>,
    index: HashMap<String, usize>,
    /// Each row's series, or `None` if it has no x.
    series_of: Vec<Option<usize>>,
    /// Whether each series is drawn.
    kept: Vec<bool>,
    /// The rows of the series drawn.
    drawn: Vec<usize>,
}

impl Rows {
    /// Fails if there's nothing to draw, or a log scale can't show x.
    pub(crate) fn new(mut table: TypedTable, roles: Roles, axes: &Axes) -> Result<Rows, Error> {
        let without_x = roles.x.map_or(0, |i| {
            table.columns[i]
                .values
                .iter()
                .filter(|v| v.is_none())
                .count()
        });
        let log_left_out = leave_out_undrawable(&mut table, &roles, axes)?;
        let cols = &table.columns;
        let x_col = roles.x.map(|i| &cols[i]);
        let zone = x_col
            .filter(|c| c.kind == Kind::Datetime && !c.naive)
            .map(|_| table.zone.clone());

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

        let mut series_names: Vec<String> = Vec::new();
        let mut series_of: Vec<Option<usize>> = vec![None; table.rows];
        let mut index: HashMap<String, usize> = HashMap::new();
        for row in (0..table.rows).filter(|&r| xs[r].is_some()) {
            let name = roles.series_name(cols, row);
            let next = series_names.len();
            let s = *index.entry(name).or_insert_with_key(|name| {
                series_names.push(name.clone());
                next
            });
            series_of[row] = Some(s);
        }
        let kept = vec![true; series_names.len()];
        let drawn = (0..table.rows)
            .filter(|&r| series_of[r].is_some())
            .collect();
        let mut rows = Rows {
            table,
            roles,
            without_x,
            measures_left_out: Vec::new(),
            series_left_out: Vec::new(),
            log_left_out,
            xs,
            x_unit,
            zone,
            series_names,
            index,
            series_of,
            kept,
            drawn,
        };
        rows.keep_largest();
        Ok(rows)
    }

    /// Keeps at most MAX_LINES lines, counting each measure in each series.
    fn keep_largest(&mut self) {
        let cols = &self.table.columns;
        let y_left_out = keep_measures(&mut self.roles.y, cols);
        for &i in &y_left_out {
            self.roles.picked.leave_out(i, OVER_LIMIT);
        }
        self.measures_left_out = y_left_out.iter().map(|&i| cols[i].name.clone()).collect();
        self.series_left_out = self.keep_series();
    }

    /// Keeps as many series as MAX_LINES leaves room for: the largest by
    /// total when the first measure adds up, otherwise the first seen.
    /// Returns the names of the rest.
    fn keep_series(&mut self) -> Vec<String> {
        let Rows {
            table,
            roles,
            series_names,
            series_of,
            kept,
            drawn,
            ..
        } = self;
        let cols = &table.columns;
        let room = (MAX_LINES / roles.y.len()).max(1);
        let mut left_out = Vec::new();
        if series_names.len() > room {
            let first = &cols[roles.y[0]];
            let present = || {
                first
                    .values
                    .iter()
                    .zip(series_of.iter())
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
            drawn.retain(|&r| series_of[r].is_some_and(|s| kept[s]));
        }
        left_out
    }

    /// What a log scale left out of the lines drawn: how many rows for their
    /// x, and how many points of each measure, empty if there are none.
    pub(crate) fn left_out_by_log(&self) -> (usize, Vec<usize>) {
        let Rows {
            table,
            roles,
            log_left_out,
            index,
            kept,
            drawn,
            ..
        } = self;
        let cols = &table.columns;
        let x_log_left_out = roles.x.map_or(0, |i| {
            log_left_out[i]
                .iter()
                .filter(|&&r| {
                    index
                        .get(&roles.series_name(cols, r))
                        .is_none_or(|&s| kept[s])
                })
                .count()
        });
        let mut is_drawn = vec![false; table.rows];
        for &r in drawn {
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
        (x_log_left_out, y_log_left_out)
    }

    /// The measures, in their units, and the panels they're drawn in: see
    /// `axis_groups`. Fails if a range given can't be drawn.
    pub(crate) fn panels(&self, axes: &Axes) -> Result<(Vec<Measure>, Vec<Vec<usize>>), Error> {
        let (roles, cols) = (&self.roles, &self.table.columns);
        let mut measures: Vec<Measure> = roles
            .y
            .iter()
            .map(|&i| Measure {
                column: cols[i].name.clone(),
                kind: cols[i].kind,
                unit: None,
            })
            .collect();
        axes.check(roles.picked.chart, |kind| {
            measures.iter().any(|m| m.kind == kind)
        })?;
        let panels = axis_groups(&roles.y, cols, &self.drawn, &mut measures, axes);
        Ok((measures, panels))
    }

    /// Whether the times drawn are evenly spaced, and whether that's in
    /// local time rather than in UTC.
    fn spacing(&self) -> (Spacing, bool) {
        let Rows {
            series_names,
            series_of,
            kept,
            drawn,
            ..
        } = self;
        let calendar = self.zone.clone().unwrap_or_default();
        let mut local_grid = false;
        let spacing = match self.roles.x.map(|i| &self.table.columns[i]) {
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
        (spacing, local_grid)
    }

    /// A line per measure for each series kept, broken at gaps in regular
    /// times, and how those times are spaced.
    pub(crate) fn lines(&self, measures: &[Measure]) -> (Vec<Line>, Spacing) {
        let Rows {
            roles,
            xs,
            series_names,
            series_of,
            kept,
            drawn,
            ..
        } = self;
        let cols = &self.table.columns;
        let calendar = self.zone.clone().unwrap_or_default();
        let (spacing, local_grid) = self.spacing();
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
        for &r in drawn {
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
        (lines, spacing)
    }

    /// The x axis of a chart with points at `xs`, which set how its times
    /// are labeled.
    pub(crate) fn x(&self, xs: impl Iterator<Item = f64> + Clone) -> X {
        let x_col = self.roles.x.map(|i| &self.table.columns[i]);
        let calendar = self.zone.clone().unwrap_or_default();
        match x_col {
            Some(c) if c.kind == Kind::Datetime => {
                // From the points, as the axis is: a lone one is drawn a day
                // wide, half each side.
                let span = xs.clone().fold(f64::NEG_INFINITY, f64::max)
                    - xs.clone().fold(f64::INFINITY, f64::min);
                let span = if span > 0.0 { span } else { DAY_MS };
                let dates_only = xs.clone().all(|t| calendar.starts_day(t));
                X::Datetime {
                    column: c.name.clone(),
                    zone: self.zone.clone(),
                    format: time_format(span, dates_only).to_owned(),
                }
            }
            Some(c) => match self.x_unit {
                Some(unit) => X::Duration {
                    column: c.name.clone(),
                    unit,
                },
                None => X::Number {
                    column: c.name.clone(),
                },
            },
            None => X::Row,
        }
    }
}

/// Leaves out what can't be drawn: rows with no x, and values a log scale
/// can't show, returning the rows those left out of each column. Fails if
/// that leaves nothing.
fn leave_out_undrawable(
    table: &mut TypedTable,
    roles: &Roles,
    axes: &Axes,
) -> Result<Vec<Vec<usize>>, Error> {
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
        let i = log_x(roles, &table.columns)?;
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
        return Err(roles.picked.fail(message));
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
            return Err(roles
                .picked
                .fail(format!("--y-log leaves nothing to draw: {why}")));
        }
    }
    Ok(log_left_out)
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
fn log_x(roles: &Roles, cols: &[TypedColumn]) -> Result<usize, Error> {
    let fail = |message: String| roles.picked.fail(message);
    match roles.x {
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

/// The columns picked for each role, by index.
pub(crate) struct Roles {
    pub(crate) x: Option<usize>,
    pub(crate) y: Vec<usize>,
    pub(crate) by: Vec<usize>,
    pub(crate) picked: Picked<Role>,
}

impl Roles {
    /// The name of a row's series.
    fn series_name(&self, cols: &[TypedColumn], row: usize) -> String {
        self.by
            .iter()
            .map(|&i| label(&cols[i].cells[row]))
            .collect::<Vec<_>>()
            .join(" · ")
    }
}

/// Whether a measure's values add up to a total that ranks it: durations,
/// file sizes and counts.
fn adds_up(c: &TypedColumn) -> bool {
    matches!(c.kind, Kind::Duration | Kind::Filesize)
        || (c.kind == Kind::Number && c.integers && c.values.iter().flatten().all(|v| *v >= 0.0))
}

/// Keeps at most MAX_LINES measures, in column order: the largest by total
/// when they all add up, otherwise the first. Returns the rest.
fn keep_measures(y: &mut Vec<usize>, cols: &[TypedColumn]) -> Vec<usize> {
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
    left_out
}

/// Picks the columns, as `--help` says, or as the flags name them.
pub(crate) fn choose(
    chart: &'static str,
    rows: usize,
    cols: &[TypedColumn],
    x: Option<&str>,
    y: &[String],
    by: &[String],
) -> Result<Roles, Error> {
    let flags = [
        Flag::new(Role::X, "x", x).takes(
            &[Kind::Datetime, Kind::Number, Kind::Duration],
            "a datetime, number or duration",
        ),
        Flag::new(Role::Y, "y", y).takes(
            &[Kind::Number, Kind::Duration, Kind::Filesize, Kind::Bool],
            "a number, duration, file size or bool",
        ),
        Flag::new(Role::By, "by", by),
    ];
    let mut pick = Picker::new(chart, cols, &flags)?;
    let datetime = Rule::of(&[Kind::Datetime], "a datetime");
    let measure = Rule::of(MEASURES, "a measure").unless_named(names::is_id);
    let bools = Rule::of(&[Kind::Bool], "a bool");
    let x = pick.first(
        Role::X,
        &[
            datetime.clone().named(names::is_time, "a time"),
            datetime,
            Rule::of(
                &[Kind::Number, Kind::Duration],
                "a sorted number or duration",
            )
            .unless_named(names::is_id)
            .that(TypedColumn::is_sorted)
            .leaving(Role::Y, &measure),
        ],
    );
    let (y_given, by_given) = (!y.is_empty(), !by.is_empty());
    let y = pick.all(Role::Y, &[measure, bools.clone()]);
    if y.is_empty() {
        return Err(pick
            .fail("nothing to plot: no number, duration or file-size column; use --y".to_owned()));
    }

    // by: text whose values repeat, each kept if it splits the rows further.
    let repeats = Rule::of(&[Kind::String], "text whose values repeat")
        .that(|c| c.distinct > 1 && !c.unique());
    let mut by = pick.given(Role::By).to_vec();
    if !by_given {
        let mut groups = vec![0; rows];
        let mut count = 1;
        for i in pick.matching(&repeats) {
            let (split, n) = split_groups(&groups, &cols[i].cells);
            if n > count {
                pick.take(Role::By, i, "text that splits the lines".to_owned());
                by.push(i);
                groups = split;
                count = n;
            }
        }
    }

    let mut left = Vec::new();
    if !y_given {
        let bools = bools.unless_named(names::is_id);
        left.push((pick.matching(&bools), "a bool beside measures"));
    }
    if !by_given {
        left.push((pick.matching(&repeats), "doesn't split the lines further"));
    }
    let mut picked = pick.done();
    for (columns, why) in left {
        for i in columns {
            picked.leave_out(i, why);
        }
    }
    Ok(Roles { x, y, by, picked })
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

/// Why a measure past the line limit is ignored. The warning names these, so
/// `--verbose` doesn't print them again.
pub(crate) const OVER_LIMIT: &str = "over the line limit";

impl LinePlan {
    pub(crate) fn x_name(&self) -> &str {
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
                l.insert("points".into(), json!(line.points().count()));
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
