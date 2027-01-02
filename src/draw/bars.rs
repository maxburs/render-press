//! Draws bars on rows against a time axis: a legend of colors on top, rows
//! in labeled groups, and the time axis at the bottom. Timelines draw their
//! lanes with it, and flame charts their spans; each bar shows its label
//! inside when the label fits.

use super::axes::{self, Scale, XAxis};
use super::layout::{Area, LABEL_SHARE, Label};
use super::legend::Legend;
use super::theme::{self, Colors};
use super::title::Title;
use super::warnings::{Placed, Warnings};
use super::{Height, Style};
use crate::kit::color::Rgb;
use crate::kit::scene::font;
use crate::kit::scene::{self as canvas, Anchor, Canvas, Scene};
use crate::plan::spans::Times;
use std::collections::HashMap;

/// Nanoseconds in a millisecond, the unit of a plan's times.
const MS: f64 = 1e6;
/// Text size in CSS pixels.
const FONT: f64 = 12.0;
/// The size of labels inside bars.
const BAR_FONT: f64 = 11.0;
const PAD: f64 = 8.0;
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
/// Bars narrower than this can end up a pixel wide, as their ends snap to
/// half pixels.
const SHORT_BAR: f64 = 1.5;
/// The opacity of the text color that shades a band of rows.
const SHADE: f64 = 0.07;

pub(crate) struct Bars<'a> {
    /// Groups of rows, top to bottom, each labeled on its first row.
    pub(crate) groups: Vec<Group>,
    /// Drawn in order, so later bars cover earlier ones, but short bars are
    /// drawn after the rest.
    pub(crate) bars: Vec<Bar<'a>>,
    /// The first and last time in milliseconds, where open bars end.
    pub(crate) domain: (f64, f64),
    pub(crate) times: &'a Times,
    /// The chart's title, at the top.
    pub(crate) title: Option<&'a str>,
    /// The axis's title, before its zone or unit, or `None` to leave it out.
    pub(crate) axis_title: Option<String>,
    pub(crate) legend_title: Option<&'a str>,
    pub(crate) legend: Vec<(String, Rgb)>,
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
    pub(crate) color: Rgb,
    pub(crate) label: Option<&'a str>,
    /// Still going at the end of the data: it fades out past it.
    pub(crate) open: bool,
}

pub(crate) fn draw(chart: &Bars, style: &Style) -> Scene {
    let layout = Layout::new(chart, style);
    layout.paint(chart, &theme::colors(style.theme))
}

/// The first and last time on the axis, with room around a lone time: an hour,
/// or for offsets, two of the axis's unit.
fn time_domain(chart: &Bars) -> (f64, f64) {
    let (low, high) = chart.domain;
    let pad = match chart.times {
        _ if high > low => 0.0,
        Times::Datetimes { .. } => 1_800_000.0,
        Times::Offsets { counting, .. } => axes::around(low, counting.unit.size() / MS),
    };
    (low - pad, high + pad)
}

/// The axis's title with its zone or unit, and for offsets, what its `ticks`
/// count from.
fn time_title(chart: &Bars, (low, high): (f64, f64), ticks: &[(f64, String)]) -> String {
    let title = chart.axis_title.as_deref();
    match chart.times {
        Times::Datetimes { calendar, .. } => {
            title.map_or_else(String::new, |title| calendar.title(title, low, high))
        }
        Times::Offsets { counting, .. } => counting.title(title, axes::step(ticks), MS),
    }
}

/// As many ticks along `x` as fit, with offsets wider than `room` in
/// scientific notation.
fn fit_times(x: &Scale, chart: &Bars, room: f64) -> Vec<(f64, String)> {
    match chart.times {
        Times::Datetimes { calendar, format } => axes::fit_times(x, format, calendar),
        Times::Offsets { counting, .. } => {
            let times = chart.bars.iter().flat_map(|bar| [bar.start, bar.end]);
            let (from, size) = (counting.from.unwrap_or(0.0), counting.unit.size() / MS);
            let mut ticks = axes::fit_numbers(x, (from, size), times, room);
            // Bars start at the image's edge, which `0.0` wouldn't fit beside.
            for (_, label) in ticks.iter_mut().filter(|(t, _)| *t == from) {
                *label = "0".to_owned();
            }
            ticks
        }
    }
}

/// Where everything goes: the image's size, the legend, the rows, the
/// groups' labels and the axis.
struct Layout {
    width: f64,
    height: f64,
    title: Title,
    legend: Legend,
    /// Where the bars go.
    plot: Area,
    /// The top of each row, counting every group's rows.
    row_top: Vec<f64>,
    bar_h: f64,
    /// Space between the top of a row and its bars.
    inset: f64,
    /// Each group's label, after a line that separates it from the group
    /// above.
    groups: Vec<(Option<f64>, Option<Label>)>,
    shades: Vec<Area>,
    /// The label of each bar it fits in, by the bar's index.
    bar_labels: Vec<(usize, Label)>,
    axis: XAxis,
    warnings: Placed,
}

impl Layout {
    fn new(chart: &Bars, style: &Style) -> Layout {
        let width = f64::from(style.width.max(240));
        let rows = chart.groups.iter().map(|g| g.rows).sum::<usize>().max(1);
        let gaps = chart.groups.len().saturating_sub(1) as f64 * GAP;

        let heading = Title::new(chart.title, width);
        let title = chart.legend_title.filter(|_| !chart.legend.is_empty());
        let names = chart.legend.iter().map(|(name, _)| name.as_str());
        let legend = Legend::new(heading.height, title, names, SWATCH, width);
        let warnings = Warnings::new(chart.warnings, width);
        let domain = time_domain(chart);
        let axis_title = |ticks: &[(f64, String)]| time_title(chart, domain, ticks);
        let axis_h = XAxis::height(&axis_title(&[]));
        let top = PAD / 2.0 + heading.height + legend.height + PAD;
        let chrome = top + gaps + axis_h;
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
        let height = (bottom + axis_h + warnings.height()).ceil();
        let mut row_top = Vec::with_capacity(rows);
        for (g, group) in chart.groups.iter().enumerate() {
            for _ in 0..group.rows {
                row_top.push(top + row_top.len() as f64 * row_h + g as f64 * GAP);
            }
        }
        let bar_h = (row_h * 0.75).round();
        let inset = ((row_h - bar_h) / 2.0).floor();

        let mut first = 0;
        let mut groups = Vec::with_capacity(chart.groups.len());
        for (g, group) in chart.groups.iter().enumerate() {
            let separator = (g > 0).then(|| row_top[first] - GAP / 2.0);
            let label = group
                .label
                .as_deref()
                .zip(row_top.get(first))
                .map(|(label, y)| {
                    let room = (width * LABEL_SHARE).floor();
                    Label::new(label, (PAD, y + row_h / 2.0), Anchor::Left, FONT, room)
                });
            groups.push((separator, label));
            first += group.rows;
        }
        let label_w = groups
            .iter()
            .filter_map(|(_, label)| label.as_ref())
            .map(|label| label.width)
            .fold(0.0, f64::max);
        let left = if label_w > 0.0 {
            (PAD + label_w + 10.0).ceil()
        } else {
            PAD
        };

        let fade = if chart.bars.iter().any(|b| b.open) {
            FADE_WIDTH
        } else {
            0.0
        };
        let axis = XAxis::new(
            (domain, false),
            (left, bottom),
            width,
            fade,
            axis_title,
            |x| fit_times(x, chart, (width * LABEL_SHARE).floor()),
        );
        let x = axis.x;

        let shades = chart
            .shades
            .iter()
            .filter_map(|shade| {
                let y0 = row_top.get(shade.row)?;
                let y1 = row_top.get(shade.row + shade.rows - 1)?;
                Some(Area {
                    left: x.map(shade.start) - 2.0,
                    top: y0 + 1.0,
                    right: x.map(shade.end) + 1.0,
                    bottom: y1 + row_h - 1.0,
                })
            })
            .collect();
        let mut layout = Layout {
            width,
            height,
            title: heading,
            legend,
            plot: Area {
                left,
                top,
                right: axis.right,
                bottom,
            },
            row_top,
            bar_h,
            inset,
            groups,
            shades,
            bar_labels: Vec::new(),
            axis,
            warnings: warnings.place(bottom + axis_h),
        };
        if bar_h >= BAR_FONT {
            let mut by_row: HashMap<usize, Vec<(usize, Label)>> = HashMap::new();
            for (i, bar) in chart.bars.iter().enumerate() {
                let ((x0, y0), (x1, y1)) = layout.place(chart, bar);
                let labels = by_row.entry(bar.row).or_default();
                // In a crowded lane, bars share rows, so one can cover an earlier
                // one's label.
                labels.retain(|(_, label)| {
                    let Area { left, right, .. } = label.bounds();
                    right <= x0 || left >= x1
                });
                let Some(text) = bar.label else { continue };
                let width = font::width(text, BAR_FONT);
                if width + 8.0 <= x1 - x0 {
                    let label = Label {
                        text: text.to_owned(),
                        at: (x0 + 4.0, (y0 + y1) / 2.0),
                        anchor: Anchor::Left,
                        size: BAR_FONT,
                        width,
                    };
                    labels.push((i, label));
                }
            }
            layout.bar_labels = by_row.into_values().flatten().collect();
            layout.bar_labels.sort_by_key(|(i, _)| *i);
        }
        layout
    }

    /// A bar's top left and bottom right corners.
    fn place(&self, chart: &Bars, bar: &Bar) -> ((f64, f64), (f64, f64)) {
        let x = &self.axis.x;
        let y = self.row_top.get(bar.row).copied().unwrap_or(self.plot.top) + self.inset;
        let x0 = x.map(bar.start);
        let mut x1 = x.map(bar.end).max(x0 + 1.0);
        if chart.separate && !bar.open && x1 - x0 >= 4.0 {
            x1 -= 1.0;
        }
        ((x0, y), (x1, y + self.bar_h))
    }

    fn paint(&self, chart: &Bars, colors: &Colors) -> Scene {
        let (width, height) = (self.width, self.height);
        let Area {
            left,
            top,
            right,
            bottom,
        } = self.plot;
        canvas::scene(width as u32, height as u32, |c| {
            if let Some(background) = colors.background {
                c.rect((0.0, 0.0), (width, height), background);
            }
            self.title.paint(c, colors.text);
            if let Some(title) = &self.legend.title {
                title.paint(c, colors.text);
            }
            for ((_, color), ((at, y), label)) in chart.legend.iter().zip(&self.legend.entries) {
                let half = SWATCH / 2.0;
                c.rect((*at, y - half), (at + SWATCH, y + half), *color);
                label.paint(c, colors.text);
            }

            for shade in &self.shades {
                let from = (shade.left, shade.top);
                c.faded_rect(from, (shade.right, shade.bottom), colors.text, SHADE);
            }
            for (_, label) in &self.axis.ticks {
                let at = label.at.0;
                c.line((at, top), (at, bottom), colors.grid, 1.0);
            }
            for (separator, label) in &self.groups {
                if let Some(y) = separator {
                    c.line((PAD, *y), (right, *y), colors.grid, 1.0);
                }
                if let Some(label) = label {
                    label.paint(c, colors.text);
                }
            }

            // A bar shorter than a pixel is widened to one, over the start of
            // the next bar, which would cover it if drawn later.
            let x = &self.axis.x;
            let short = |bar: &&Bar| !bar.open && x.map(bar.end) - x.map(bar.start) < SHORT_BAR;
            let (short, long): (Vec<_>, Vec<_>) = chart.bars.iter().partition(short);
            for bar in long.into_iter().chain(short) {
                let (from, to) = self.place(chart, bar);
                c.rect(from, to, bar.color);
                if bar.open {
                    fade_out(c, (to.0, from.1), (right, to.1), bar.color);
                }
            }
            for (i, label) in &self.bar_labels {
                label.paint(c, theme::text_on(chart.bars[*i].color));
            }

            c.line((left, bottom), (right, bottom), colors.axis, 1.0);
            self.axis.paint(c, colors);
            self.warnings.paint(c, colors);
        })
    }
}

/// Steps of fainter color from `from` to `to`, the top left and bottom
/// right corners.
fn fade_out(c: &mut Canvas, from: (f64, f64), to: (f64, f64), color: Rgb) {
    let step = (to.0 - from.0) / FADE.len() as f64;
    for (i, opacity) in FADE.iter().enumerate() {
        let x = from.0 + step * i as f64;
        c.faded_rect((x, from.1), (x + step, to.1), color, *opacity);
    }
}
