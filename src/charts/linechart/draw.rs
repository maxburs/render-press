//! Draws a line chart plan: a legend, stacked panels that share the x axis,
//! and the x axis under the last panel.

use plotters::style::RGBColor;

use super::plan::{Line, LinePlan, X};
use crate::draw::axes::{self, Linear};
use crate::draw::theme::{self, Colors, Lines};
use crate::draw::warnings::Warnings;
use crate::draw::{Height, Style};
use crate::kit::svg::font;
use crate::kit::svg::{self as canvas, Anchor, Canvas};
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

struct Entry {
    label: String,
    color: RGBColor,
    dash: Option<(f64, f64)>,
}

struct Panel {
    title: Option<String>,
    y: Linear,
    ticks: Vec<(f64, String)>,
}

pub(crate) fn draw(plan: &LinePlan, warnings: &[String], style: &Style) -> String {
    let colors = theme::colors(style.theme);
    let width = f64::from(style.width.max(240));
    let mut series: Vec<&str> = Vec::new();
    for name in plan.lines.iter().filter_map(|l| l.series.as_deref()) {
        if !series.contains(&name) {
            series.push(name);
        }
    }
    let dashed = !series.is_empty() && plan.panels.iter().any(|p| p.len() > 1);
    let lines = theme::lines(
        style.theme,
        if series.is_empty() {
            plan.y.len()
        } else {
            series.len()
        },
    );
    let panel_of = |measure: usize| plan.panels.iter().position(|p| p.contains(&measure));
    let dash_of = |measure: usize| {
        let p = &plan.panels[panel_of(measure).unwrap_or(0)];
        let i = p.iter().position(|&m| m == measure).unwrap_or(0);
        if dashed {
            DASHES[i % DASHES.len()]
        } else {
            None
        }
    };
    let color_of = |line: &Line| match &line.series {
        Some(name) => lines.color(series.iter().position(|s| s == name).unwrap_or(0)),
        None => lines.color(line.measure),
    };

    let (title, entries) = legend(plan, &series, &colors, &lines, dashed, &dash_of);
    let legend_rows = place_legend(title.as_deref(), &entries, width);
    let rows = legend_rows
        .iter()
        .map(|(_, row)| row + 1)
        .max()
        .unwrap_or(0);

    let titles: Vec<Option<String>> = plan
        .panels
        .iter()
        .map(|p| panel_title(plan, p, series.is_empty()))
        .collect();
    let n = plan.panels.len().max(1) as f64;
    let legend_h = if rows > 0 {
        rows as f64 * ROW + 4.0
    } else {
        0.0
    };
    let titles_h: f64 = titles
        .iter()
        .map(|t| if t.is_some() { TITLE } else { PAD })
        .sum();
    let x_axis_h = TICK + 2.0 * ROW + 2.0;
    let warnings = Warnings::new(warnings, width);
    let chrome = PAD / 2.0 + legend_h + titles_h + GAP * (n - 1.0) + x_axis_h;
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

    // Panels top to bottom, with their y scales.
    let mut top = PAD / 2.0 + legend_h;
    let mut panels = Vec::new();
    for (members, title) in plan.panels.iter().zip(titles) {
        top += if title.is_some() { TITLE } else { PAD };
        let range = (top + plot_h, top);
        let bool_panel = members.iter().all(|&m| plan.y[m].kind == Kind::Bool);
        let (y, ticks) = if bool_panel {
            let ticks = vec![(0.0, "false".to_owned()), (1.0, "true".to_owned())];
            (
                Linear {
                    domain: (0.0, 1.0),
                    range,
                },
                ticks,
            )
        } else {
            let values = || {
                plan.lines
                    .iter()
                    .filter(|l| members.contains(&l.measure))
                    .flat_map(|l| l.segments.iter().flatten().chain(&l.dots))
                    .map(|p| p[1])
            };
            let (low, high) = values().fold((0.0f64, 0.0f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
            let mut count = ((plot_h / 36.0) as usize).max(2);
            if values().all(|v| v.fract() == 0.0) {
                count = count.min((high - low).max(1.0) as usize);
            }
            let (d0, d1, step) = axes::y_domain(low, high, count);
            let ticks = axes::number_ticks(d0, d1, step)
                .into_iter()
                .map(|v| (v, axes::format_number(v, step)))
                .collect();
            (
                Linear {
                    domain: (d0, d1),
                    range,
                },
                ticks,
            )
        };
        panels.push(Panel { title, y, ticks });
        top += plot_h + GAP;
    }
    let bottom = top - GAP;

    let label_w = panels
        .iter()
        .flat_map(|p| &p.ticks)
        .map(|(_, l)| font::width(l, FONT))
        .fold(0.0, f64::max);
    let left = (PAD + label_w + TICK).ceil();
    let domain = x_domain(plan);
    let mut right = width - PAD;
    let mut x_ticks = Vec::new();
    let mut x = Linear {
        domain,
        range: (left, right),
    };
    // Leave room for the last tick label, which is centered on its tick.
    for _ in 0..2 {
        x = Linear {
            domain,
            range: (left, right),
        };
        x_ticks = fit_ticks(plan, x);
        let overflow = x_ticks.last().map_or(0.0, |(v, l)| {
            x.map(*v) + font::width(l, FONT) / 2.0 - (width - 2.0)
        });
        if overflow <= 0.0 {
            break;
        }
        right = (right - overflow).floor();
    }
    x_ticks.retain(|(v, l)| {
        let half = font::width(l, FONT) / 2.0;
        x.map(*v) - half >= 0.0 && x.map(*v) + half <= width
    });

    canvas::svg(width as u32, height as u32, |c| {
        if let Some(background) = colors.background {
            c.rect((0.0, 0.0), (width, height), background);
        }
        for (entry, (at, row)) in entries
            .iter()
            .zip(legend_rows.iter().skip(usize::from(title.is_some())))
        {
            let y = PAD / 2.0 + ROW * (*row as f64 + 0.5);
            swatch(c, (*at, y), entry.color, entry.dash);
            c.text(
                &entry.label,
                (at + SWATCH + 5.0, y),
                Anchor::Left,
                FONT,
                colors.text,
            );
        }
        if let Some(title) = &title {
            c.text(
                title,
                (PAD, PAD / 2.0 + ROW / 2.0),
                Anchor::Left,
                FONT,
                colors.text,
            );
        }
        for panel in &panels {
            let (low, high) = panel.y.range;
            for (v, _) in &panel.ticks {
                let y = panel.y.map(*v);
                c.line((left, y), (right, y), colors.grid, 1.0);
            }
            for (v, _) in &x_ticks {
                let at = x.map(*v);
                c.line((at, high), (at, low), colors.grid, 1.0);
            }
            c.line((left, high), (left, low), colors.axis, 1.0);
            c.line((left, low), (right, low), colors.axis, 1.0);
            for (v, label) in &panel.ticks {
                c.text(
                    label,
                    (left - TICK, panel.y.map(*v)),
                    Anchor::Right,
                    FONT,
                    colors.text,
                );
            }
            if let Some(title) = &panel.title {
                c.text(
                    title,
                    (PAD, high - TITLE + ROW / 2.0),
                    Anchor::Left,
                    FONT,
                    colors.text,
                );
            }
        }
        for line in &plan.lines {
            let Some(panel) = panel_of(line.measure).map(|p| &panels[p]) else {
                continue;
            };
            let color = color_of(line);
            let at = |p: &[f64; 2]| (x.map(p[0]), panel.y.map(p[1]));
            for segment in &line.segments {
                let mut points: Vec<(f64, f64)> = segment.iter().map(at).collect();
                if points.len() == 1 {
                    c.dot(points[0], 2.5, color);
                    continue;
                }
                if plan.steps {
                    points = step_after(&points);
                }
                match dash_of(line.measure) {
                    Some(dash) => c.dashed(&points, dash, color, LINE_WIDTH),
                    None => c.path(&points, color, LINE_WIDTH),
                }
            }
            for dot in &line.dots {
                c.dot(at(dot), 2.0, color);
            }
        }
        for (v, label) in &x_ticks {
            let at = x.map(*v);
            c.line((at, bottom), (at, bottom + 4.0), colors.axis, 1.0);
            c.text(label, (at, bottom + TICK), Anchor::Top, FONT, colors.text);
        }
        let center = ((left + right) / 2.0, bottom + TICK + ROW);
        c.text(
            &x_title(plan, x.domain),
            center,
            Anchor::Top,
            FONT,
            colors.text,
        );
        warnings.draw(c, bottom + x_axis_h, &colors);
    })
}

/// The legend's title and entries: series by color, then measures by dash
/// if they share panels; or the measures by color, with no series.
fn legend(
    plan: &LinePlan,
    series: &[&str],
    colors: &Colors,
    lines: &Lines,
    dashed: bool,
    dash_of: &dyn Fn(usize) -> Option<(f64, f64)>,
) -> (Option<String>, Vec<Entry>) {
    if plan.lines.len() < 2 {
        return (None, Vec::new());
    }
    if series.is_empty() {
        // Panels with one measure each are named by their titles.
        if plan.panels.iter().all(|p| p.len() == 1) {
            return (None, Vec::new());
        }
        let entries = plan
            .y
            .iter()
            .enumerate()
            .map(|(m, measure)| Entry {
                label: measure.column.clone(),
                color: lines.color(m),
                dash: None,
            })
            .collect();
        return (None, entries);
    }
    let mut entries: Vec<Entry> = series
        .iter()
        .enumerate()
        .map(|(i, name)| Entry {
            label: (*name).to_owned(),
            color: lines.color(i),
            dash: None,
        })
        .collect();
    if dashed {
        entries.extend(plan.y.iter().enumerate().map(|(m, measure)| Entry {
            label: measure.column.clone(),
            color: colors.text,
            dash: dash_of(m),
        }));
    }
    (Some(plan.by.join(" · ")), entries)
}

/// Where each legend item goes: its left end and its row. The title, if
/// any, comes first.
fn place_legend(title: Option<&str>, entries: &[Entry], width: f64) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    let (mut at, mut row) = (PAD, 0);
    if let Some(title) = title {
        out.push((at, row));
        at += font::width(title, FONT) + 12.0;
    }
    for entry in entries {
        let w = SWATCH + 5.0 + font::width(&entry.label, FONT);
        if at + w > width - PAD && at > PAD {
            at = PAD;
            row += 1;
        }
        out.push((at, row));
        at += w + 14.0;
    }
    out
}

fn swatch(c: &mut Canvas, (x, y): (f64, f64), color: RGBColor, dash: Option<(f64, f64)>) {
    let points = [(x, y), (x + SWATCH, y)];
    match dash {
        Some(dash) => c.dashed(&points, dash, color, 2.0),
        None => c.path(&points, color, 2.0),
    }
}

/// A panel's title, which names its y axis: the measure with its unit, or
/// the measures, which the legend names when there are no series.
fn panel_title(plan: &LinePlan, members: &[usize], no_series: bool) -> Option<String> {
    let unit = members
        .iter()
        .find_map(|&m| plan.y[m].unit)
        .map(|u| u.name());
    let names: Vec<&str> = members.iter().map(|&m| plan.y[m].column.as_str()).collect();
    let names = if names.len() > 1 && no_series {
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

fn x_title(plan: &LinePlan, (low, high): (f64, f64)) -> String {
    match &plan.x {
        X::Row => "row".to_owned(),
        X::Number { column } => column.clone(),
        X::Duration { column, unit } => format!("{column} ({})", unit.name()),
        X::Datetime { column, zone, .. } => axes::time_title(column, zone.as_ref(), low, high),
    }
}

/// The x extent of every point, widened when it's a single value.
fn x_domain(plan: &LinePlan) -> (f64, f64) {
    let (low, high) = plan
        .lines
        .iter()
        .flat_map(|l| l.segments.iter().flatten().chain(&l.dots))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[0]), hi.max(p[0]))
        });
    let pad = match plan.x {
        X::Datetime { .. } => 43_200_000.0,
        _ => 1.0,
    };
    if low > high {
        (0.0, 2.0 * pad)
    } else if low == high {
        (low - pad, high + pad)
    } else {
        (low, high)
    }
}

/// As many x ticks as fit without their labels touching.
fn fit_ticks(plan: &LinePlan, x: Linear) -> Vec<(f64, String)> {
    let (low, high) = x.domain;
    let whole = plan
        .lines
        .iter()
        .flat_map(|line| line.segments.iter().flatten().chain(&line.dots))
        .all(|p| p[0].fract() == 0.0);
    let calendar = match &plan.x {
        X::Datetime { zone, .. } => zone.clone().unwrap_or_default(),
        _ => Zone::utc(),
    };
    let make = |count: usize| -> Vec<(f64, String)> {
        match &plan.x {
            X::Datetime { format, .. } => axes::time_ticks(low, high, format, count, &calendar),
            _ => {
                let mut step = axes::nice_step(high - low, count);
                if whole {
                    step = step.max(1.0);
                }
                axes::number_ticks(low, high, step)
                    .into_iter()
                    .map(|v| (v, axes::format_number(v, step)))
                    .collect()
            }
        }
    };
    let sample = match &plan.x {
        X::Datetime { format, .. } => font::width(&calendar.label(low as i64, format), FONT),
        _ => font::width(&axes::format_number(high, 1.0), FONT),
    };
    axes::fit_ticks(&x, sample, FONT, make)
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
