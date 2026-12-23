//! The layout of charts on the x–y plane: a legend, stacked panels that share
//! the x axis, and the x axis under the last panel. Also each line's color and
//! dash.

use super::axes::{self, Scale, XAxis};
use super::layout::{Area, EDGE, LABEL_SHARE, Label};
use super::legend::Legend;
use super::theme::{self, Colors, Lines};
use super::title::Title;
use super::warnings::{Placed, Warnings};
use super::{Height, Style, Theme};
use crate::kit::color::Rgb;
use crate::kit::scene::Anchor;
use crate::kit::scene::font;
use crate::plan::axes::Axes;
use crate::plan::times::DAY_MS;
use crate::plan::units::Unit;
use crate::plan::xy::{Line, Measure, X};
use crate::plan::{Kind, Zone};

/// Text size in CSS pixels.
const FONT: f64 = 12.0;
/// The height of a line of text.
const ROW: f64 = 18.0;
/// The height of a panel's title, which leaves room for the top tick label.
const TITLE: f64 = 24.0;
const PAD: f64 = 8.0;
/// Space between stacked panels.
const GAP: f64 = 10.0;
/// Space between tick labels and the plot.
const TICK: f64 = 5.0;
/// Dashes for measures sharing a panel, when color already tells series
/// apart.
const DASHES: [Option<(f64, f64)>; 4] =
    [None, Some((6.0, 4.0)), Some((1.5, 3.0)), Some((12.0, 4.0))];

/// The parts of a chart's plan that `layout` needs.
pub(crate) struct Xy<'a> {
    pub(crate) x: &'a X,
    pub(crate) y: &'a [Measure],
    /// Stacked panels, top first, each holding indexes into `y`.
    pub(crate) panels: &'a [Vec<usize>],
    pub(crate) axes: &'a Axes,
    /// Every point, in runs, each with its measure's index in `y`.
    pub(crate) points: Vec<(usize, &'a [[f64; 2]])>,
    /// The chart's title, at the top.
    pub(crate) title: Option<&'a str>,
    /// The x axis's title, before its unit or zone, or `None` to leave it
    /// out.
    pub(crate) x_title: Option<String>,
}

impl Xy<'_> {
    /// Every point's x.
    fn xs(&self) -> impl Iterator<Item = f64> {
        self.points.iter().flat_map(|(_, run)| *run).map(|p| p[0])
    }
}

/// What a legend shows, before it's placed.
#[derive(Default)]
pub(crate) struct Key {
    pub(crate) title: Option<String>,
    pub(crate) entries: Vec<Entry>,
    /// Whether the entries name the measures. If so, a panel with several
    /// doesn't name them too.
    pub(crate) names_measures: bool,
}

pub(crate) struct Entry {
    pub(crate) label: String,
    pub(crate) color: Rgb,
    pub(crate) dash: Option<(f64, f64)>,
}

/// How each line looks: its color, and its dash when measures share a
/// panel.
pub(crate) struct Looks<'a> {
    lines: &'a [Line],
    y: &'a [Measure],
    panels: &'a [Vec<usize>],
    series: Vec<&'a str>,
    dashed: bool,
    colors: Lines,
}

impl<'a> Looks<'a> {
    pub(crate) fn new(
        lines: &'a [Line],
        y: &'a [Measure],
        panels: &'a [Vec<usize>],
        theme: Theme,
    ) -> Looks<'a> {
        let mut series: Vec<&str> = Vec::new();
        for name in lines.iter().filter_map(|l| l.series.as_deref()) {
            if !series.contains(&name) {
                series.push(name);
            }
        }
        let dashed = !series.is_empty() && panels.iter().any(|p| p.len() > 1);
        let count = if series.is_empty() {
            y.len()
        } else {
            series.len()
        };
        Looks {
            lines,
            y,
            panels,
            series,
            dashed,
            colors: theme::lines(theme, count),
        }
    }

    pub(crate) fn panel_of(&self, measure: usize) -> Option<usize> {
        self.panels.iter().position(|p| p.contains(&measure))
    }

    pub(crate) fn dash_of(&self, measure: usize) -> Option<(f64, f64)> {
        let p = &self.panels[self.panel_of(measure).unwrap_or(0)];
        let i = p.iter().position(|&m| m == measure).unwrap_or(0);
        if self.dashed {
            DASHES[i % DASHES.len()]
        } else {
            None
        }
    }

    pub(crate) fn color_of(&self, line: &Line) -> Rgb {
        match &line.series {
            Some(name) => {
                let i = self.series.iter().position(|s| s == name).unwrap_or(0);
                self.colors.color(i)
            }
            None => self.colors.color(line.measure),
        }
    }

    /// The legend's title and entries: series by color, then measures by dash
    /// if they share panels; or the measures by color, with no series.
    pub(crate) fn legend(&self, by: &[String], colors: &Colors) -> Key {
        let lines = &self.colors;
        if self.lines.len() < 2 {
            return Key::default();
        }
        if self.series.is_empty() {
            // Panels with one measure each are named by their titles.
            if self.panels.iter().all(|p| p.len() == 1) {
                return Key::default();
            }
            let entries = self
                .y
                .iter()
                .enumerate()
                .map(|(m, measure)| Entry {
                    label: measure.column.clone(),
                    color: lines.color(m),
                    dash: None,
                })
                .collect();
            return Key {
                title: None,
                entries,
                names_measures: true,
            };
        }
        let mut entries: Vec<Entry> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, name)| Entry {
                label: (*name).to_owned(),
                color: lines.color(i),
                dash: None,
            })
            .collect();
        if self.dashed {
            entries.extend(self.y.iter().enumerate().map(|(m, measure)| Entry {
                label: measure.column.clone(),
                color: colors.text,
                dash: self.dash_of(m),
            }));
        }
        Key {
            title: Some(by.join(" · ")),
            entries,
            names_measures: false,
        }
    }
}

/// A panel, placed: its title above it, where it plots, and its y axis.
pub(crate) struct Panel {
    pub(crate) title: Option<Label>,
    pub(crate) area: Area,
    pub(crate) y: Scale,
    pub(crate) ticks: Vec<(f64, Label)>,
}

/// Where everything goes: the image's size, the legend, the panels and the
/// x axis.
pub(crate) struct Layout {
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) title: Title,
    pub(crate) legend_title: Option<Label>,
    /// Each entry's look, where its swatch goes, and its name.
    pub(crate) legend: Vec<(Entry, (f64, f64), Label)>,
    pub(crate) panels: Vec<Panel>,
    pub(crate) axis: XAxis,
    pub(crate) warnings: Placed,
}

/// Lays out a chart, with a legend whose swatches are `swatch` wide.
pub(crate) fn layout(
    plan: &Xy,
    key: Key,
    swatch: f64,
    warnings: &[String],
    style: &Style,
) -> Layout {
    let width = f64::from(style.width.max(240));
    let heading = Title::new(plan.title, width);
    let names = key.entries.iter().map(|e| e.label.as_str());
    let legend = Legend::new(heading.height, key.title.as_deref(), names, swatch, width);
    let domain = x_domain(plan);
    let x_title = x_title(plan, domain);
    let axis_h = XAxis::height(&x_title);

    let titles: Vec<Option<String>> = plan
        .panels
        .iter()
        .map(|p| panel_title(plan, p, key.names_measures))
        .collect();
    let n = plan.panels.len().max(1) as f64;
    let titles_h: f64 = titles
        .iter()
        .map(|t| if t.is_some() { TITLE } else { PAD })
        .sum();
    let warnings = Warnings::new(warnings, width);
    let chrome = PAD / 2.0 + heading.height + legend.height + titles_h + GAP * (n - 1.0) + axis_h;
    let natural = (width * 0.4 * (1.0 + 0.5 * (n - 1.0))).max(chrome + 60.0 * n);
    let room = |h: u32| f64::from(h) - warnings.height();
    let height = match style.height {
        Height::Auto => natural,
        Height::AtMost(max) => natural.min(room(max)),
        Height::Fill(h) => room(h),
    }
    .max(chrome + 40.0 * n);
    let plot_h = ((height - chrome) / n).floor();
    let drawn = chrome + plot_h * n + warnings.height();
    let height = match style.height {
        Height::Fill(h) => drawn.max(f64::from(h)),
        _ => drawn,
    }
    .ceil();

    // Panels top to bottom, with their y scales. Their tick labels go left
    // of the plots, which start once the widest label fits.
    let label_room = (width * LABEL_SHARE).floor();
    let mut top = PAD / 2.0 + heading.height + legend.height;
    let mut panels = Vec::new();
    for (members, title) in plan.panels.iter().zip(titles) {
        top += if title.is_some() { TITLE } else { PAD };
        let title = title.map(|title| {
            let at = (PAD, top - TITLE + ROW / 2.0);
            Label::within(
                &title,
                at,
                Anchor::Left,
                FONT,
                width - PAD - EDGE,
                width - 2.0 * PAD,
            )
        });
        let range = (top + plot_h, top);
        let bool_panel = members.iter().all(|&m| plan.y[m].kind == Kind::Bool);
        let log = plan.axes.y_log && !bool_panel;
        let (domain, ticks) = if bool_panel {
            let ticks = vec![(0.0, "false".to_owned()), (1.0, "true".to_owned())];
            ((0.0, 1.0), ticks)
        } else {
            // A panel's measures share a kind and a unit, so a range.
            let measure = &plan.y[members[0]];
            let (min, max) = plan.axes.y_range(measure.kind, measure.unit);
            let values = || {
                plan.points
                    .iter()
                    .filter(|(m, _)| members.contains(m))
                    .flat_map(|(_, run)| *run)
                    .map(|p| p[1])
                    .filter(|&v| min.is_none_or(|lo| v >= lo) && max.is_none_or(|hi| v <= hi))
            };
            let extent = values().fold(None, |extent, v| match extent {
                None => Some((v, v)),
                Some((lo, hi)) => Some((v.min(lo), v.max(hi))),
            });
            let count = ((plot_h / 36.0) as usize).max(2);
            if log {
                let (d0, d1) = axes::log_domain(extent, (min, max));
                let ticks = axes::log_ticks(d0, d1, count);
                let units = log_units(plan.y[members[0]].kind);
                let labels = axes::log_labels(&ticks, units, label_room, FONT);
                (
                    (d0, d1),
                    ticks.into_iter().map(|t| t.0).zip(labels).collect(),
                )
            } else {
                let whole = values().chain(min).chain(max).all(|v| v.fract() == 0.0);
                let (d0, d1, step, values) = axes::y_axis(extent, (min, max), count, whole);
                let labels = axes::number_labels(&values, step, label_room, FONT);
                ((d0, d1), values.into_iter().zip(labels).collect())
            }
        };
        let y = Scale { domain, range, log };
        let ticks = ticks
            .into_iter()
            .map(|(v, text)| {
                let label = Label::new(&text, (0.0, y.map(v)), Anchor::Right, FONT, label_room);
                (v, label)
            })
            .collect();
        let area = Area {
            left: 0.0,
            top,
            right: 0.0,
            bottom: top + plot_h,
        };
        panels.push(Panel {
            title,
            area,
            y,
            ticks,
        });
        top += plot_h + GAP;
    }
    let bottom = top - GAP;

    let label_w = panels
        .iter()
        .flat_map(|p| &p.ticks)
        .map(|(_, l)| l.width)
        .fold(0.0, f64::max);
    let left = (PAD + label_w + TICK).ceil();
    let x_log = plan.axes.x_log;
    let axis = XAxis::new((domain, x_log), (left, bottom), width, 0.0, &x_title, |x| {
        fit_ticks(plan, *x, label_room)
    });
    for panel in &mut panels {
        panel.area.left = left;
        panel.area.right = axis.right;
        for (_, label) in &mut panel.ticks {
            label.at.0 = left - TICK;
        }
    }

    let legend_title = legend.title;
    let legend = key
        .entries
        .into_iter()
        .zip(legend.entries)
        .map(|(entry, (at, label))| (entry, at, label))
        .collect();
    Layout {
        width,
        height,
        title: heading,
        legend_title,
        legend,
        panels,
        axis,
        warnings: warnings.place(bottom + axis_h),
    }
}

/// A panel's title, which names its y axis: `--y-title` on a chart with one
/// panel, or the measure with its unit, or the measures, unless the legend
/// names them. A log axis's labels have their own units.
fn panel_title(plan: &Xy, members: &[usize], legend_names: bool) -> Option<String> {
    let unit = members
        .iter()
        .find_map(|&m| plan.y[m].unit)
        .filter(|_| !plan.axes.y_log)
        .map(|u| u.name());
    if let Some(title) = &plan.axes.y_title
        && plan.panels.len() == 1
    {
        return match unit {
            _ if title.is_empty() => None,
            Some(unit) => Some(format!("{title} ({unit})")),
            None => Some(title.clone()),
        };
    }
    let names: Vec<&str> = members.iter().map(|&m| plan.y[m].column.as_str()).collect();
    let names = if names.len() > 1 && legend_names {
        None
    } else {
        Some(names.join(", "))
    };
    match (names, unit) {
        (Some(names), Some(unit)) => Some(format!("{names} ({unit})")),
        (Some(names), None) => Some(names),
        (None, Some(unit)) => Some(format!("({unit})")),
        (None, None) => None,
    }
}

/// The x axis's title: `--x-title` or the column's name, with its unit or
/// zone, or empty to leave the title out. A log axis's labels have their own
/// units.
fn x_title(plan: &Xy, (low, high): (f64, f64)) -> String {
    let Some(title) = plan.x_title.clone() else {
        return String::new();
    };
    match plan.x {
        X::Duration { .. } if plan.axes.x_log => title,
        X::Duration { unit, .. } => format!("{title} ({})", unit.name()),
        X::Datetime { zone, .. } => axes::time_title(&title, zone.as_ref(), low, high),
        X::Row | X::Number { .. } => title,
    }
}

/// The x extent of every point, widened when it's a single value: by a
/// power of 10 each way on a log scale.
fn x_domain(plan: &Xy) -> (f64, f64) {
    let (low, high) = plan
        .xs()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
    if plan.axes.x_log {
        return if low > high {
            (1.0, 10.0)
        } else if low == high {
            (
                (low / 10.0).max(f64::from_bits(1)),
                (high * 10.0).min(f64::MAX),
            )
        } else {
            (low, high)
        };
    }
    let pad = match plan.x {
        X::Datetime { .. } => DAY_MS / 2.0,
        // Adding 1 to a number this large can leave it as it was.
        _ if low.abs() > 1e15 => low.abs() / 10.0,
        _ => 1.0,
    };
    if low > high {
        (0.0, 2.0 * pad)
    } else if low == high {
        ((low - pad).max(f64::MIN), (high + pad).min(f64::MAX))
    } else {
        (low, high)
    }
}

/// As many x ticks as fit without their labels touching. Numbers wider than
/// `room` are in scientific notation.
fn fit_ticks(plan: &Xy, x: Scale, room: f64) -> Vec<(f64, String)> {
    let (low, high) = x.domain;
    if x.log {
        let units = match plan.x {
            X::Duration { .. } => log_units(Kind::Duration),
            _ => &[],
        };
        let make = |count: usize| -> Vec<(f64, String)> {
            let ticks = axes::log_ticks(low, high, count);
            let labels = axes::log_labels(&ticks, units, room, FONT);
            ticks.into_iter().map(|t| t.0).zip(labels).collect()
        };
        let sample = make(2)
            .iter()
            .map(|(_, l)| font::width(l, FONT))
            .fold(0.0, f64::max);
        return axes::fit_ticks(&x, sample, FONT, make);
    }
    let whole = plan.xs().all(|x| x.fract() == 0.0);
    let calendar = match plan.x {
        X::Datetime { zone, .. } => zone.clone().unwrap_or_default(),
        _ => Zone::utc(),
    };
    let make = |count: usize| -> Vec<(f64, String)> {
        match plan.x {
            X::Datetime { format, .. } => axes::time_ticks(low, high, format, count, &calendar),
            _ => {
                let mut step = axes::nice_step(high - low, count);
                if whole {
                    step = step.max(1.0);
                }
                let mut ticks = axes::number_ticks(low, high, step);
                if ticks.is_empty() {
                    // The step is wider than the axis, so it can miss it.
                    step = axes::finer(step);
                    ticks = axes::number_ticks(low, high, step);
                }
                let labels = axes::number_labels(&ticks, step, room, FONT);
                ticks.into_iter().zip(labels).collect()
            }
        }
    };
    let sample = match plan.x {
        X::Datetime { format, .. } => font::width(&calendar.label(low as i64, format), FONT),
        _ => font::width(&axes::number_labels(&[high], 1.0, room, FONT)[0], FONT),
    };
    axes::fit_ticks(&x, sample, FONT, make)
}

/// The units a log axis's labels take for a kind of measure, largest first.
fn log_units(kind: Kind) -> &'static [Unit] {
    match kind {
        Kind::Duration => &Unit::LOG_DURATIONS,
        Kind::Filesize => &Unit::LOG_FILESIZES,
        _ => &[],
    }
}
