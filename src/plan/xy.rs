//! Planning for charts on the x–y plane: which columns are x, y and by,
//! which series are kept, which measures share an axis, and where lines
//! break.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::axes::{Axes, text};
use super::counting::Counting;
use super::pick::{Flag, LABELS, MEASURES, Picked, Picker, Rule};
use super::times::{Calendar, DAY_US, Grid, StepUnit};
use super::types::{Kind, LeavesOut, Named, TypedColumn, TypedTable, is_gap, label};
use super::units::Unit;
use super::{Error, names, report};

/// The most lines drawn: series times measures.
const MAX_LINES: usize = 10;
/// Measures of a kind share an axis when their largest values are within
/// this factor of each other.
const SHARE_RATIO: f64 = 10.0;
/// Why a measure past the line limit is ignored. The warning names these, so
/// `--verbose` doesn't print them again.
pub(crate) const OVER_LIMIT: &str = "over the line limit";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub(crate) enum X {
    /// No x column: the row number, from 0.
    Row,
    Number {
        column: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<Unit>,
    },
    Duration {
        column: String,
        /// As `Measure`'s.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(flatten)]
        counting: Counting,
    },
    Datetime {
        column: String,
        /// How times, in milliseconds since 1970, are shown.
        #[serde(rename = "zone", default)]
        calendar: Calendar,
        /// The strftime format of the tick labels.
        format: String,
    },
}

impl X {
    pub(crate) fn column(&self) -> Option<&str> {
        match self {
            X::Row => None,
            X::Number { column, .. } | X::Duration { column, .. } | X::Datetime { column, .. } => {
                Some(column)
            }
        }
    }

    /// What the axis's title calls the column.
    pub(crate) fn title(&self) -> Option<&str> {
        match self {
            X::Duration { title, .. } if title.is_some() => title.as_deref(),
            _ => self.column(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Measure {
    pub(crate) column: String,
    /// The column's name without the unit it ends in, as the axis may use
    /// another. None if it has no unit, or if another column drawn would
    /// have the same title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    pub(crate) kind: Kind,
    /// The unit of a duration, file size or percentage.
    pub(crate) unit: Option<Unit>,
    /// The unit in the column's name, if its values were read in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) named: Option<String>,
}

impl Measure {
    pub(crate) fn kind(&self) -> Kind {
        if self.unit == Some(Unit::Percent) {
            Kind::Percent
        } else {
            self.kind
        }
    }

    pub(crate) fn new(column: usize, x: Option<usize>, y: &[usize], cols: &[TypedColumn]) -> Self {
        let c = &cols[column];
        let percent = c.kind == Kind::Percent;
        Self {
            column: c.name.clone(),
            title: without_unit(column, x, y, cols),
            kind: if percent { Kind::Number } else { c.kind },
            unit: percent.then_some(Unit::Percent),
            named: c.named.as_ref().map(|n| n.unit.name.to_owned()),
        }
    }

    /// What titles and legends call the measure.
    pub(crate) fn title(&self) -> &str {
        self.title.as_ref().unwrap_or(&self.column)
    }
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

    fn leaves_out(&self) -> LeavesOut {
        match self {
            Role::X => LeavesOut::Row,
            Role::Y => LeavesOut::Value,
            Role::By | Role::Ignored(_) => LeavesOut::Nothing,
        }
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
    /// The same, for a grid of calendar months, whose lengths differ.
    Monthly { months: i64, gaps: usize },
    /// 4 or more distinct times, on no regular grid.
    Irregular,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Line {
    pub(crate) series: Option<String>,
    /// Index into the chart's measures.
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

/// Rows with a point that shares its x with another in the same line, for a
/// chart that draws those as dots and says so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct RepeatedX {
    pub(crate) rows: usize,
    /// An x that repeats, as the chart would show it.
    pub(crate) example: String,
    /// The columns to split the rows by instead, if one more tells them
    /// apart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) by: Vec<String>,
}

impl RepeatedX {
    /// `10 rows have the same at as another in their line, such as
    /// 2026-12-20 04:00, and are drawn as dots: combine them, or pass --by
    /// sensor_id`.
    pub(crate) fn warning(&self, x: &str) -> String {
        let RepeatedX { rows, example, by } = self;
        let split = if by.is_empty() {
            String::new()
        } else {
            format!(", or pass --by {}", by.join(","))
        };
        format!(
            "{rows} rows have the same {x} as another in their line, such as {example}, \
             and are drawn as dots: combine them{split}"
        )
    }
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
    /// Each row's x: a duration in its axis's unit, a datetime in
    /// milliseconds.
    xs: Vec<Option<f64>>,
    /// The axis of an x of durations.
    counting: Option<Counting>,
    /// How an x of datetimes is shown.
    calendar: Calendar,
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
            let c = &table.columns[i];
            (0..table.rows)
                .filter(|&r| c.values[r].is_none() && !c.misfit(r))
                .count()
        });
        let log_left_out = leave_out_undrawable(&mut table, &roles, axes)?;
        let cols = &table.columns;
        let x_col = roles.x.map(|i| &cols[i]);
        let calendar = x_col.map_or_else(Calendar::default, |c| c.calendar.clone());

        // A log scale keeps durations in nanoseconds, labeling each tick in its
        // own unit.
        let counting = x_col.filter(|c| c.kind == Kind::Duration).map(|c| {
            let unit = if axes.x_log {
                Unit::Nanoseconds
            } else {
                Unit::for_duration(largest(c.values.iter().flatten().copied()))
            };
            Counting { unit, from: None }
        });
        let xs: Vec<Option<f64>> = match x_col {
            None => (0..table.rows).map(|i| Some(i as f64)).collect(),
            Some(c) => {
                let size = match c.kind {
                    Kind::Datetime => 1000.0,
                    _ => counting.map_or(1.0, |c| c.unit.size()),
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
            counting,
            calendar,
            series_names,
            index,
            series_of,
            kept,
            drawn,
        };
        rows.keep_largest();
        if !axes.x_log {
            rows.count_from_lowest();
        }
        Ok(rows)
    }

    /// Counts an x of durations from the lowest one drawn, if that's far from
    /// 0. Called once the lines to draw are known.
    fn count_from_lowest(&mut self) {
        let (roles, cols) = (&self.roles, &self.table.columns);
        let Some(x) = roles.x.filter(|_| self.counting.is_some()) else {
            return;
        };
        let has_y = |r: usize| roles.y.iter().any(|&y| cols[y].values[r].is_some());
        let drawn = self.drawn.iter().filter(|&&r| has_y(r));
        let (low, high) = drawn
            .filter_map(|&r| cols[x].values[r])
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
                (low.min(v), high.max(v))
            });
        let counting = Counting::over(low, high);
        if let Some(from) = counting.from {
            let size = counting.unit.size();
            let scaled = cols[x].values.iter().map(|v| v.map(|v| v / size));
            self.xs = scaled.collect();
            self.counting = Some(Counting {
                from: Some(from / size),
                ..counting
            });
        }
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
    /// total when the first measure adds up and none is a percent,
    /// otherwise the first seen.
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
            if adds_up(first) && roles.y.iter().all(|&i| cols[i].kind != Kind::Percent) {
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
            .map(|&i| Measure::new(i, roles.x, &roles.y, cols))
            .collect();
        axes.check(roles.picked.chart, |kind| {
            measures.iter().any(|m| m.kind() == kind)
        })?;
        let panels = axis_groups(&mut measures, axes, |m| {
            self.drawn
                .iter()
                .filter_map(move |&r| cols[roles.y[m]].values[r])
        });
        Ok((measures, panels))
    }

    /// The name of a column without its unit, for a title: see `Measure`.
    fn without_unit(&self, column: usize) -> Option<String> {
        without_unit(column, self.roles.x, &self.roles.y, &self.table.columns)
    }

    /// How the times drawn are spaced, and the grid they're on if that's
    /// evenly.
    fn spacing(&self) -> (Spacing, Option<Grid<'_>>) {
        let x = self.roles.x.map(|i| &self.table.columns[i]);
        let Some(x) = x.filter(|c| c.kind == Kind::Datetime) else {
            return (Spacing::Unchecked, None);
        };
        let time = |r: usize| x.values[r].unwrap() as i64;
        let mut times: Vec<i64> = self.drawn.iter().map(|&r| time(r)).collect();
        times.sort_unstable();
        times.dedup();
        // Steps shorter than a day must be even in UTC.
        let even = |g: &Grid| g.local.is_none() || g.unit == StepUnit::Months || g.step >= DAY_US;
        let Some(grid) = Grid::of(&times, self.calendar.zone()).filter(even) else {
            let few = times.len() < 4;
            let spacing = if few {
                Spacing::Few
            } else {
                Spacing::Irregular
            };
            return (spacing, None);
        };
        let mut taken: Vec<(Option<usize>, i64)> = (self.drawn.iter())
            .map(|&r| (self.series_of[r], grid.place(time(r))))
            .collect();
        taken.sort_unstable();
        taken.dedup();
        // Not the first and last times', as local times can go back.
        let low = taken.iter().map(|t| t.1).min().unwrap();
        let high = taken.iter().map(|t| t.1).max().unwrap();
        let places = ((high - low) / grid.step + 1) as usize;
        let series = self.kept.iter().filter(|&&kept| kept).count();
        let gaps = places * series - taken.len();
        let spacing = match grid.unit {
            StepUnit::Microseconds => Spacing::Regular {
                step: grid.step as f64 / 1000.0,
                gaps,
            },
            StepUnit::Months => Spacing::Monthly {
                months: grid.step,
                gaps,
            },
        };
        (spacing, Some(grid))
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
        let (spacing, grid) = self.spacing();
        let mut rows_of: Vec<Vec<usize>> = vec![Vec::new(); series_names.len()];
        for &r in drawn {
            rows_of[series_of[r].unwrap()].push(r);
        }
        let mut lines = Vec::new();
        for (s, rows) in rows_of.iter_mut().enumerate().filter(|(s, _)| kept[*s]) {
            rows.sort_by(|&a, &b| xs[a].unwrap().total_cmp(&xs[b].unwrap()));
            let gaps = match (grid, roles.x) {
                (Some(grid), Some(x)) => {
                    let place = |&r: &usize| grid.place(cols[x].values[r].unwrap() as i64);
                    let places: Vec<i64> = rows.iter().map(place).collect();
                    (1..places.len())
                        .filter(|&i| places[i] - places[i - 1] > grid.step)
                        .collect()
                }
                _ => HashSet::new(),
            };
            for (m, &i) in roles.y.iter().enumerate() {
                let size = measures[m].unit.map_or(1.0, Unit::size);
                let points: Vec<(f64, Option<f64>)> = rows
                    .iter()
                    .map(|&r| (xs[r].unwrap(), cols[i].values[r].map(|v| v / size)))
                    .collect();
                let (segments, dots) = split_line(&points, &gaps);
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

    /// The rows drawn that repeat an x in one line. If only one of the rows
    /// at an x has a value for a measure, that's one point, not a repeat.
    pub(crate) fn repeated_x(&self) -> Option<RepeatedX> {
        let (roles, cols) = (&self.roles, &self.table.columns);
        let x = &cols[roles.x?];
        let place = |r: usize| (self.series_of[r], self.xs[r].unwrap());
        let mut sorted = self.drawn.clone();
        sorted.sort_by(|&a, &b| {
            let ((sa, xa), (sb, xb)) = (place(a), place(b));
            sa.cmp(&sb).then(xa.total_cmp(&xb))
        });
        // For each place and measure, the rows whose points are drawn as
        // dots.
        let mut groups: Vec<Vec<usize>> = sorted
            .chunk_by(|&a, &b| place(a) == place(b))
            .filter(|rows| rows.len() > 1)
            .flat_map(|rows| {
                roles.y.iter().map(|&i| {
                    let has_value = |r: &usize| cols[i].values[*r].is_some();
                    rows.iter().copied().filter(has_value).collect()
                })
            })
            .filter(|rows: &Vec<usize>| rows.len() > 1)
            .collect();
        // Measures often have values in the same rows.
        groups.sort();
        groups.dedup();
        let first = groups.first()?[0];
        let rows: HashSet<usize> = groups.iter().flatten().copied().collect();
        let by = (0..cols.len()).find(|&i| self.tells_apart(i, &groups));
        Some(RepeatedX {
            rows: rows.len(),
            example: match x.kind {
                Kind::Datetime => self.calendar.text(x.values[first].unwrap() as i64),
                kind => text(kind, x.values[first].unwrap()),
            },
            by: by.map_or_else(Vec::new, |i| {
                let by = roles.by.iter().chain([&i]);
                by.map(|&i| cols[i].name.clone()).collect()
            }),
        })
    }

    /// Whether splitting the rows by a column too would leave no two of a
    /// group in one line, and still leave lines to draw. A measure can do
    /// that by chance, so it must also look like a key: whole numbers, with
    /// no more different values than the largest group has rows.
    fn tells_apart(&self, column: usize, groups: &[Vec<usize>]) -> bool {
        let Roles {
            x,
            y,
            y_given,
            by,
            picked,
            ..
        } = &self.roles;
        let c = &self.table.columns[column];
        let used = *x == Some(column)
            || by.contains(&column)
            || y_given.contains(&column)
            || *y == [column];
        let needs_day = c.caveats.month.is_some() && picked.skipped(column);
        if used || needs_day || !LABELS.contains(&c.kind) {
            return false;
        }
        let most = if y.contains(&column) || (MEASURES.contains(&c.kind) && !names::is_id(&c.name))
        {
            if !c.integers {
                return false;
            }
            groups.iter().map(Vec::len).max().unwrap_or(0)
        } else {
            self.drawn.len() / 2
        };
        let mut seen = HashSet::new();
        differs(c, groups)
            && (self.drawn.iter()).all(|&r| {
                seen.insert(label(&c.cells[r]));
                seen.len() <= most
            })
    }

    /// The x axis of a chart with points at `xs`, which set how its times
    /// are labeled.
    pub(crate) fn x(&self, xs: impl Iterator<Item = f64> + Clone) -> X {
        let x_col = self.roles.x.map(|i| &self.table.columns[i]);
        match x_col {
            Some(c) if c.kind == Kind::Datetime => {
                // From the points, as the axis is.
                let span = xs.clone().fold(f64::NEG_INFINITY, f64::max)
                    - xs.clone().fold(f64::INFINITY, f64::min);
                let span = if span > 0.0 {
                    span
                } else {
                    self.calendar.around_one()
                };
                let dates_only = xs.clone().all(|t| self.calendar.starts_day(t));
                X::Datetime {
                    column: c.name.clone(),
                    calendar: self.calendar.clone(),
                    format: self.calendar.format(span, dates_only).to_owned(),
                }
            }
            Some(c) => match self.counting {
                Some(counting) => X::Duration {
                    column: c.name.clone(),
                    title: self.roles.x.and_then(|i| self.without_unit(i)),
                    counting,
                },
                None => X::Number {
                    column: c.name.clone(),
                    unit: (c.kind == Kind::Percent).then_some(Unit::Percent),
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
    /// The measures `--y` named.
    y_given: Vec<usize>,
    pub(crate) by: Vec<usize>,
    /// A column of quantities that names the lines, though few rows share an
    /// x, so it may be a measure.
    pub(crate) quantity_by: Option<usize>,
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

/// Picks x, y and by as the flags name them, or else by the rules in the line
/// chart's `--help`. A flag can name a bool as y; otherwise bools are picked
/// only when there's no other measure.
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
            &[Kind::Datetime, Kind::Number, Kind::Duration, Kind::Percent],
            "a datetime, number, percent or duration",
        ),
        Flag::new(Role::Y, "y", y).takes(
            &[
                Kind::Number,
                Kind::Duration,
                Kind::Filesize,
                Kind::Bool,
                Kind::Percent,
            ],
            "a number, percent, duration, file size or bool",
        ),
        Flag::new(Role::By, "by", by).as_written(),
    ];
    let mut pick = Picker::new(chart, cols, &flags)?;
    let datetime = Rule::of(&[Kind::Datetime], "a datetime");
    let dated = datetime.clone().that(|c| !c.is_undated());
    let measure = Rule::of(MEASURES, "a measure").unless_named(names::is_id);
    let bools = Rule::of(&[Kind::Bool], "a bool");
    // A measure left for y, unless it may name the lines and --y doesn't
    // name it.
    let named = pick
        .given(Role::Y)
        .iter()
        .any(|&i| may_name_lines(&cols[i]));
    let left = if named {
        measure.clone()
    } else {
        measure.clone().that(|c| !may_name_lines(c))
    };
    let x = pick.first(
        Role::X,
        &[
            dated.clone().named(names::is_time, "a time"),
            dated,
            datetime,
            Rule::of(
                &[Kind::Number, Kind::Duration, Kind::Percent],
                "a sorted number or duration",
            )
            .unless_named(names::is_id)
            .that(TypedColumn::is_sorted)
            .that(|c| !c.label_like())
            .leaving(Role::Y, &left),
        ],
    );
    // Warn about months that would likely have been x with a day, and don't
    // split the lines by them. Repeated months can still name the lines over
    // an x that varies.
    let x_varies = x.is_some_and(|x| {
        let mut values = cols[x].values.iter().flatten();
        let first = values.next();
        values.any(|v| Some(v) != first)
    });
    let missed = |c: &TypedColumn| {
        let values = || c.cells.iter().filter(|cell| !is_gap(cell));
        let months = || values().map(|cell| label(cell).trim().to_owned());
        let distinct = months().collect::<HashSet<_>>().len();
        distinct > 1 && (distinct == months().count() || !x_varies)
    };
    let x_dated = x.is_some_and(|x| cols[x].kind == Kind::Datetime);
    let months = if x_dated || !pick.given(Role::X).is_empty() {
        None
    } else {
        // Named like a time first, as x is.
        (0..cols.len())
            .filter(|&i| cols[i].caveats.month.is_some() && pick.free(i) && missed(&cols[i]))
            .min_by_key(|&i| !names::is_time(&cols[i].name))
    };
    if let Some(months) = months {
        pick.skip(months);
    }
    let y_given = pick.given(Role::Y).to_vec();
    let by_given = !by.is_empty();
    // by: text whose values repeat, each kept if it splits the rows further.
    // IDs that are mostly numbers, such as 1, 2 and A, are text too. Text
    // can't be a measure, so it's picked before the measures.
    let written = Rule::of(&[Kind::String], "text whose values repeat")
        .as_written()
        .that(|c| c.distinct > 1 && !c.unique());
    // Quantities read from text come later.
    let repeats = (written.clone())
        .that(|c| c.fits() || names::is_id(&c.name))
        .that(|c| !c.only_text_quantities());
    let mut by = pick.given(Role::By).to_vec();
    let mut quantity_by = None;
    if !by_given {
        let mut groups = vec![0; rows];
        let mut count = 1;
        for i in pick.matching(&repeats) {
            if months == Some(i) {
                continue;
            }
            let (split, n) = split_groups(&groups, &cols[i].cells);
            if n > count {
                pick.take(Role::By, i, "text that splits the lines".to_owned());
                by.push(i);
                groups = split;
                count = n;
            }
        }
        // Then other numbers with a few words, such as sizes 38, 40 and XL,
        // or times of day beside dates, if they tell apart the rows that
        // would share an x in a line.
        let mut words = pick.matching(&written.that(|c| !c.fits()));
        words.extend(pick.matching(&repeating_times()));
        if let Some(x) = x.filter(|_| !words.is_empty()) {
            let shared = sharing_x(&groups, &cols[x]);
            if let Some(i) = telling_apart(cols, words, &shared) {
                pick.take(Role::By, i, "tells apart rows that share an x".to_owned());
                by.push(i);
                (groups, count) = split_groups(&groups, &cols[i].cells);
            }
        }
        // Then durations, sizes or percents read from text whose values
        // repeat, such as 1m and 5m or 50% and 99%, as text is, while a
        // measure is left. Where most rows share an x with another in their
        // line, one must differ among most of those rows, since one that
        // changes only with x is a measure. Where few do, one may split rows
        // not yet split, with a warning, if it has few values and no measure
        // left is of its kind; a percent there is a measure.
        let labels = Rule::of(
            &[Kind::Duration, Kind::Filesize, Kind::Percent],
            "quantities that split the lines",
        )
        .that(TypedColumn::label_like);
        for i in pick.matching(&labels) {
            let c = &cols[i];
            let shared = x.map_or_else(Vec::new, |x| sharing_x(&groups, &cols[x]));
            let sharing: usize = shared.iter().map(Vec::len).sum();
            let placed = x.map_or(0, |x| cols[x].values.iter().flatten().count());
            let long = !shared.is_empty() && sharing * 2 >= placed;
            let mut left = if y_given.is_empty() {
                pick.matching(&measure)
            } else {
                y_given.clone()
            };
            left.retain(|&j| j != i);
            let fits = if long {
                shared.iter().filter(|rows| varies(c, rows)).count() * 2 > shared.len()
            } else {
                by.is_empty()
                    && c.kind != Kind::Percent
                    && c.distinct <= 5
                    && !left.iter().any(|&j| cols[j].kind == c.kind)
            };
            let (split, n) = split_groups(&groups, &c.cells);
            if fits && !left.is_empty() && n > count {
                pick.take(Role::By, i, "quantities that split the lines".to_owned());
                by.push(i);
                if !long {
                    quantity_by = Some(i);
                }
                (groups, count) = (split, n);
            }
        }
    }
    let y = pick.all(Role::Y, &[measure, bools.clone()]);
    if y.is_empty() {
        return Err(pick.fail(
            "nothing to plot: no number, percent, duration or file-size column; use --y".to_owned(),
        ));
    }

    let mut left = Vec::new();
    if y_given.is_empty() {
        let bools = bools.unless_named(names::is_id);
        left.push((pick.matching(&bools), "a bool beside measures"));
    }
    if !by_given {
        let mut repeats = pick.matching(&repeats);
        repeats.retain(|&i| months != Some(i));
        left.push((repeats, "doesn't split the lines further"));
    }
    let mut picked = pick.done();
    for (columns, why) in left {
        for i in columns {
            picked.leave_out(i, why);
        }
    }
    Ok(Roles {
        x,
        y,
        y_given,
        by,
        quantity_by,
        picked,
    })
}

/// Splits each row's group by a column's values: the new groups and their
/// number.
pub(crate) fn split_groups(groups: &[usize], cells: &[Value]) -> (Vec<usize>, usize) {
    let mut ids: HashMap<(usize, String), usize> = HashMap::new();
    let split = groups
        .iter()
        .zip(cells)
        .map(|(&g, cell)| {
            let next = ids.len();
            *ids.entry((g, label(cell))).or_insert(next)
        })
        .collect();
    (split, ids.len())
}

/// The rows of each group that share an x, where more than one does.
pub(crate) fn sharing_x(groups: &[usize], x: &TypedColumn) -> Vec<Vec<usize>> {
    let mut rows: HashMap<(usize, u64), Vec<usize>> = HashMap::new();
    for (r, (&g, x)) in groups.iter().zip(&x.values).enumerate() {
        if let Some(x) = x {
            rows.entry((g, x.to_bits())).or_default().push(r);
        }
    }
    rows.into_values().filter(|rows| rows.len() > 1).collect()
}

/// Times of day that repeat, as they do beside dates.
pub(crate) fn repeating_times<R>() -> Rule<R> {
    Rule::of(&[Kind::Datetime], "times of day that repeat")
        .that(TypedColumn::is_undated)
        .that(|c| c.distinct > 1 && !c.unique())
}

/// The first of `words`, columns of numbers with a few words or of times of
/// day, that tells apart the rows in each of `shared`, which would otherwise
/// be drawn at one x, and has no more different values than the largest of
/// them has rows.
pub(crate) fn telling_apart(
    cols: &[TypedColumn],
    words: Vec<usize>,
    shared: &[Vec<usize>],
) -> Option<usize> {
    let most = shared.iter().map(Vec::len).max().unwrap_or(0);
    words
        .into_iter()
        .find(|&i| cols[i].distinct <= most && differs(&cols[i], shared))
}

/// Whether a column has a different value in each row of a group, for every
/// group.
pub(crate) fn differs(c: &TypedColumn, groups: &[Vec<usize>]) -> bool {
    groups.iter().all(|rows| {
        let mut seen = HashSet::new();
        rows.iter().all(|&r| seen.insert(label(&c.cells[r])))
    })
}

/// Whether a column has more than one value among some rows.
fn varies(c: &TypedColumn, rows: &[usize]) -> bool {
    let first = label(&c.cells[rows[0]]);
    rows.iter().any(|&r| label(&c.cells[r]) != first)
}

/// Whether a column may name the lines rather than be drawn: repeating
/// quantities, unless sorted, as a measure that grows with x is, or
/// percents, which split lines only where rows share an x.
fn may_name_lines(c: &TypedColumn) -> bool {
    c.label_like() && !c.is_sorted() && c.kind != Kind::Percent
}

/// Groups measures that can share an axis, greedily from the largest, and
/// sets each duration's and file size's unit from its axis's range: the
/// ends given and the values inside them, or, on a log scale, nanoseconds
/// and bytes.
pub(crate) fn axis_groups<I: Iterator<Item = f64>>(
    measures: &mut [Measure],
    axes: &Axes,
    values: impl Fn(usize) -> I,
) -> Vec<Vec<usize>> {
    let tops: Vec<f64> = (0..measures.len()).map(|m| largest(values(m))).collect();
    let mut by_top: Vec<usize> = (0..measures.len()).collect();
    by_top.sort_by(|&a, &b| tops[b].total_cmp(&tops[a]));
    let mut groups: Vec<(Kind, f64, Vec<usize>)> = Vec::new();
    for m in by_top {
        let kind = measures[m].kind();
        // A measure that's all zero can share any axis of its kind.
        let shares = |g: &&mut (Kind, f64, Vec<usize>)| {
            g.0 == kind && (axes.one_panel(kind) || tops[m] == 0.0 || g.1 <= tops[m] * SHARE_RATIO)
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
            let values = members.iter().flat_map(|&m| values(m)).filter(inside);
            let top = largest(values.chain(min).chain(max));
            // A log scale keeps durations and sizes in nanoseconds and
            // bytes, labeling each tick in its own unit.
            let unit = match kind {
                Kind::Duration if axes.y_log => Some(Unit::Nanoseconds),
                Kind::Filesize if axes.y_log => Some(Unit::Bytes),
                Kind::Duration => Some(Unit::for_duration(top)),
                Kind::Filesize => Some(Unit::for_filesize(top)),
                Kind::Percent => Some(Unit::Percent),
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

fn without_unit(
    column: usize,
    x: Option<usize>,
    y: &[usize],
    cols: &[TypedColumn],
) -> Option<String> {
    let title = cols[column].named.as_ref()?.title.as_deref()?;
    let same = |other: &str| {
        other == title || Named::of(other).is_some_and(|n| n.title.as_deref() == Some(title))
    };
    let mut others = x.iter().chain(y).filter(|&&i| i != column);
    let taken = x.is_none() && title == "row";
    (!taken && !others.any(|&i| same(&cols[i].name))).then(|| title.to_owned())
}

/// Splits a line's points, sorted by x, into runs to join: a line breaks at
/// an empty y, before the points in `gaps`, which follow a missing time, and
/// around points that share an x, which become dots. An empty y beside one
/// value at the same x isn't a break.
fn split_line(
    points: &[(f64, Option<f64>)],
    gaps: &HashSet<usize>,
) -> (Vec<Vec<[f64; 2]>>, Vec<[f64; 2]>) {
    debug_assert!(
        points.is_sorted_by(|a, b| a.0 <= b.0),
        "points are in order"
    );
    let mut segments = Vec::new();
    let mut dots = Vec::new();
    let mut run: Vec<[f64; 2]> = Vec::new();
    let mut i = 0;
    while i < points.len() {
        let x = points[i].0;
        let same = points[i..].iter().take_while(|p| p.0 == x).count();
        let ys = points[i..i + same].iter().filter_map(|p| p.1);
        let values = ys.clone().count();
        if values != 1 || gaps.contains(&i) {
            segments.extend((!run.is_empty()).then(|| std::mem::take(&mut run)));
        }
        let into = if values > 1 { &mut dots } else { &mut run };
        into.extend(ys.map(|y| [x, y]));
        i += same;
    }
    segments.extend((!run.is_empty()).then_some(run));
    (segments, dots)
}

/// The largest absolute value, or 0.
fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.map(f64::abs).fold(0.0, f64::max)
}
