//! A line chart's plan, and the messages about it.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::plan::Error;
use crate::plan::axes::{Axes, ends_in_own_units, ends_in_unit};
use crate::plan::counting::Counting;
use crate::plan::pick::NOT_NEEDED;
use crate::plan::report::{self, ColumnUse};
use crate::plan::times::{Calendar, DAY_MS};
use crate::plan::types::{Kind, TypedTable, spelled_flag};
use crate::plan::xy::{Line, Measure, OVER_LIMIT, RepeatedX, Role, Rows, Spacing, X, choose};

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
    /// Rows drawn as dots because they share an x in one line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) repeated_x: Option<RepeatedX>,
    /// A column of quantities that names the lines, though few rows share an
    /// x, so it may be a measure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) quantity_by: Option<String>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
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
    let repeated_x = rows.repeated_x();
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
    let quantity_by = roles.quantity_by.map(|i| cols[i].name.clone());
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
        repeated_x,
        quantity_by,
    })
}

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
        self.axes.y_range(m.kind(), m.unit)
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
        if let X::Datetime {
            calendar, format, ..
        } = &self.x
        {
            out.insert("time_zone".into(), json!(calendar.zone_name()));
            out.insert("time_labels".into(), json!(format));
        }
        let units = self
            .y
            .iter()
            .filter_map(|m| Some(format!("{}: {}", m.column, m.unit?.name())));
        let x_unit = match &self.x {
            X::Duration {
                column,
                counting: Counting { unit, .. },
                ..
            }
            | X::Number {
                column,
                unit: Some(unit),
            } => Some(format!("{column}: {}", unit.name())),
            _ => None,
        };
        out.insert(
            "units".into(),
            json!(join(x_unit.into_iter().chain(units).collect())),
        );
        if let X::Duration { counting, .. } = &self.x
            && let Some(from) = counting.origin(0.0, counting.unit.size())
        {
            out.insert("counts_from".into(), json!(from));
        }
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
            Spacing::Monthly { months, .. } => format!("every {}", months_text(*months)),
            Spacing::Irregular => "irregular".to_owned(),
        };
        out.insert("spacing".into(), json!(spacing));
        let gaps = match self.spacing {
            Spacing::Regular { gaps, .. } | Spacing::Monthly { gaps, .. } => gaps,
            _ => 0,
        };
        out.insert("gaps".into(), json!(gaps));
        let joined = |l: &Line| l.segments.iter().any(|s| s.len() > 1);
        let drawn_as = match (self.lines.iter().any(joined), self.steps) {
            (false, _) => "dots",
            (true, true) => "steps",
            (true, false) => "lines",
        };
        out.insert("drawn_as".into(), json!(drawn_as));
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
            .chain(self.axes.hints(&self.y))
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
        let calendar = match &self.x {
            X::Datetime { calendar, .. } => calendar,
            _ => &Calendar::Written,
        };
        let mut notes = report::column_warnings(&self.input_warnings, calendar, &self.columns);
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
        if let Some(repeated) = &self.repeated_x {
            notes.push(repeated.warning(self.x_name()));
        }
        if let Some(column) = &self.quantity_by {
            let flag = spelled_flag("--y", &format!("{column},{}", self.y_names(",")));
            notes.push(format!(
                "{column} names the lines, as its values repeat; \
                 to draw it as a measure, pass {flag}"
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
        notes.extend(self.axes.warnings(&self.y, self.panels.len()));
        notes
    }
}

/// A step in months, such as `1 month` or `2 years`.
fn months_text(months: i64) -> String {
    let (n, unit) = match months % 12 {
        0 => (months / 12, "year"),
        _ => (months, "month"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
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
