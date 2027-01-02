use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::Flags;
use super::draw::NoRoom;
use crate::charts::{ChartOptions, Report};
use crate::plan::Error;
use crate::plan::axes::{Axes, ends_in_own_units, ends_in_unit};
use crate::plan::categories::{self, Category, Direction, Series};
use crate::plan::names;
use crate::plan::report::{self, ColumnUse, Names};
use crate::plan::times::Calendar;
use crate::plan::types::{Kind, TypedTable};
use crate::plan::xy::{Measure, Role, axis_groups, explain_panels};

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
    /// The measures, series and categories over the limits.
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    left_out: Names,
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
        let message = if axes.y_log {
            "--y-log leaves nothing to draw: no positive values"
        } else {
            "nothing to draw: the selected categories have no measure values"
        };
        return Err(Error {
            warnings,
            ..Error::new(chart, message)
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
        left_out: p.left_out,
        summarized: p.summarized.to_owned(),
    })
}

impl BarPlan {
    pub(crate) fn dates(&self) -> bool {
        self.x_kind == Kind::Datetime
    }

    /// The plan's `warnings`, and those about what a layout had `no_room` for.
    /// Categories it cut are counted with those the plan left out.
    pub(super) fn warnings_for_draw(&self, warnings: &[String], no_room: &NoRoom) -> Vec<String> {
        let mut warnings = warnings.to_vec();
        let planned = self.category_cap.map_or(0, |cap| cap.count);
        let total = planned + no_room.categories;
        if total > 0 {
            let warning = categories::cap_warning(total, self.dates());
            let cap = self.category_cap;
            match cap.and_then(|cap| warnings.get_mut(cap.warning_index)) {
                Some(planned) => *planned = warning,
                None => warnings.push(warning),
            }
        }
        warnings.extend_from_slice(&no_room.warnings);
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
        let mut info = self.clipped();
        info.extend(self.axes.hints(&self.y));
        info
    }

    fn ignored(&self) -> Option<String> {
        report::ignored_info(&self.columns, &[categories::OVER_LIMIT])
    }

    fn columns(&self) -> Value {
        report::explain_columns(&self.columns)
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn time_zone(&self) -> Option<String> {
        let times = self.groups.iter().filter_map(|group| group.position);
        self.dates().then(|| self.calendar.zone_name(times))?
    }

    fn left_out(&self) -> Names {
        self.left_out.clone()
    }

    fn explain(&self, out: &mut Map<String, Value>) {
        let categories: Vec<_> = self.groups.iter().map(|group| &group.label).collect();
        out.insert("categories".into(), json!(categories));
        if !self.by.is_empty() {
            let series: Vec<_> = self.series.iter().map(|s| &s.label).collect();
            out.insert("series".into(), json!(series));
        }
        let panels = explain_panels(&self.panels, &self.y, self.axes.y_log);
        out.insert("panels".into(), panels);
        out.insert("summarized".into(), json!(self.summarized));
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
