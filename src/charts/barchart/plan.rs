use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::Flags;
use crate::charts::{ChartOptions, DrawWarnings, Report};
use crate::plan::Error;
use crate::plan::axes::{Axes, ends_in_own_units, ends_in_unit};
use crate::plan::categories::{self, Category, Direction, Series};
use crate::plan::names;
use crate::plan::report::{self, ColumnUse};
use crate::plan::times::Calendar;
use crate::plan::types::{Kind, TypedTable};
use crate::plan::xy::{Measure, Role, axis_groups};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarPlan {
    pub(crate) direction: Direction,
    rows: usize,
    pub(crate) x: String,
    x_kind: Kind,
    pub(crate) x_state: bool,
    pub(crate) y: Vec<Measure>,
    pub(crate) by: Vec<String>,
    pub(crate) groups: Vec<Category>,
    pub(crate) series: Vec<Series>,
    /// How times are shown.
    #[serde(rename = "zone", default)]
    pub(crate) calendar: Calendar,
    pub(crate) dates_only: bool,
    pub(crate) panels: Vec<Vec<usize>>,
    pub(crate) axes: Axes,
    pub(crate) options: ChartOptions,
    columns: Vec<ColumnUse<Role>>,
    warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    category_cap: Option<categories::CategoryCap>,
    summarized: String,
}

pub(super) fn plan(
    direction: Direction,
    flags: &Flags,
    table: TypedTable,
) -> Result<BarPlan, Error> {
    let chart = direction.chart();
    let axes = Axes::new(
        chart,
        flags.y_title.as_deref(),
        (&flags.y_min, &flags.y_max),
        flags.y_log,
        false,
    )?;
    let p = categories::plan(direction, &table, flags.x.as_deref(), &flags.y, &flags.by)?;
    let category_cap = p.category_cap;
    let cols = &table.columns;
    let mut groups = p.groups;
    let mut warnings = p.warnings;
    let y_count = p.y.len();
    let x = cols[p.x].name.clone();
    let x_kind = p.columns[p.x].kind;
    let mut y: Vec<_> =
        p.y.iter()
            .map(|&i| Measure::new(i, Some(p.x), &p.y, cols))
            .collect();
    axes.check(chart, |kind| y.iter().any(|m| m.kind() == kind))?;
    if axes.y_log {
        let mut removed = vec![0; y_count];
        for g in &mut groups {
            for (i, v) in g.values.iter_mut().enumerate() {
                if v.is_some_and(|v| v <= 0.0) {
                    removed[i % y_count] += 1;
                    *v = None;
                }
            }
        }
        for (m, count) in y.iter().zip(removed) {
            if count > 0 {
                let values = if count == 1 { "value" } else { "values" };
                warnings.push(format!(
                    "--y-log left out {count} {values} of {} at or below 0",
                    m.column
                ));
            }
        }
    }
    let values = |m| {
        groups
            .iter()
            .flat_map(move |g| g.values.iter().skip(m).step_by(y_count).copied().flatten())
    };
    if !(0..y_count).any(|m| values(m).next().is_some()) {
        return Err(Error {
            chart,
            message: if axes.y_log {
                "--y-log leaves nothing to draw: no positive values".into()
            } else {
                "nothing to draw: the selected categories have no measure values".into()
            },
            help: (!warnings.is_empty()).then(|| warnings.join("\n")),
        });
    }
    let panels = axis_groups(&mut y, &axes, values);
    for g in &mut groups {
        for (i, v) in g.values.iter_mut().enumerate() {
            if let Some(unit) = y[i % y_count].unit {
                *v = v.map(|v| v / unit.size());
            }
        }
    }
    warnings.extend(axes.warnings(&y, panels.len()));
    Ok(BarPlan {
        direction,
        rows: table.rows,
        x_state: names::is_state(&x),
        x,
        x_kind,
        y,
        by: p.by.iter().map(|&i| cols[i].name.clone()).collect(),
        groups,
        series: p.series,
        calendar: p.calendar,
        dates_only: p.dates_only,
        panels,
        axes,
        options: flags.options.planned(),
        columns: p.columns,
        warnings,
        category_cap,
        summarized: p.summarized.to_owned(),
    })
}

impl BarPlan {
    pub(crate) fn dates(&self) -> bool {
        self.x_kind == Kind::Datetime
    }

    pub(crate) fn warnings_for_draw(&self, plan: &[String], layout: &DrawWarnings) -> Vec<String> {
        let mut warnings = plan.to_vec();
        let planned = self.category_cap.map_or(0, |cap| cap.count);
        let total = planned + layout.categories_left_out;
        let layout_cap_warning = (layout.categories_left_out > 0)
            .then(|| categories::cap_warning(layout.categories_left_out, self.dates()));
        if let Some(cap) = self.category_cap {
            if let Some(warning) = warnings.get_mut(cap.warning_index) {
                *warning = categories::cap_warning(total, self.dates());
            } else {
                warnings.push(categories::cap_warning(total, self.dates()));
            }
        } else if layout.categories_left_out > 0 {
            warnings.push(categories::cap_warning(total, self.dates()));
        }
        warnings.extend(
            layout
                .messages
                .iter()
                .filter(|warning| Some(*warning) != layout_cap_warning.as_ref())
                .cloned(),
        );
        warnings
    }

    fn y_names(&self, sep: &str) -> String {
        self.y
            .iter()
            .map(|m| m.column.as_str())
            .collect::<Vec<_>>()
            .join(sep)
    }

    fn clipped(&self) -> Vec<String> {
        let values = |m: usize| {
            self.groups.iter().flat_map(move |g| {
                g.values
                    .iter()
                    .skip(m)
                    .step_by(self.y.len())
                    .copied()
                    .flatten()
            })
        };
        let mut notes = Vec::new();
        for panel in &self.panels {
            let first = &self.y[panel[0]];
            let (min, max) = self.axes.y_range(first.kind(), first.unit);
            let vs: Vec<_> = panel.iter().flat_map(|&m| values(m)).collect();
            let ends = if self.axes.y_log {
                ends_in_own_units([min, max], &vs, first.unit)
            } else {
                ends_in_unit([min, max], &vs, first.unit)
            };
            for &m in panel {
                for (ended, end, lower) in [(&ends[0], min, true), (&ends[1], max, false)] {
                    if let (Some(ended), Some(end)) = (ended, end) {
                        let count = values(m)
                            .filter(|&v| if lower { v < end } else { v > end })
                            .count();
                        if count > 0 {
                            let word = if lower { "below" } else { "above" };
                            let bars = if count == 1 { "bar" } else { "bars" };
                            notes.push(format!(
                                "{count} {bars} of {} {word} {ended}",
                                self.y[m].column
                            ));
                        }
                    }
                }
            }
        }
        notes
    }
}

impl Report for BarPlan {
    fn summary(&self) -> String {
        let by = if self.by.is_empty() {
            String::new()
        } else {
            format!(", by={}", self.by.join(","))
        };
        format!(
            "x={}, y={}{by}, {} rows",
            self.x,
            self.y_names(","),
            self.rows
        )
    }

    fn warnings(&self) -> Vec<String> {
        self.warnings.clone()
    }

    fn info(&self) -> Vec<String> {
        let mut notes = self.clipped();
        notes.extend(self.axes.hints(&self.y));
        notes.extend(report::ignored_info(
            &self.columns,
            &[categories::OVER_LIMIT],
        ));
        notes
    }

    fn explain(&self) -> Value {
        let mut out = Map::new();
        out.insert("chart".into(), json!(self.direction.chart()));
        out.insert("x".into(), json!(self.x));
        out.insert("x_kind".into(), json!(self.x_kind.name()));
        out.insert("y".into(), json!(self.y_names(", ")));
        out.insert("by".into(), json!(self.by.join(", ")));
        out.insert("rows".into(), json!(self.rows));
        out.insert("summarized".into(), json!(self.summarized));
        out.insert(
            "categories".into(),
            json!(self.groups.iter().map(|g| &g.label).collect::<Vec<_>>()),
        );
        out.insert(
            "series".into(),
            json!(
                self.series
                    .iter()
                    .filter(|_| !self.by.is_empty())
                    .map(|s| &s.label)
                    .collect::<Vec<_>>()
            ),
        );
        out.insert(
            "panels".into(),
            json!(
                self.panels
                    .iter()
                    .map(|p| {
                        p.iter()
                            .map(|&m| self.y[m].column.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            ),
        );
        out.insert(
            "units".into(),
            json!(
                self.y
                    .iter()
                    .filter_map(|m| Some(format!("{}: {}", m.column, m.unit?.name())))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
        if self.dates() {
            out.insert("time_zone".into(), json!(self.calendar.zone_name()));
        }
        report::explain_columns(&mut out, &self.columns);
        out.into()
    }

    fn options(&self) -> &ChartOptions {
        &self.options
    }

    fn explain_options(&self) -> Map<String, Value> {
        let mut out = self.options.explain();
        self.axes.explain(&mut out);
        out
    }
}
