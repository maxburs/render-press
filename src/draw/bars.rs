//! Draws bars on rows against a time axis: a legend of colors on top, rows
//! in labeled groups, and the time axis at the bottom. Timelines draw their
//! lanes with it, and flame charts their spans; each bar shows its label
//! inside when the label fits.

use plotters::style::RGBColor;

use super::axes::{self, Linear};
use super::theme;
use super::warnings::Warnings;
use super::{Height, Style};
use crate::kit::svg::font;
use crate::kit::svg::{self as canvas, Anchor, Canvas};
use crate::plan::Zone;

/// Text size in CSS pixels.
const FONT: f64 = 12.0;
/// The size of labels inside bars.
const BAR_FONT: f64 = 11.0;
/// The height of a line of text.
const ROW: f64 = 18.0;
const PAD: f64 = 8.0;
/// Space between tick labels and the plot.
const TICK: f64 = 5.0;
const SWATCH: f64 = 10.0;
/// Space between groups of rows, where a line separates them.
const GAP: f64 = 4.0;
/// Rows are this tall if there's room, and never shorter than the least.
/// Rows with lane labels need room for them; bars alone, as in a deep
/// flame chart, can be thinner, so the whole chart fits the terminal.
const ROOMY_ROW: f64 = 16.0;
const MAX_ROW: f64 = 28.0;
const MIN_ROW: f64 = 8.0;
const MIN_BARE_ROW: f64 = 5.0;
/// How far an open bar fades out past the end of the data, and the opacity
/// of each step of the fade.
const FADE_WIDTH: f64 = 24.0;
const FADE: [f64; 6] = [0.7, 0.55, 0.4, 0.28, 0.17, 0.08];
/// The widest a group's label may be, as a share of the width.
const LABEL_SHARE: f64 = 0.3;
/// The opacity of the text color that shades a band of rows.
const SHADE: f64 = 0.07;

pub(crate) struct Bars<'a> {
    /// Groups of rows, top to bottom, each labeled on its first row.
    pub(crate) groups: Vec<Group>,
    /// Drawn in order, so later bars cover earlier ones.
    pub(crate) bars: Vec<Bar<'a>>,
    /// The first and last time in milliseconds, where open bars end.
    pub(crate) domain: (f64, f64),
    /// The strftime format of the tick labels.
    pub(crate) format: &'a str,
    /// The zone times are shown in, or `None` to show them as written.
    pub(crate) zone: Option<&'a Zone>,
    pub(crate) axis_title: String,
    pub(crate) legend_title: Option<&'a str>,
    pub(crate) legend: Vec<(String, RGBColor)>,
    /// Leave a pixel between bars that touch, so back-to-back runs read as
    /// separate runs. States that follow each other don't need it.
    pub(crate) separate: bool,
    /// Shaded behind the bars, to show which rows go together.
    pub(crate) shades: Vec<Shade>,
    /// Drawn under the axis title.
    pub(crate) warnings: &'a [String],
}

/// A shaded box behind `rows` rows from `row`, from `start` to `end`.
pub(crate) struct Shade {
    pub(crate) row: usize,
    pub(crate) rows: usize,
    pub(crate) start: f64,
    pub(crate) end: f64,
}

pub(crate) struct Group {
    pub(crate) label: Option<String>,
    pub(crate) rows: usize,
}

pub(crate) struct Bar<'a> {
    /// Counting every group's rows from the top.
    pub(crate) row: usize,
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) color: RGBColor,
    pub(crate) label: Option<&'a str>,
    /// Still going at the end of the data: it fades out past it.
    pub(crate) open: bool,
}

pub(crate) fn draw(chart: &Bars, style: &Style) -> String {
    let colors = theme::colors(style.theme);
    let width = f64::from(style.width.max(240));
    let rows = chart.groups.iter().map(|g| g.rows).sum::<usize>().max(1);
    let gaps = chart.groups.len().saturating_sub(1) as f64 * GAP;

    let title = chart.legend_title.filter(|_| !chart.legend.is_empty());
    let legend = place_legend(title, &chart.legend, width);
    let legend_rows = legend.iter().map(|(_, row)| row + 1).max().unwrap_or(0);
    let legend_h = if legend_rows > 0 {
        legend_rows as f64 * ROW + 4.0
    } else {
        0.0
    };
    let x_axis_h = TICK + 2.0 * ROW + 2.0;
    let warnings = Warnings::new(chart.warnings, width);
    let top = PAD / 2.0 + legend_h + PAD;
    let chrome = top + gaps + x_axis_h;
    let natural = ((width * 0.4 - chrome) / rows as f64).clamp(ROOMY_ROW, MAX_ROW);
    let room = |h: u32| (f64::from(h) - chrome - warnings.height()) / rows as f64;
    let row_h = match style.height {
        Height::Auto => natural,
        Height::AtMost(max) => natural.min(room(max)),
        Height::Fill(h) => room(h).min(MAX_ROW),
    };
    let min_row = if chart.groups.iter().any(|g| g.label.is_some()) {
        MIN_ROW
    } else {
        MIN_BARE_ROW
    };
    let row_h = row_h.max(min_row).floor();
    let bottom = top + gaps + row_h * rows as f64;
    let height = (bottom + x_axis_h + warnings.height()).ceil();
    let mut row_top = Vec::with_capacity(rows);
    for (g, group) in chart.groups.iter().enumerate() {
        for _ in 0..group.rows {
            row_top.push(top + row_top.len() as f64 * row_h + g as f64 * GAP);
        }
    }
    let bar_h = (row_h * 0.75).round();
    let inset = ((row_h - bar_h) / 2.0).floor();

    let labels: Vec<Option<String>> = chart
        .groups
        .iter()
        .map(|g| {
            let room = (width * LABEL_SHARE).floor();
            g.label.as_deref().map(|l| shorten(l, room, FONT))
        })
        .collect();
    let label_w = labels
        .iter()
        .flatten()
        .map(|l| font::width(l, FONT))
        .fold(0.0, f64::max);
    let left = if label_w > 0.0 {
        (PAD + label_w + 10.0).ceil()
    } else {
        PAD
    };

    let (low, mut high) = chart.domain;
    let low = if high > low {
        low
    } else {
        high += 1_800_000.0;
        low - 1_800_000.0
    };
    let fade = if chart.bars.iter().any(|b| b.open) {
        FADE_WIDTH
    } else {
        0.0
    };
    let calendar = chart.zone.cloned().unwrap_or_default();
    let sample = font::width(&calendar.label(low as i64, chart.format), FONT);
    let mut right = width - PAD;
    let mut x = Linear {
        domain: (low, high),
        range: (left, right - fade),
    };
    let mut ticks = Vec::new();
    // Leave room for the last tick label, which is centered on its tick.
    for _ in 0..2 {
        x.range = (left, right - fade);
        ticks = axes::fit_ticks(&x, sample, FONT, |count| {
            axes::time_ticks(low, high, chart.format, count, &calendar)
        });
        let overflow = ticks.last().map_or(0.0, |(v, l)| {
            x.map(*v) + font::width(l, FONT) / 2.0 - (width - 2.0)
        });
        if overflow <= 0.0 {
            break;
        }
        right = (right - overflow).floor();
    }
    ticks.retain(|(v, l)| {
        let half = font::width(l, FONT) / 2.0;
        x.map(*v) - half >= 0.0 && x.map(*v) + half <= width
    });

    canvas::svg(width as u32, height as u32, |c| {
        if let Some(background) = colors.background {
            c.rect((0.0, 0.0), (width, height), background);
        }
        let mut items = legend.iter();
        if let Some(title) = title {
            let (at, row) = items.next().expect("the title has a place");
            let y = PAD / 2.0 + ROW * (*row as f64 + 0.5);
            c.text(title, (*at, y), Anchor::Left, FONT, colors.text);
        }
        for ((label, color), (at, row)) in chart.legend.iter().zip(items) {
            let y = PAD / 2.0 + ROW * (*row as f64 + 0.5);
            let half = SWATCH / 2.0;
            c.rect((*at, y - half), (at + SWATCH, y + half), *color);
            c.text(
                label,
                (at + SWATCH + 5.0, y),
                Anchor::Left,
                FONT,
                colors.text,
            );
        }

        for shade in &chart.shades {
            let (Some(y0), Some(y1)) = (
                row_top.get(shade.row),
                row_top.get(shade.row + shade.rows - 1),
            ) else {
                continue;
            };
            let (x0, x1) = (x.map(shade.start), x.map(shade.end));
            let from = (x0 - 2.0, y0 + 1.0);
            let to = (x1 + 1.0, y1 + row_h - 1.0);
            c.faded_rect(from, to, colors.text, SHADE);
        }
        for (v, _) in &ticks {
            let at = x.map(*v);
            c.line((at, top), (at, bottom), colors.grid, 1.0);
        }
        let mut first = 0;
        for (g, (group, label)) in chart.groups.iter().zip(&labels).enumerate() {
            if g > 0 {
                let y = row_top[first] - GAP / 2.0;
                c.line((PAD, y), (right, y), colors.grid, 1.0);
            }
            if let (Some(label), Some(y)) = (label, row_top.get(first)) {
                c.text(
                    label,
                    (PAD, y + row_h / 2.0),
                    Anchor::Left,
                    FONT,
                    colors.text,
                );
            }
            first += group.rows;
        }

        let place = |bar: &Bar| {
            let y = row_top.get(bar.row).copied().unwrap_or(top) + inset;
            let x0 = x.map(bar.start);
            let mut x1 = x.map(bar.end).max(x0 + 1.0);
            if chart.separate && !bar.open && x1 - x0 >= 4.0 {
                x1 -= 1.0;
            }
            ((x0, y), (x1, y + bar_h))
        };
        for bar in &chart.bars {
            let (from, to) = place(bar);
            c.rect(from, to, bar.color);
            if bar.open {
                fade_out(c, (to.0, from.1), (right, to.1), bar.color);
            }
        }
        for bar in &chart.bars {
            let Some(label) = bar.label else { continue };
            let ((x0, y0), (x1, y1)) = place(bar);
            if bar_h >= BAR_FONT && font::width(label, BAR_FONT) + 8.0 <= x1 - x0 {
                let at = (x0 + 4.0, (y0 + y1) / 2.0);
                c.text(label, at, Anchor::Left, BAR_FONT, theme::text_on(bar.color));
            }
        }

        c.line((left, bottom), (right, bottom), colors.axis, 1.0);
        for (v, label) in &ticks {
            let at = x.map(*v);
            c.line((at, bottom), (at, bottom + 4.0), colors.axis, 1.0);
            c.text(label, (at, bottom + TICK), Anchor::Top, FONT, colors.text);
        }
        let center = ((left + right) / 2.0, bottom + TICK + ROW);
        let title = axes::time_title(&chart.axis_title, chart.zone, x.domain.0, x.domain.1);
        c.text(&title, center, Anchor::Top, FONT, colors.text);
        warnings.draw(c, bottom + x_axis_h, &colors);
    })
}

/// Steps of fainter color from `from` to `to`, the top left and bottom
/// right corners.
fn fade_out(c: &mut Canvas, from: (f64, f64), to: (f64, f64), color: RGBColor) {
    let step = (to.0 - from.0) / FADE.len() as f64;
    for (i, opacity) in FADE.iter().enumerate() {
        let x = from.0 + step * i as f64;
        c.faded_rect((x, from.1), (x + step, to.1), color, *opacity);
    }
}

/// `text`, with its middle left out for `…` if it's wider than `room`, so
/// both ends of names like `binary_sensor.problem_1` stay.
fn shorten(text: &str, room: f64, size: f64) -> String {
    if font::width(text, size) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    for keep in (1..chars.len()).rev() {
        let tail = keep / 2;
        let head = keep - tail;
        let short: String = chars[..head]
            .iter()
            .chain(&['…'])
            .chain(&chars[chars.len() - tail..])
            .collect();
        if font::width(&short, size) <= room {
            return short;
        }
    }
    "…".to_owned()
}

/// Where each legend item goes: its left end and its row. The title, if
/// any, comes first.
fn place_legend(
    title: Option<&str>,
    entries: &[(String, RGBColor)],
    width: f64,
) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    let (mut at, mut row) = (PAD, 0);
    if let Some(title) = title {
        out.push((at, row));
        at += font::width(title, FONT) + 12.0;
    }
    for (label, _) in entries {
        let w = SWATCH + 5.0 + font::width(label, FONT);
        if at + w > width - PAD && at > PAD {
            at = PAD;
            row += 1;
        }
        out.push((at, row));
        at += w + 14.0;
    }
    out
}
