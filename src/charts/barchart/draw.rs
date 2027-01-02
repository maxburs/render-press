use super::names;
use super::plan::BarPlan;
use crate::charts::DrawWarnings;
use crate::draw::axes::{self, Scale, XAxis};
use crate::draw::layout::{Area, LABEL_SHARE, Label};
use crate::draw::legend::Legend;
use crate::draw::theme::{self, Colors};
use crate::draw::title::Title;
use crate::draw::warnings::Warnings;
use crate::draw::{Height, Style};
use crate::kit::color::Rgb;
use crate::kit::scene::{self, Anchor, Canvas, Scene, font};
use crate::plan::categories::{Category, Direction, cap_warning};
use crate::plan::spans::meaning_of;
use crate::plan::times::{Calendar, DAY_MS, DAY_US, Grid, StepUnit};
use crate::plan::types::Kind;
use crate::plan::units::Unit;
use crate::plan::xy::Measure;
use crate::plan::{Meaning, Zone};

pub(super) const PAD: f64 = 8.0;
pub(super) const TICK: f64 = 6.0;
pub(super) const FONT: f64 = 12.0;
const VALUE_FONT: f64 = 11.0;
const ROW: f64 = 20.0;
const SWATCH: f64 = 10.0;
const PANEL_GAP: f64 = 12.0;
/// The least height of a column chart's plots.
const PLOT_MIN: f64 = 52.0;
/// The seconds between times that read well on a clock.
const CLOCK_STEPS: [f64; 20] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1200.0, 1800.0, 3600.0,
    7200.0, 10_800.0, 14_400.0, 21_600.0, 28_800.0, 43_200.0,
];

pub(super) fn draw(plan: &BarPlan, warnings: &[String], style: &Style) -> (Scene, DrawWarnings) {
    let colors = theme::colors(style.theme);
    let key = Key::new(plan, style);
    let width = f64::from(style.width.max(240));
    let title = Title::new(plan.options.title(), width);
    let legend = Legend::new(
        title.height,
        key.title.as_deref(),
        key.entries.iter().map(|(name, _)| name.as_str()),
        SWATCH,
        width,
    );
    let mut notes = DrawWarnings::default();
    let top = PAD + title.height + legend.height;
    let plot = match plan.direction {
        Direction::Horizontal => horizontal(plan, width, top, style.height, warnings),
        Direction::Vertical => vertical(plan, width, top, style.height, warnings, &mut notes),
    };
    let all_notes = plan.warnings_for_draw(warnings, &notes);
    let warnings = Warnings::new(&all_notes, width);
    // Adding up fractions can end a hair past a whole number.
    let height = (plot.bottom + warnings.height() + PAD - 1e-6).ceil();
    let result = scene::scene(width as u32, height as u32, |c| {
        if let Some(bg) = colors.background {
            c.rect((0.0, 0.0), (width, height), bg);
        }
        title.paint(c, colors.text);
        if let Some(label) = &legend.title {
            label.paint(c, colors.text);
        }
        for ((_, color), ((x, y), label)) in key.entries.iter().zip(&legend.entries) {
            c.rect((*x, y - 4.0), (x + SWATCH, y + 4.0), *color);
            label.paint(c, colors.text);
        }
        plot.paint(c, plan, &key, &colors);
        warnings.place(plot.bottom).paint(c, &colors);
    });
    (result, notes)
}

/// The first of `colors` used least: one not used yet, unless the background
/// makes so many of them alike that they run out.
fn least_used_color(used: &mut Vec<Rgb>, colors: impl Iterator<Item = Rgb>) -> Rgb {
    let color = colors
        .min_by_key(|color| used.iter().filter(|u| *u == color).count())
        .expect("a palette has colors");
    used.push(color);
    color
}

/// Whether two names share a color while the palette has one to spare. Ignores
/// pairs such as "passed" and "on", whose colors are set by what they mean.
fn repeats_early(entries: &[(String, Rgb)], palette: &theme::Lines) -> bool {
    let alike = |(a, a_color): &(String, Rgb), (b, b_color): &(String, Rgb)| {
        a_color == b_color && (meaning_of(a).is_none() || meaning_of(b).is_none())
    };
    let spare = |color| entries.iter().all(|(_, used)| *used != color);
    let mut pairs =
        (entries.iter().enumerate()).flat_map(|(i, a)| entries[..i].iter().map(move |b| (a, b)));
    pairs.any(|(a, b)| alike(a, b)) && palette.iter().any(spare)
}

struct Key {
    title: Option<String>,
    entries: Vec<(String, Rgb)>,
    bars: Vec<Rgb>,
    states: Option<Vec<Rgb>>,
}

impl Key {
    fn new(plan: &BarPlan, style: &Style) -> Self {
        let count = plan.y.len() * plan.series.len();
        let mut next = 0;
        let mut meaning = |s: &str| {
            meaning_of(s).unwrap_or_else(|| {
                let i = next;
                next += 1;
                Meaning::Palette(i)
            })
        };
        let states = (count == 1 && plan.by.is_empty() && plan.x_state).then(|| {
            let meanings: Vec<_> = plan.groups.iter().map(|g| meaning(&g.label)).collect();
            let colors = theme::states(style.theme, meanings.iter().copied());
            meanings.into_iter().map(|m| colors.color(m)).collect()
        });
        let meanings: Vec<_> = plan
            .series
            .iter()
            .map(|s| s.state.as_deref().map(&mut meaning))
            .collect();
        let state_colors = theme::states(style.theme, meanings.iter().copied().flatten());
        let state_palette = theme::lines(style.theme, count);
        let mut state_series_colors: Vec<_> = meanings
            .iter()
            .map(|meaning| meaning.map(|meaning| state_colors.color(meaning)))
            .collect();
        let mut used_state_colors: Vec<_> = meanings
            .iter()
            .filter_map(|meaning| match meaning {
                Some(Meaning::Palette(_)) | None => None,
                Some(meaning) => Some(state_colors.color(*meaning)),
            })
            .collect();
        for (s, meaning) in meanings.iter().enumerate() {
            if matches!(meaning, Some(Meaning::Palette(_))) {
                let meaning = (*meaning).expect("palette series has a state meaning");
                state_series_colors[s] = Some(least_used_color(
                    &mut used_state_colors,
                    std::iter::once(state_colors.color(meaning)).chain(state_palette.iter()),
                ));
            }
        }
        let shared_measures: Vec<_> = (0..plan.y.len())
            .filter(|&m| {
                plan.panels
                    .iter()
                    .any(|panel| panel.len() > 1 && panel.contains(&m))
            })
            .collect();
        let mut shared_slot = vec![None; plan.y.len()];
        for (slot, &measure) in shared_measures.iter().enumerate() {
            shared_slot[measure] = Some(slot);
        }
        let shared_color_count = shared_measures.len() * plan.series.len();
        let has_standalone = !plan.by.is_empty() && shared_measures.len() < plan.y.len();
        let state_colors_used: Vec<_> = if has_standalone {
            state_series_colors.iter().flatten().copied().collect()
        } else {
            Vec::new()
        };
        let standalone_palette_series: Vec<_> = if has_standalone {
            meanings
                .iter()
                .enumerate()
                .filter_map(|(s, meaning)| meaning.is_none().then_some(s))
                .collect()
        } else {
            Vec::new()
        };
        let palette_slots = if plan.by.is_empty() {
            count
        } else {
            shared_color_count + standalone_palette_series.len()
        };
        let palette = theme::lines(style.theme, palette_slots + state_colors_used.len());
        let mut palette_colors = Vec::with_capacity(palette_slots);
        let mut used_palette_colors = state_colors_used;
        for _ in 0..palette_slots {
            palette_colors.push(least_used_color(&mut used_palette_colors, palette.iter()));
        }
        let mut standalone_palette_slots = vec![None; plan.series.len()];
        for (slot, &series) in standalone_palette_series.iter().enumerate() {
            standalone_palette_slots[series] = Some(shared_color_count + slot);
        }
        let mut bars = Vec::new();
        let mut entries = Vec::new();
        let visible = plan.options.legend() && (plan.series.len() > 1 || plan.y.len() > 1);
        for (s, series) in plan.series.iter().enumerate() {
            for (m, measure) in plan.y.iter().enumerate() {
                let color = match (shared_slot[m], meanings[s]) {
                    _ if plan.by.is_empty() => palette_colors[m],
                    (Some(slot), _) => palette_colors[s * shared_measures.len() + slot],
                    (None, Some(_)) => state_series_colors[s]
                        .expect("series with a state meaning has a state color"),
                    (None, None) => {
                        palette_colors[standalone_palette_slots[s]
                            .expect("standalone series has a palette color")]
                    }
                };
                bars.push(color);
                if visible {
                    let name = match (plan.by.is_empty(), shared_slot[m]) {
                        (true, _) => measure.title().to_owned(),
                        (_, Some(_)) => format!("{} · {}", series.label, measure.title()),
                        _ => series.label.clone(),
                    };
                    if !entries.contains(&(name.clone(), color)) {
                        entries.push((name, color));
                    }
                }
            }
        }
        debug_assert!(!repeats_early(&entries, &palette), "{entries:?}");
        let title = (visible && !plan.by.is_empty()).then(|| plan.by.join(" · "));
        Self {
            title,
            entries,
            bars,
            states,
        }
    }

    fn color(&self, category: usize, bar: usize) -> Rgb {
        self.states
            .as_ref()
            .map_or(self.bars[bar], |colors| colors[category])
    }
}

struct Panel {
    members: Vec<usize>,
    area: Area,
    scale: Scale,
    ticks: Vec<(f64, String)>,
    title: Option<Label>,
}

struct Slot {
    category: usize,
    center: f64,
}

struct Plot {
    direction: Direction,
    panels: Vec<Panel>,
    slots: Vec<Slot>,
    slot_size: f64,
    labels: Vec<Label>,
    x_axis: Option<XAxis>,
    bottom: f64,
}

fn title(plan: &BarPlan, members: &[usize]) -> String {
    let m = &plan.y[members[0]];
    let title = plan
        .axes
        .y_title
        .as_deref()
        .filter(|_| plan.panels.len() == 1)
        .map_or_else(
            || {
                members
                    .iter()
                    .map(|&m| plan.y[m].title())
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            str::to_owned,
        );
    with_unit(&title, m, plan.axes.y_log)
}

fn with_unit(title: &str, m: &Measure, log: bool) -> String {
    match m.unit {
        Some(unit) if (!log || unit == Unit::Percent) && !title.is_empty() => {
            format!("{title} ({})", unit.name())
        }
        _ => title.to_owned(),
    }
}

fn log_value_label(value: f64, kind: Kind) -> String {
    let unit = match kind {
        Kind::Duration => Unit::for_duration(value),
        Kind::Filesize => Unit::for_filesize(value),
        _ => unreachable!("only durations and file sizes have units"),
    };
    let value = value / unit.size();
    let step = if value.fract() == 0.0 {
        1.0
    } else {
        value.abs() * 0.001
    };
    format!("{}{}", axes::format_number(value, step), unit.name())
}

fn trim_value_label(text: &str) -> String {
    let number_end = text
        .find(|c: char| !matches!(c, '0'..='9' | '.' | ',' | '−' | '-'))
        .unwrap_or(text.len());
    let (number, suffix) = text.split_at(number_end);
    if number.contains('.') {
        format!(
            "{}{}",
            number.trim_end_matches('0').trim_end_matches('.'),
            suffix
        )
    } else {
        text.to_owned()
    }
}

/// Labels for columns less than a day apart: every column's time if they all
/// fit, and otherwise every nth one's, with the smallest n that fits and steps
/// by a time people count in, starting from the roundest one. If the columns
/// cover several days, each day's first label gives the date.
fn column_time_labels(
    scale: &Scale,
    right: f64,
    (lo, hi, step, local): (f64, f64, f64, bool),
    calendar: &Calendar,
) -> Vec<(f64, String)> {
    let zone = calendar.zone();
    let columns: Vec<_> = (0..=((hi - lo) / step).round() as usize)
        .map(|i| {
            let at = lo + i as f64 * step;
            let micros = (at * 1000.0).round() as i64;
            let micros = if local { zone.instant(micros) } else { micros };
            let (day, time) = (
                zone.wall(micros).div_euclid(DAY_US),
                zone.wall(micros).rem_euclid(DAY_US),
            );
            (at, micros, day, time)
        })
        .collect();
    let dated = calendar.has_dates() && columns[0].2 != columns[columns.len() - 1].2;
    let format = if step < 60_000.0 {
        "%H:%M:%S%.f"
    } else {
        "%H:%M"
    };
    let every = |n: usize, first: usize| {
        let (mut labels, mut today, mut end) = (Vec::new(), None, PAD);
        for &(at, micros, day, time) in columns.iter().skip(first).step_by(n) {
            let text = match dated && today != Some(day) {
                true if time == 0 => zone.label_microseconds(micros, "%b %d"),
                true => zone.label_microseconds(micros, &format!("%b %d {format}")),
                false => zone.label_microseconds(micros, format),
            };
            let (x, half) = (scale.map(at), font::width(&text, FONT) / 2.0);
            if x + half > right {
                break;
            }
            if x - half < end {
                return None;
            }
            (today, end) = (Some(day), x + half + 12.0);
            labels.push((at, text));
        }
        Some(labels)
    };
    // Of the possible starts for every nth column, the roundest one.
    let best = |n: usize, least: usize| {
        let every_us = ((n as f64 * step).min(DAY_MS) * 1000.0).round() as i64;
        (0..n)
            .filter_map(|first| Some((columns[first].3 % every_us, every(n, first)?)))
            .filter(|(_, labels)| labels.len() >= least)
            .min_by_key(|(past, _)| *past)
            .map(|(_, labels)| labels)
    };
    let reads_well = |n: &usize| {
        let ms = *n as f64 * step;
        *n == 1 || ms % DAY_MS == 0.0 || CLOCK_STEPS.contains(&(ms / 1000.0))
    };
    let all = 1..=columns.len();
    let divides_day = DAY_MS % step == 0.0;
    let clock_steps = all.clone().filter(|n| divides_day && reads_well(n));
    clock_steps
        .chain(all)
        .find_map(|n| best(n, 2))
        .or_else(|| best(columns.len(), 1))
        .unwrap_or_default()
}

fn value_axis(
    plan: &BarPlan,
    members: &[usize],
    range: (f64, f64),
    mut count: usize,
    room: f64,
    category_limit: usize,
) -> (Scale, Vec<(f64, String)>) {
    let m = &plan.y[members[0]];
    let (min, max) = plan.axes.y_range(m.kind(), m.unit);
    let log = plan.axes.y_log;
    let values = || {
        plan.groups
            .iter()
            .filter(|group| group.first < category_limit)
            .flat_map(|group| {
                group.values.iter().enumerate().filter_map(|(i, v)| {
                    members
                        .contains(&(i % plan.y.len()))
                        .then_some(*v)
                        .flatten()
                })
            })
            .filter(|&v| min.is_none_or(|lo| v >= lo) && max.is_none_or(|hi| v <= hi))
    };
    let extent = values().fold(None, |extent, v| match extent {
        None => Some((v, v)),
        Some((lo, hi)) => Some((v.min(lo), v.max(hi))),
    });
    let whole = !log && values().chain(min).chain(max).all(|v| v.fract() == 0.0);
    loop {
        let (domain, mut ticks): (_, Vec<_>) = if log {
            let (low, high) = axes::log_domain(extent, (min, max));
            let low = if min.is_none() && extent.is_some_and(|(v, _)| v == low) {
                (low / 10.0).max(f64::from_bits(1))
            } else {
                low
            };
            let ticks = axes::log_ticks(low, high, count);
            let labels = axes::log_labels(&ticks, axes::log_units(m.kind()), room, FONT);
            (
                (low, high),
                ticks.into_iter().map(|t| t.0).zip(labels).collect(),
            )
        } else {
            let (low, high, step, ticks) = axes::y_axis(extent, (min, max), count, whole);
            let labels = axes::number_labels(&ticks, step, room, FONT);
            ((low, high), ticks.into_iter().zip(labels).collect())
        };
        let mut scale = Scale { domain, range, log };
        if plan.direction == Direction::Vertical {
            return (scale, ticks);
        }

        let pane = range.1 - range.0;
        let gutter = (pane * 0.22).min(60.0);
        let zero_inset = ticks
            .iter()
            .find_map(|(tick, text)| (*tick == 0.0).then(|| font::width(text, FONT) / 2.0 + 4.0))
            .unwrap_or(0.0);
        let inset = (pane * 0.1).min(14.0).max(zero_inset);
        scale.range.0 += if !log && domain.0 < 0.0 {
            gutter
        } else {
            inset
        };
        scale.range.1 -= if log || domain.1 > 0.0 { gutter } else { inset };

        // Fit whole sets of ticks after reserving space for bar values.
        let bounds = |(tick, text): &(f64, String)| {
            let at = scale.map(*tick);
            let half = font::width(text, FONT) / 2.0;
            (at - half, at + half)
        };
        let inside = |(left, right)| left >= range.0 && right <= range.1;
        // An end tick, such as one at --y-min, can't move inward as the step
        // grows, so it's left out when its label overflows the pane.
        while ticks.len() > 1 && !inside(bounds(&ticks[0])) {
            ticks.remove(0);
        }
        while ticks.len() > 1 && !inside(bounds(&ticks[ticks.len() - 1])) {
            ticks.pop();
        }
        let mut last = range.0 - 4.0;
        if ticks.iter().all(|tick| {
            let (left, right) = bounds(tick);
            let fits = inside((left, right)) && left >= last + 4.0;
            last = right;
            fits
        }) {
            return (scale, ticks);
        }
        if count <= 1 {
            let single = ticks.drain(..).find(|tick| inside(bounds(tick)));
            return (scale, single.into_iter().collect());
        }
        count -= 1;
    }
}

/// The categories' title, with the zone or offset that times are in.
fn category_title(plan: &BarPlan, first: Option<&Category>, last: Option<&Category>) -> String {
    let title = plan.options.x_title.as_deref().unwrap_or(&plan.x);
    let time = |category: Option<&Category>| category?.position;
    match time(first).zip(time(last)) {
        Some((low, high)) if plan.dates() && !title.is_empty() => {
            plan.calendar.title(title, low, high)
        }
        _ => title.to_owned(),
    }
}

fn horizontal(
    plan: &BarPlan,
    width: f64,
    mut top: f64,
    height: Height,
    warnings: &[String],
) -> Plot {
    let cat_title = category_title(plan, plan.groups.first(), plan.groups.last());
    let count = plan.groups.len() as f64;
    let bars = plan.panels.iter().map(|p| p.len()).max().unwrap_or(1) * plan.series.len();
    let title_height = if cat_title.is_empty() { 0.0 } else { ROW + 2.0 };
    let warning_height = Warnings::new(
        &plan.warnings_for_draw(warnings, &DrawWarnings::default()),
        width,
    )
    .height();
    let chrome = top + title_height + TICK + 2.0 * ROW + PAD;
    let natural =
        (width * 0.4).max((chrome + count * 16.0 * bars as f64 + warning_height).min(width * 0.65));
    let height_wanted = match height {
        Height::Auto => natural,
        Height::Fill(h) => f64::from(h),
        Height::AtMost(h) => f64::from(h).min(natural),
    };
    let minimum = (6.0 * bars as f64 + 4.0).max(16.0);
    let maximum = if bars == 1 { 28.0 } else { 16.0 * bars as f64 };
    let slot_size = ((height_wanted - chrome - warning_height) / count).clamp(minimum, maximum);
    let label_room = (width * LABEL_SHARE).floor();
    let label_top = top;
    if !cat_title.is_empty() {
        top += ROW + 2.0;
    }
    let slots: Vec<_> = (0..plan.groups.len())
        .map(|i| Slot {
            category: i,
            center: top + (i as f64 + 0.5) * slot_size,
        })
        .collect();
    let mut labels: Vec<_> = slots
        .iter()
        .map(|slot| {
            Label::new(
                &plan.groups[slot.category].label,
                (PAD, slot.center),
                Anchor::Left,
                FONT,
                label_room,
            )
        })
        .collect();
    if !cat_title.is_empty() {
        labels.push(Label::new(
            &cat_title,
            (PAD, label_top + FONT / 2.0),
            Anchor::Left,
            FONT,
            label_room,
        ));
    }
    let left = PAD + TICK + labels.iter().map(|l| l.width).fold(0.0, f64::max);
    let bottom = top + slot_size * count;
    let n = plan.panels.len() as f64;
    let pane = (width - left - PAD - PANEL_GAP * (n - 1.0)) / n;
    let panels = plan
        .panels
        .iter()
        .enumerate()
        .map(|(p, members)| {
            let l = left + p as f64 * (pane + PANEL_GAP);
            let r = l + pane;
            let room = (pane * 0.45).max(0.0);
            let (scale, ticks) = value_axis(
                plan,
                members,
                (l, r),
                (pane / 68.0) as usize + 2,
                room,
                plan.groups.len(),
            );
            let name = title(plan, members);
            let title = fit(
                &name,
                ((l + r) / 2.0, bottom + TICK + ROW),
                Anchor::Top,
                FONT,
                pane,
            );
            Panel {
                members: members.clone(),
                area: Area {
                    left: l,
                    right: r,
                    top,
                    bottom,
                },
                scale,
                ticks,
                title,
            }
        })
        .collect();
    Plot {
        direction: plan.direction,
        panels,
        slots,
        slot_size,
        labels,
        x_axis: None,
        bottom: bottom + TICK + 2.0 * ROW,
    }
}

fn vertical(
    plan: &BarPlan,
    width: f64,
    top: f64,
    height: Height,
    warnings: &[String],
    notes: &mut DrawWarnings,
) -> Plot {
    // The heights of the names, past a level line, and of the warnings come
    // from the layout, and the plots get what they leave of a set height.
    // Shorter plots have fewer ticks, so this settles in a few passes.
    let mut lay_out = |taken, spare| {
        *notes = DrawWarnings::default();
        let (plot, names) = columns(plan, width, top, height, taken, spare, notes);
        let all = plan.warnings_for_draw(warnings, notes);
        (plot, (names, Warnings::new(&all, width).height()))
    };
    let mut taken: (f64, f64) = (0.0, 0.0);
    loop {
        let (plot, needed) = lay_out(taken, 0.0);
        if needed.0 > taken.0 || needed.1 > taken.1 {
            taken = (needed.0.max(taken.0), needed.1.max(taken.1));
            continue;
        }
        // They can end up needing less than an earlier pass took. The plots
        // get the rest, but keep their ticks, so that nothing else changes.
        let spare = taken.0 - needed.0 + taken.1 - needed.1;
        return if spare > 0.0 {
            lay_out(taken, spare).0
        } else {
            plot
        };
    }
}

/// Lays out a column chart, with the heights that its names, past a level
/// line, and its warnings have `taken` from its plots, and what's `spare` of
/// those. Also returns the height the names need.
fn columns(
    plan: &BarPlan,
    width: f64,
    mut top: f64,
    height: Height,
    taken: (f64, f64),
    spare: f64,
    notes: &mut DrawWarnings,
) -> (Plot, f64) {
    let cat_title = plan.options.x_title.as_deref().unwrap_or(&plan.x);
    let axis_h = XAxis::height(cat_title);
    let label_room = (width * LABEL_SHARE).floor();
    let n = plan.panels.len() as f64;
    let chrome = top + axis_h + n * ROW + (n - 1.0) * PANEL_GAP + PAD;
    let natural = (width * 0.38).max(90.0) * (1.0 + 0.45 * (n - 1.0));
    // The height for the plots and the names.
    let room = match height {
        Height::Auto => f64::INFINITY,
        Height::Fill(h) | Height::AtMost(h) => f64::from(h) - chrome - taken.1,
    };
    let plot_h = |spare: f64| {
        let h = match height {
            Height::Fill(_) => room - taken.0 + spare,
            Height::Auto | Height::AtMost(_) => natural.min(room - taken.0 + spare),
        };
        (h / n).max(PLOT_MIN)
    };
    let tick_count = (plot_h(0.0) / 32.0) as usize + 1;
    let plot_h = plot_h(spare);
    let mut panels: Vec<_> = plan
        .panels
        .iter()
        .map(|members| {
            let name = title(plan, members);
            let title = fit(
                &name,
                (PAD, top + FONT / 2.0),
                Anchor::Left,
                FONT,
                width - 2.0 * PAD,
            );
            top += ROW;
            let bottom = top + plot_h;
            let (scale, ticks) = value_axis(
                plan,
                members,
                (bottom, top),
                tick_count,
                label_room,
                plan.groups.len(),
            );
            let area = Area {
                left: 0.0,
                right: 0.0,
                top,
                bottom,
            };
            top = bottom + PANEL_GAP;
            Panel {
                members: members.clone(),
                area,
                scale,
                ticks,
                title,
            }
        })
        .collect();
    let bottom = panels.last().expect("at least one panel").area.bottom;
    let max_label = panels
        .iter()
        .flat_map(|p| &p.ticks)
        .map(|(_, text)| font::width(text, FONT))
        .filter(|&w| w <= label_room)
        .fold(0.0, f64::max);
    let mut left = (PAD + max_label + TICK).ceil();
    let right = width - PAD;
    let max_bars = (plan.panels.iter().map(Vec::len).max().unwrap_or(1) * plan.series.len()) as f64;
    let capacity = ((right - left) / (2.0 * max_bars)).floor().max(1.0) as usize;
    let mut categories: Vec<_> = plan
        .groups
        .iter()
        .enumerate()
        .filter(|(_, c)| c.first < capacity)
        .collect();
    if categories.len() < plan.groups.len() {
        let count = plan.groups.len() - categories.len();
        notes.categories_left_out = count;
        notes.push(cap_warning(count, plan.dates()));
        for panel in &mut panels {
            (panel.scale, panel.ticks) = value_axis(
                plan,
                &panel.members,
                panel.scale.range,
                tick_count,
                max_label,
                capacity,
            );
        }
    }
    let zone = plan.calendar.zone();
    let time_grid = plan
        .dates()
        .then(|| ColumnGrid::new(&categories, zone, capacity))
        .flatten();
    let (domain, grid_step) = match &time_grid {
        Some(g) => ((g.low - g.step / 2.0, g.high + g.step / 2.0), g.step),
        None => ((0.0, categories.len() as f64), 1.0),
    };
    let position = |i: usize, c: &Category| match &time_grid {
        Some(grid) => grid.position(c.position.unwrap()),
        None => i as f64 + 0.5,
    };
    let dates = plan.dates();
    let text_categories = !dates && categories[0].1.position.is_none();
    let title = category_title(
        plan,
        categories.first().map(|c| c.1),
        categories.last().map(|c| c.1),
    );
    let names = text_categories.then(|| {
        let names: Vec<_> = categories.iter().map(|(_, c)| c.label.as_str()).collect();
        let depth = (room / 2.0).min(room - n * PLOT_MIN);
        names::place(&names, (left, bottom), width, 2.0 * max_bars, depth)
    });
    if let Some(names) = &names {
        left = names.left;
    }
    let mut axis = XAxis::new(
        (domain, false),
        (left, bottom),
        width,
        0.0,
        |_| title.clone(),
        |scale| {
            let clock_grid = (time_grid.as_ref()).filter(|g| g.grid.unit != StepUnit::Months);
            if let Some(g) = clock_grid.filter(|g| g.step < DAY_MS) {
                let grid = (g.low, g.high, g.step, g.grid.local.is_some());
                column_time_labels(scale, width - PAD, grid, &plan.calendar)
            } else if let Some(g) = clock_grid {
                let format = (plan.calendar).format(domain.1 - domain.0, plan.dates_only);
                let actual_domain = if g.grid.local.is_some() {
                    let instant = |ms: f64| zone.instant((ms * 1000.0) as i64) as f64 / 1000.0;
                    (instant(domain.0), instant(domain.1))
                } else {
                    domain
                };
                let clock = Scale {
                    domain: actual_domain,
                    ..*scale
                };
                axes::fit_times(&clock, format, &plan.calendar)
                    .into_iter()
                    .filter_map(|(t, label)| {
                        let t = g.position(t);
                        let at = scale.map(t);
                        (at >= left && at <= right).then(|| {
                            let label = if at + font::width(&label, FONT) / 2.0 > width - PAD {
                                String::new()
                            } else {
                                label
                            };
                            (t, label)
                        })
                    })
                    .collect()
            } else if text_categories {
                Vec::new()
            } else {
                spaced_labels(&categories, scale, width, position)
            }
        },
    );
    let slot_size = (axis.x.range.1 - axis.x.range.0) * grid_step / (domain.1 - domain.0);
    let mut extra = 0.0;
    if let Some(names) = names {
        let tick = |(i, label)| (i as f64 + 0.5, label);
        axis.ticks = names.labels.into_iter().map(tick).collect();
        notes.extend(names.warning.map(str::to_owned));
        extra = names.extra;
        if let Some(title) = &mut axis.title {
            title.at.1 += extra;
        }
    }
    let slots = categories
        .drain(..)
        .enumerate()
        .map(|(i, (category, c))| Slot {
            category,
            center: axis.x.map(position(i, c)),
        })
        .collect();
    for panel in &mut panels {
        panel.area.left = left;
        panel.area.right = axis.right;
    }
    let plot = Plot {
        direction: plan.direction,
        panels,
        slots,
        slot_size,
        labels: Vec::new(),
        x_axis: Some(axis),
        bottom: bottom + axis_h + extra,
    };
    (plot, extra)
}

/// The regular grid that columns' times lie on, in months if it's one of
/// months, and otherwise in milliseconds.
struct ColumnGrid<'a> {
    grid: Grid<'a>,
    low: f64,
    high: f64,
    step: f64,
}

impl<'a> ColumnGrid<'a> {
    fn new(
        categories: &[(usize, &Category)],
        zone: &'a Zone,
        capacity: usize,
    ) -> Option<ColumnGrid<'a>> {
        let times: Vec<i64> = categories
            .iter()
            .map(|(_, c)| micros(c.position.unwrap()))
            .collect();
        let grid = Grid::of(&times, zone)?;
        let places: Vec<i64> = times.iter().map(|&t| grid.place(t)).collect();
        let (&low, &high) = places.first().zip(places.last())?;
        // Local times repeat when clocks go back.
        let distinct = places.windows(2).all(|w| w[0] < w[1]);
        (distinct && (high - low) / grid.step < capacity as i64).then(|| ColumnGrid {
            low: in_axis_units(low, grid.unit),
            high: in_axis_units(high, grid.unit),
            step: in_axis_units(grid.step, grid.unit),
            grid,
        })
    }

    /// Where a time in milliseconds is on the axis.
    fn position(&self, ms: f64) -> f64 {
        in_axis_units(self.grid.place(micros(ms)), self.grid.unit)
    }
}

fn micros(ms: f64) -> i64 {
    (ms * 1000.0).round() as i64
}

fn in_axis_units(place: i64, unit: StepUnit) -> f64 {
    match unit {
        StepUnit::Microseconds => place as f64 / 1000.0,
        StepUnit::Months => place as f64,
    }
}

fn spaced_labels(
    categories: &[(usize, &Category)],
    scale: &Scale,
    width: f64,
    position: impl Fn(usize, &Category) -> f64,
) -> Vec<(f64, String)> {
    let mut last = 0.0;
    categories
        .iter()
        .enumerate()
        .filter_map(|(i, (_, c))| {
            let v = position(i, c);
            let at = scale.map(v);
            let label = Label::new(&c.label, (at, 0.0), Anchor::Top, FONT, width * LABEL_SHARE);
            let b = label.bounds();
            (b.left >= last + 4.0 && b.right <= width - PAD).then(|| {
                last = b.right;
                (v, label.text)
            })
        })
        .collect()
}

fn fit(text: &str, at: (f64, f64), anchor: Anchor, size: f64, room: f64) -> Option<Label> {
    if text.is_empty() {
        return None;
    }
    let label = Label::new(text, at, anchor, size, room);
    (label.width <= room).then_some(label)
}

impl Plot {
    fn paint(&self, c: &mut Canvas, plan: &BarPlan, key: &Key, colors: &Colors) {
        let horizontal = self.direction == Direction::Horizontal;
        for label in &self.labels {
            label.paint(c, colors.text);
        }
        for panel in &self.panels {
            let area = panel.area;
            let baseline = if panel.scale.log {
                panel.scale.domain.0
            } else {
                0.0_f64.clamp(panel.scale.domain.0, panel.scale.domain.1)
            };
            let baseline = panel.scale.map(baseline);
            let mut last_y = area.bottom + ROW;
            for (tick, text) in &panel.ticks {
                let at = panel.scale.map(*tick);
                if horizontal {
                    c.line((at, area.top), (at, area.bottom), colors.grid, 1.0);
                    Label::new(
                        text,
                        (at, area.bottom + TICK),
                        Anchor::Top,
                        FONT,
                        f64::INFINITY,
                    )
                    .paint(c, colors.text);
                } else {
                    c.line((area.left, at), (area.right, at), colors.grid, 1.0);
                    let label = Label::new(
                        text,
                        (area.left - TICK, at),
                        Anchor::Right,
                        FONT,
                        f64::INFINITY,
                    );
                    if last_y - at >= FONT + 2.0 && label.bounds().left >= PAD {
                        last_y = at;
                        label.paint(c, colors.text);
                    }
                }
            }
            if horizontal {
                c.line(
                    (area.left, area.bottom),
                    (area.right, area.bottom),
                    colors.axis,
                    1.0,
                );
                c.line(
                    (baseline, area.top),
                    (baseline, area.bottom),
                    colors.axis,
                    1.0,
                );
            } else {
                c.line(
                    (area.left, area.top),
                    (area.left, area.bottom),
                    colors.axis,
                    1.0,
                );
                c.line(
                    (area.left, baseline),
                    (area.right, baseline),
                    colors.axis,
                    1.0,
                );
            }
            if let Some(title) = &panel.title {
                title.paint(c, colors.text);
            }
            let bars = panel.members.len() * plan.series.len();
            let thickness = if horizontal { 6.0 } else { 2.0 };
            let occupied = (self.slot_size * 0.8)
                .max(thickness * bars as f64)
                .min(self.slot_size);
            let pitch = occupied / bars as f64;
            let thickness = (pitch - if horizontal { 2.0 } else { 1.0 })
                .max(thickness)
                .min(pitch);
            for slot in &self.slots {
                for (i, (s, m)) in (0..plan.series.len())
                    .flat_map(|s| panel.members.iter().map(move |&m| (s, m)))
                    .enumerate()
                {
                    let bar = s * plan.y.len() + m;
                    if let Some(v) = plan.groups[slot.category].values[bar] {
                        let end = panel
                            .scale
                            .map(v.clamp(panel.scale.domain.0, panel.scale.domain.1));
                        let center = slot.center - occupied / 2.0 + (i as f64 + 0.5) * pitch;
                        let (a, b) = (end.min(baseline), end.max(baseline));
                        let (lo, hi) = (center - thickness / 2.0, center + thickness / 2.0);
                        let color = key.color(slot.category, bar);
                        if b > a {
                            if horizontal {
                                c.rect((a, lo), (b, hi), color);
                            } else {
                                c.rect((lo, a), (hi, b), color);
                            }
                        }
                        if horizontal
                            && pitch >= VALUE_FONT + 1.0
                            && (panel.scale.domain.0..=panel.scale.domain.1).contains(&v)
                        {
                            let step = if v.fract() == 0.0 {
                                1.0
                            } else {
                                v.abs() * 0.001
                            };
                            let text = if panel.scale.log {
                                match plan.y[m].kind {
                                    Kind::Duration | Kind::Filesize => {
                                        log_value_label(v, plan.y[m].kind)
                                    }
                                    _ => {
                                        axes::number_labels(&[v], step, 60.0, VALUE_FONT).remove(0)
                                    }
                                }
                            } else {
                                axes::number_labels(&[v], step, 60.0, VALUE_FONT).remove(0)
                            };
                            let text = trim_value_label(&text);
                            let right = end >= baseline;
                            let at = if right { end + 4.0 } else { end - 4.0 };
                            let room = if right {
                                area.right - at
                            } else {
                                at - area.left
                            };
                            if font::width(&text, VALUE_FONT) <= room {
                                Label::new(
                                    &text,
                                    (at, center),
                                    if right { Anchor::Left } else { Anchor::Right },
                                    VALUE_FONT,
                                    room,
                                )
                                .paint(c, colors.text);
                            }
                        }
                    }
                }
            }
        }
        if let Some(axis) = &self.x_axis {
            axis.paint(c, colors);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_labels_sit_on_columns_at_even_steps_without_overlapping() {
        let minutes = [
            5, 10, 15, 20, 40, 45, 60, 90, 120, 180, 240, 300, 360, 480, 720,
        ];
        // The clocks go forward in Los Angeles on March 8.
        for start in ["2026-03-07T08:00:00Z", "2026-03-07T17:05:00Z"] {
            let start: jiff::Timestamp = start.parse().unwrap();
            for zone in ["UTC", "America/Los_Angeles", "Asia/Kolkata"] {
                let calendar = Calendar::Zone(Zone::named(zone).unwrap());
                let zone = calendar.zone();
                for (step, local, count) in minutes
                    .iter()
                    .flat_map(|m| [5, 12, 48].map(|count| (m, count)))
                    .flat_map(|(m, count)| [(m, false, count), (m, true, count)])
                {
                    let step = f64::from(*step) * 60_000.0;
                    let lo = match local {
                        true => zone.wall(start.as_microsecond()) as f64 / 1000.0,
                        false => start.as_millisecond() as f64,
                    };
                    let hi = lo + f64::from(count - 1) * step;
                    let scale = Scale {
                        domain: (lo - step / 2.0, hi + step / 2.0),
                        range: (50.0, 790.0),
                        log: false,
                    };
                    let labels =
                        column_time_labels(&scale, 792.0, (lo, hi, step, local), &calendar);
                    let context =
                        format!("{step} ms, {count}, {local}, {}: {labels:?}", zone.name());

                    assert!(labels.len() >= 2, "{context}");
                    let gap = labels[1].0 - labels[0].0;
                    if count == 5 {
                        assert_eq!(labels.len(), 5, "{context}");
                    }
                    let mut end = 0.0;
                    for (i, (at, text)) in labels.iter().enumerate() {
                        assert_eq!((at - lo) % step, 0.0, "{context}");
                        assert_eq!(*at, labels[0].0 + i as f64 * gap, "{context}");
                        let half = font::width(text, FONT) / 2.0;
                        assert!(scale.map(*at) - half > end, "{context}");
                        end = scale.map(*at) + half;
                        let micros = (at * 1000.0) as i64;
                        let micros = if local { zone.instant(micros) } else { micros };
                        assert!(
                            ["%H:%M", "%b %d %H:%M", "%b %d"]
                                .iter()
                                .any(|format| zone.label_microseconds(micros, format) == *text),
                            "{context}"
                        );
                    }
                    assert!(end <= 792.0, "{context}");
                }
            }
        }
    }
}
