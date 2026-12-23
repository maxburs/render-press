//! Draws a line chart plan: a legend, stacked panels that share the x axis,
//! and the x axis under the last panel.

use super::plan::LinePlan;
use crate::draw::axes::{self, Scale, XAxis};
use crate::draw::layout::{Area, EDGE, LABEL_SHARE, Label};
use crate::draw::legend::Legend;
use crate::draw::theme::{self, Colors, Lines};
use crate::draw::title::Title;
use crate::draw::warnings::{Placed, Warnings};
use crate::draw::{Height, Style, Theme};
use crate::kit::color::Rgb;
use crate::kit::scene::font;
use crate::kit::scene::{self as canvas, Anchor, Canvas, Scene};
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
const LINE_WIDTH: f64 = 1.5;
/// Space between tick labels and the plot.
const TICK: f64 = 5.0;
const SWATCH: f64 = 16.0;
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

pub(crate) fn draw(plan: &LinePlan, warnings: &[String], style: &Style) -> Scene {
    let colors = theme::colors(style.theme);
    let (looks, layout) = place(plan, warnings, style, &colors);
    paint(plan, &looks, &layout, &colors)
}

/// How a plan's lines look, and where everything goes.
fn place<'a>(
    plan: &'a LinePlan,
    warnings: &[String],
    style: &Style,
    colors: &Colors,
) -> (Looks<'a>, Layout) {
    let looks = Looks::new(&plan.lines, &plan.y, &plan.panels, style.theme);
    let key = if plan.options.legend() {
        looks.legend(&plan.by, colors)
    } else {
        Key::default()
    };
    let runs = |l: &'a Line| {
        let runs = l.segments.iter().chain([&l.dots]);
        runs.map(|run| (l.measure, run.as_slice()))
    };
    let xy = Xy {
        x: &plan.x,
        y: &plan.y,
        panels: &plan.panels,
        axes: &plan.axes,
        points: plan.lines.iter().flat_map(runs).collect(),
        title: plan.options.title(),
        x_title: plan.options.x_title(|| plan.x_name().to_owned()),
    };
    let layout = layout(&xy, key, SWATCH, warnings, style);
    (looks, layout)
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

fn paint(plan: &LinePlan, looks: &Looks, layout: &Layout, colors: &Colors) -> Scene {
    let (width, height) = (layout.width, layout.height);
    let x = &layout.axis.x;
    canvas::scene(width as u32, height as u32, |c| {
        if let Some(background) = colors.background {
            c.rect((0.0, 0.0), (width, height), background);
        }
        layout.title.paint(c, colors.text);
        for (entry, at, label) in &layout.legend {
            swatch(c, *at, entry.color, entry.dash);
            label.paint(c, colors.text);
        }
        if let Some(title) = &layout.legend_title {
            title.paint(c, colors.text);
        }
        for panel in &layout.panels {
            let Area {
                left,
                top,
                right,
                bottom,
            } = panel.area;
            for (v, _) in &panel.ticks {
                let y = panel.y.map(*v);
                c.line((left, y), (right, y), colors.grid, 1.0);
            }
            for (_, label) in &layout.axis.ticks {
                let at = label.at.0;
                c.line((at, top), (at, bottom), colors.grid, 1.0);
            }
            c.line((left, top), (left, bottom), colors.axis, 1.0);
            c.line((left, bottom), (right, bottom), colors.axis, 1.0);
            for (_, label) in &panel.ticks {
                label.paint(c, colors.text);
            }
            if let Some(title) = &panel.title {
                title.paint(c, colors.text);
            }
        }
        for line in &plan.lines {
            let Some(panel) = looks.panel_of(line.measure).map(|p| &layout.panels[p]) else {
                continue;
            };
            let color = looks.color_of(line);
            let at = |p: &[f64; 2]| (x.map(p[0]), panel.y.map(p[1]));
            // Lines are cut where they leave the plot, which a range given
            // can leave points outside of. They're cut by value, so an
            // outlier far past the plot can't overflow a pixel.
            let band = panel.y.domain;
            let inside = |p: &&[f64; 2]| band.0 <= p[1] && p[1] <= band.1;
            for segment in &line.segments {
                if let [point] = segment.as_slice() {
                    if inside(&point) {
                        c.dot(at(point), 2.5, color);
                    }
                    continue;
                }
                let mut points: Vec<(f64, f64)> =
                    segment.iter().map(|p| (x.map(p[0]), p[1])).collect();
                if plan.steps {
                    points = step_after(&points);
                }
                let (runs, alone) = clip(&points, band, |a, b| panel.y.gap(a, b));
                for run in runs {
                    let run: Vec<(f64, f64)> =
                        run.into_iter().map(|(x, v)| (x, panel.y.map(v))).collect();
                    match looks.dash_of(line.measure) {
                        Some(dash) => c.dashed(&run, dash, color, LINE_WIDTH),
                        None => c.path(&run, color, LINE_WIDTH),
                    }
                }
                // A point on an end that the line only touches.
                for (x, v) in alone {
                    c.dot((x, panel.y.map(v)), 2.5, color);
                }
            }
            for dot in line.dots.iter().filter(inside).map(at) {
                c.dot(dot, 2.0, color);
            }
        }
        layout.axis.paint(c, colors);
        layout.warnings.paint(c, colors);
    })
}

fn swatch(c: &mut Canvas, (x, y): (f64, f64), color: Rgb, dash: Option<(f64, f64)>) {
    let points = [(x, y), (x + SWATCH, y)];
    match dash {
        Some(dash) => c.dashed(&points, dash, color, 2.0),
        None => c.path(&points, color, 2.0),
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

/// Points for a step-after line: each value holds until the next point.
fn step_after(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(points.len() * 2);
    for w in points.windows(2) {
        out.push(w[0]);
        out.push((w[1].0, w[0].1));
    }
    out.extend(points.last());
    out
}

/// Points of a line, `(x, y)`.
type Points = Vec<(f64, f64)>;

/// The runs of a line of `(x, y)` points inside a band of y values, `(low,
/// high)`: a line that leaves the band and comes back is two runs. Points
/// inside are kept exactly, and a line leaves at the band's edge exactly; a
/// part that only touches the band isn't a run, but a point inside that no
/// run keeps, on an edge between parts outside, is returned on its own, to
/// be drawn as a dot. `gap(a, b)` is how far `b` is past `a` where the y
/// axis is even, which places the edges.
fn clip(
    points: &[(f64, f64)],
    (low, high): (f64, f64),
    gap: impl Fn(f64, f64) -> f64,
) -> (Vec<Points>, Points) {
    // Below the band, inside it, or above it.
    let side = |y: f64| {
        if y < low {
            -1
        } else if y > high {
            1
        } else {
            0
        }
    };
    let mut runs: Vec<Points> = Vec::new();
    // A repeated point, as a step between equal values gives, adds nothing
    // to a run and isn't alone.
    let mut points = points.to_vec();
    points.dedup();
    let mut in_run = vec![false; points.len()];
    for (i, w) in points.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let (sp, sq) = (side(p.1), side(q.1));
        if sp != 0 && sp == sq {
            continue;
        }
        // Where the segment crosses the edge at `y`, measured from its
        // nearer end so an outlier's size doesn't swamp it. Values whose
        // difference overflows are halved first.
        let half = if gap(p.1, q.1).is_finite() { 1.0 } else { 0.5 };
        let cross = |y: f64| {
            let span = gap(p.1 * half, q.1 * half);
            let from_p = gap(p.1 * half, y * half) / span;
            let from_q = gap(y * half, q.1 * half) / span;
            let x = if from_p <= from_q {
                p.0 + from_p * (q.0 - p.0)
            } else {
                q.0 - from_q * (q.0 - p.0)
            };
            (x, y)
        };
        let edge = |s: i32| if s < 0 { low } else { high };
        let a = if sp == 0 { p } else { cross(edge(sp)) };
        let b = if sq == 0 { q } else { cross(edge(sq)) };
        if a == b {
            continue;
        }
        in_run[i] |= sp == 0;
        in_run[i + 1] |= sq == 0;
        match runs.last_mut() {
            Some(run) if run.last() == Some(&a) => run.push(b),
            _ => runs.push(vec![a, b]),
        }
    }
    let alone = points
        .iter()
        .zip(&in_run)
        .filter(|(p, kept)| !**kept && side(p.1) == 0)
        .map(|(p, _)| *p)
        .collect();
    (runs, alone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::linechart::{Flags, Quantity};
    use crate::charts::{self, Plan, Request};
    use crate::kit::scene::Shape;
    use crate::plan::Options;

    /// A random table and flags: a few rows of dates, times or numbers with
    /// one to three measures or two series, some cells empty, and ranges that
    /// end on a value.
    fn random_chart(mut seed: u64) -> (String, Flags) {
        let mut next = |below: u64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) % below
        };
        let (rows, x, series) = (1 + next(10), next(8), next(3) == 0);
        // Half of the sizes are too large to write out.
        let (x, size) = (x % 4, if x < 4 { 1.5 } else { 1.5e98 });
        let measures = if series { 1 } else { 1 + next(3) };
        let scales: Vec<i32> = (0..measures).map(|_| next(10) as i32 - 3).collect();
        let (irregular, negative) = (next(2) == 0, next(4) == 0);
        let mut data = ["day", "time", "size", "step"][x as usize].to_owned();
        for m in 0..measures {
            data += &format!(",m{m}");
        }
        data += if series { ",team\n" } else { "\n" };
        let (mut at, mut values) = (0, Vec::new());
        for row in 0..rows {
            at += if irregular { 1 + next(40) } else { 1 };
            data += &match x {
                0 => format!("2026-{:02}-{:02}", 1 + at / 28 % 12, 1 + at % 28),
                1 => format!("2026-03-01T{:02}:{:02}:00Z", at / 60 % 24, at % 60),
                2 => format!("{:e}", at as f64 * size),
                _ => format!("{}", at * 1000),
            };
            for scale in &scales {
                let size = next(1000) as f64 * 10f64.powi(*scale);
                let value = if negative && next(2) == 0 {
                    -size
                } else {
                    size
                };
                let empty = next(8) == 0;
                data += &if empty {
                    ",".to_owned()
                } else {
                    format!(",{value}")
                };
                if !empty {
                    values.push(value);
                }
            }
            data += match (series, row % 2) {
                (false, _) => "\n",
                (true, 0) => ",red\n",
                (true, _) => ",blue\n",
            };
        }
        let mut end = || match next(3) {
            0 if !values.is_empty() => {
                vec![Quantity::Number(values[next(values.len() as u64) as usize])]
            }
            _ => Vec::new(),
        };
        let (y_min, y_max) = (end(), end());
        let flags = Flags {
            y_min,
            y_max,
            y_log: next(3) == 0,
            x_log: x >= 2 && next(3) == 0,
            ..Default::default()
        };
        (data, flags)
    }

    /// How far `p` is from the line from `a` to `b`.
    fn distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length == 0.0 {
            0.0
        } else {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
        };
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    #[test]
    fn random_charts_label_their_axes_and_draw_every_point_in_range() {
        // Numbers no shorter in scientific notation, and one x near the
        // largest float.
        let known = ["x,y\n1234567894.5,1\n1234567899,2\n", "x,y\n-1.7e308,5\n"];
        let known = known.map(|data| (data.to_owned(), Flags::default()));
        let mut drawn = 0;
        // Making room for seed 1837's only x label takes several passes.
        let seeds = (0..300).chain([1837]);
        for (data, flags) in seeds.map(random_chart).chain(known) {
            let table = crate::input::read(data.as_bytes()).unwrap();
            let request = Request::Linechart(flags.clone());
            // Some ranges are backwards, or have no value a log scale shows.
            let Ok(Plan::Linechart(plan)) = charts::plan(table, &request, Options::default())
            else {
                continue;
            };
            drawn += 1;
            for (width, height) in [
                (240, Height::Auto),
                (400, Height::AtMost(120)),
                (800, Height::Auto),
                (1600, Height::Fill(416)),
            ] {
                let theme = Theme::Light;
                let style = Style {
                    theme,
                    width,
                    height,
                };
                let about = format!("at width {width}, {flags:?}\n{data}");
                let (looks, layout) = place(&plan, &[], &style, &theme::colors(theme));
                assert!(!layout.axis.ticks.is_empty(), "no x labels: {about}");
                for panel in &layout.panels {
                    assert!(panel.ticks.len() >= 2, "too few y labels: {about}");
                }
                let scene = draw(&plan, &[], &style);
                let labels = Label::drawn(&scene);
                for (i, a) in labels.iter().enumerate() {
                    for b in &labels[..i] {
                        assert!(
                            !a.bounds().overlaps(&b.bounds()),
                            "{:?} overlaps {:?}: {about}",
                            a.text,
                            b.text
                        );
                    }
                }
                for line in &plan.lines {
                    let panel = &layout.panels[looks.panel_of(line.measure).unwrap()];
                    let (min, max) = plan.y_range(line.measure);
                    let color = looks.color_of(line);
                    for p in line.segments.iter().flatten().chain(&line.dots) {
                        if min.is_some_and(|min| p[1] < min) || max.is_some_and(|max| p[1] > max) {
                            continue;
                        }
                        let at = (layout.axis.x.map(p[0]), panel.y.map(p[1]));
                        assert!(
                            (0.0..=f64::from(width)).contains(&at.0)
                                && (0.0..=scene.height).contains(&at.1),
                            "{p:?} is off the image: {about}"
                        );
                        let shown = scene.shapes.iter().any(|shape| match shape {
                            Shape::Dot {
                                at: dot, color: c, ..
                            } => *c == color && distance(at, *dot, *dot) < 1.0,
                            Shape::Path {
                                points, color: c, ..
                            } => {
                                *c == color
                                    && points.windows(2).any(|w| distance(at, w[0], w[1]) < 1.0)
                            }
                            _ => false,
                        });
                        assert!(shown, "{p:?} isn't drawn: {about}");
                    }
                }
            }
        }
        assert!(drawn > 200, "only {drawn} of the charts could be drawn");
    }

    fn linear(a: f64, b: f64) -> f64 {
        b - a
    }

    #[test]
    fn a_line_that_leaves_and_comes_back_is_two_runs() {
        let line = [(0.0, 5.0), (1.0, 15.0), (2.0, 5.0), (3.0, 1.0)];
        assert_eq!(
            clip(&line, (0.0, 10.0), linear).0,
            [
                vec![(0.0, 5.0), (0.5, 10.0)],
                vec![(1.5, 10.0), (2.0, 5.0), (3.0, 1.0)]
            ]
        );
    }

    #[test]
    fn a_line_crossing_the_band_keeps_the_part_inside() {
        assert_eq!(
            clip(&[(0.0, -10.0), (4.0, 30.0)], (0.0, 10.0), linear).0,
            [vec![(1.0, 0.0), (2.0, 10.0)]]
        );
    }

    #[test]
    fn steps_along_an_edge_stay_and_points_touching_it_are_left_alone() {
        // A step that runs along the band's edge is drawn.
        let along = [(0.0, 10.0), (1.0, 10.0), (1.0, 5.0)];
        assert_eq!(
            clip(&along, (0.0, 10.0), linear),
            (vec![along.to_vec()], vec![])
        );
        // A line that comes down to the edge and leaves keeps only the
        // point on it, as does one that comes up to the other edge.
        for touch in [
            [(0.0, 20.0), (1.0, 10.0), (2.0, 20.0)],
            [(0.0, -5.0), (1.0, 0.0), (2.0, -5.0)],
        ] {
            assert_eq!(clip(&touch, (0.0, 10.0), linear), (vec![], vec![touch[1]]));
        }
        // A step between equal values repeats a point, which isn't alone.
        let flat = [(0.0, 5.0), (1.0, 5.0), (1.0, 5.0)];
        assert_eq!(
            clip(&flat, (0.0, 10.0), linear),
            (vec![flat[..2].to_vec()], vec![])
        );
    }

    #[test]
    fn outliers_far_past_the_band_leave_its_edge_beside_the_point_inside() {
        // A point 1e20 above, or 1e308 below, still leaves a line from the
        // edge to the point inside, at nearly the point's x.
        for far in [1e20, -1e308] {
            let runs = clip(&[(0.0, far), (10.0, 0.5)], (0.0, 1.0), linear).0;
            let edge = if far > 0.0 { 1.0 } else { 0.0 };
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0][1], (10.0, 0.5));
            assert_eq!(runs[0][0].1, edge);
            assert!((runs[0][0].0 - 10.0).abs() < 1e-9);
        }
        // From one end of the floats to the other, it crosses the band in
        // the middle.
        let runs = clip(&[(0.0, -f64::MAX), (2.0, f64::MAX)], (-1.0, 1.0), linear).0;
        assert_eq!(runs, [vec![(1.0, -1.0), (1.0, 1.0)]]);
        // Values too small to halve still cross where they should.
        let tiny = 5e-324;
        let runs = clip(&[(0.0, 0.0), (1.0, 2.0 * tiny)], (0.0, tiny), linear).0;
        assert_eq!(runs, [vec![(0.0, 0.0), (0.5, tiny)]]);
    }

    #[test]
    fn a_log_axis_cuts_lines_where_their_logarithms_cross_its_ends() {
        let y = Scale {
            domain: (1.0, 10.0),
            range: (0.0, 1.0),
            log: true,
        };
        let log = |a, b| y.gap(a, b);
        let runs = clip(&[(0.0, 0.1), (1.0, 10.0)], (1.0, 1.0000000005), log).0;
        assert!((runs[0][0].0 - 0.5).abs() < 1e-6, "{runs:?}");
        // Values too close for their own logarithms to differ still cross
        // an end between them.
        let (below, above) = (999999.9999999999, 1000000.0000000001);
        let runs = clip(&[(0.0, below), (1.0, above)], (1e5, 1e6), log).0;
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0][0], (0.0, below));
        assert!(
            (runs[0][1].0 - 0.5).abs() < 0.01 && runs[0][1].1 == 1e6,
            "{runs:?}"
        );
    }
}
