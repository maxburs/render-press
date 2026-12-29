use std::collections::HashMap;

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
use crate::plan::times::{DAY_MS, grid_step, time_format};
use crate::plan::types::Kind;
use crate::plan::units::Unit;
use crate::plan::xy::Measure;
use crate::plan::{Meaning, Zone};

const PAD: f64 = 8.0;
const TICK: f64 = 6.0;
const FONT: f64 = 12.0;
const VALUE_FONT: f64 = 11.0;
const ROW: f64 = 20.0;
const SWATCH: f64 = 10.0;
const PANEL_GAP: f64 = 12.0;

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
    let height = (plot.bottom + warnings.height() + PAD).ceil();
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

fn next_unused_color(used: &mut Vec<Rgb>, colors: impl IntoIterator<Item = Rgb>) -> Rgb {
    let color = colors
        .into_iter()
        .find(|color| !used.contains(color))
        .expect("the bar cap leaves a distinct color for each series");
    used.push(color);
    color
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
                state_series_colors[s] = Some(next_unused_color(
                    &mut used_state_colors,
                    std::iter::once(state_colors.color(meaning))
                        .chain((0..count).map(|i| state_palette.color(i)))
                        .chain((0..count).map(|i| theme::neutral_series(style.theme, i))),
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
        let palette_count = palette_slots + state_colors_used.len();
        let palette = theme::lines(style.theme, palette_count);
        let mut palette_colors = Vec::with_capacity(palette_slots);
        let mut used_palette_colors = state_colors_used;
        for _ in 0..palette_slots {
            palette_colors.push(next_unused_color(
                &mut used_palette_colors,
                (0..palette_count)
                    .map(|i| palette.color(i))
                    .chain((0..palette_count).map(|i| theme::neutral_series(style.theme, i))),
            ));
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
                    (Some(slot), _) => palette_colors[s * shared_measures.len() + slot],
                    (None, Some(_)) => state_series_colors[s]
                        .expect("series with a state meaning has a state color"),
                    (None, None) if !plan.by.is_empty() => {
                        palette_colors[standalone_palette_slots[s]
                            .expect("standalone series has a palette color")]
                    }
                    _ => palette.color(m),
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

fn column_time_labels(
    scale: &Scale,
    range: (f64, f64),
    lo: f64,
    hi: f64,
    step: f64,
    local_grid: bool,
    zone: &Zone,
) -> Vec<(f64, String)> {
    let last = ((hi - lo) / step).round().max(0.0) as usize;
    let instant_at = |at: f64| {
        let micros = (at * 1000.0).round() as i64;
        if local_grid {
            zone.instant(micros)
        } else {
            micros
        }
    };
    let date_at = |at: f64| {
        zone.datetime(instant_at(at).div_euclid(1000))
            .map(|datetime| datetime.date())
    };
    let dated = date_at(lo).zip(date_at(hi)).is_some_and(|(a, b)| a != b);
    let format = if step < 60_000.0 {
        "%H:%M:%S%.f"
    } else {
        "%H:%M"
    };
    let actual_domain = if local_grid {
        let instant = |at: f64| zone.instant((at * 1000.0).round() as i64) as f64 / 1000.0;
        (instant(scale.domain.0), instant(scale.domain.1))
    } else {
        scale.domain
    };
    let clock = Scale {
        domain: actual_domain,
        ..*scale
    };
    let mut calendar_steps: Vec<_> = axes::fit_times(&clock, format, zone)
        .windows(2)
        .map(|pair| pair[1].0 - pair[0].0)
        .filter(|step| *step > 0.0)
        .collect();
    calendar_steps.sort_by(f64::total_cmp);
    let preferred_stride = calendar_steps
        .get(calendar_steps.len() / 2)
        .map_or(1, |calendar_step| {
            (calendar_step / step).round().max(1.0) as usize
        });
    // Keep short sub-day grids from labeling every point.
    let preferred_stride = if (60_000.0..30.0 * 60_000.0).contains(&step) {
        preferred_stride.max(2)
    } else {
        preferred_stride
    };
    let labels_for = |indices: &[usize]| {
        let mut previous_day = None;
        indices
            .iter()
            .map(|&index| {
                let at = lo + index as f64 * step;
                let instant = instant_at(at);
                let day = date_at(at);
                let first_of_day = dated && day != previous_day;
                previous_day = day;
                let text = if first_of_day && !zone.starts_day(instant as f64 / 1000.0) {
                    zone.label_microseconds(instant, &format!("%b %d {format}"))
                } else {
                    zone.label_microseconds(instant, if first_of_day { "%b %d" } else { format })
                };
                (index, text)
            })
            .collect::<Vec<_>>()
    };
    let fits = |labels: &[(usize, String)]| {
        let positioned: Vec<_> = labels
            .iter()
            .map(|(index, text)| {
                (
                    scale.map(lo + *index as f64 * step),
                    font::width(text, FONT),
                )
            })
            .collect();
        positioned
            .iter()
            .all(|(at, width)| at - width / 2.0 >= PAD && at + width / 2.0 <= range.1 - PAD)
            && positioned
                .windows(2)
                .all(|pair| pair[1].0 - pair[0].0 >= (pair[0].1 + pair[1].1) / 2.0 + 12.0)
    };
    let score = |indices: &[usize]| {
        let mut roundness = (0, 0, 0, 0);
        for &index in indices {
            let instant = instant_at(lo + index as f64 * step);
            let wall = zone.wall(instant).rem_euclid(86_400_000_000);
            roundness.0 += usize::from(zone.starts_day(instant as f64 / 1000.0));
            roundness.1 += usize::from(wall % 3_600_000_000 == 0);
            roundness.2 += usize::from(wall % 1_800_000_000 == 0);
            roundness.3 += usize::from(wall % 900_000_000 == 0);
        }
        (roundness, indices.len())
    };

    let mut one_label = Vec::new();
    type LabelScore = ((usize, usize, usize, usize), usize);
    for stride in preferred_stride..=last.max(preferred_stride) {
        let mut best: Option<(LabelScore, Vec<(f64, String)>)> = None;
        for phase in 0..stride.min(last + 1) {
            let mut indices: Vec<_> = (phase..=last).step_by(stride).collect();
            if indices.is_empty() {
                continue;
            }
            loop {
                let labels = labels_for(&indices);
                let retained: Vec<_> = labels
                    .iter()
                    .filter_map(|(index, text)| {
                        let at = scale.map(lo + *index as f64 * step);
                        let width = font::width(text, FONT);
                        (at - width / 2.0 >= PAD && at + width / 2.0 <= range.1 - PAD)
                            .then_some(*index)
                    })
                    .collect();
                if retained == indices {
                    break;
                }
                indices = retained;
                if indices.is_empty() {
                    break;
                }
            }
            let labels = labels_for(&indices);
            if indices.len() == 1 && one_label.is_empty() && fits(&labels) {
                one_label = labels
                    .iter()
                    .map(|(index, text)| (lo + *index as f64 * step, text.clone()))
                    .collect();
            }
            if indices.len() < 2 || !fits(&labels) {
                continue;
            }
            let candidate_score = score(&indices);
            if best
                .as_ref()
                .is_none_or(|(best_score, _)| candidate_score > *best_score)
            {
                best = Some((
                    candidate_score,
                    labels
                        .iter()
                        .map(|(index, text)| (lo + *index as f64 * step, text.clone()))
                        .collect(),
                ));
            }
        }
        if let Some((_, labels)) = best {
            return labels;
        }
    }
    one_label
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

fn horizontal(
    plan: &BarPlan,
    width: f64,
    mut top: f64,
    height: Height,
    warnings: &[String],
) -> Plot {
    let cat_title = plan.options.x_title.as_deref().unwrap_or(&plan.x);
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
            cat_title,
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
    mut top: f64,
    height: Height,
    warnings: &[String],
    notes: &mut DrawWarnings,
) -> Plot {
    let cat_title = plan.options.x_title.as_deref().unwrap_or(&plan.x);
    let axis_h = XAxis::height(cat_title);
    let label_room = (width * LABEL_SHARE).floor();
    let n = plan.panels.len() as f64;
    let chrome = top + axis_h + n * ROW + (n - 1.0) * PANEL_GAP + PAD;
    let natural = (width * 0.38).max(90.0) * (1.0 + 0.45 * (n - 1.0));
    let note_h = Warnings::new(
        &plan.warnings_for_draw(warnings, &DrawWarnings::default()),
        width,
    )
    .height();
    let h = match height {
        Height::Auto => natural,
        Height::Fill(h) => f64::from(h) - chrome - note_h,
        Height::AtMost(h) => natural.min(f64::from(h) - chrome - note_h),
    };
    let plot_h = (h / n).max(52.0);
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
                (plot_h / 32.0) as usize + 1,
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
    let left = (PAD + max_label + TICK).ceil();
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
                (plot_h / 32.0) as usize + 1,
                max_label,
                capacity,
            );
        }
    }
    let zone = plan.zone.clone().unwrap_or_default();
    let time_grid = plan
        .dates()
        .then(|| grid(&categories, &zone, capacity))
        .flatten();
    let grid_origin = time_grid.and_then(|(lo, _, step, _)| (step < DAY_MS).then_some(lo));
    let (domain, grid_step, local) = match time_grid {
        Some((lo, hi, step, local)) => ((lo - step / 2.0, hi + step / 2.0), step, local),
        None => ((0.0, categories.len() as f64), 1.0, false),
    };
    let position = |ms: f64| {
        if local {
            zone.wall((ms * 1000.0) as i64) as f64 / 1000.0
        } else {
            ms
        }
    };
    let dates = plan.dates();
    let text_categories = !dates && categories[0].1.position.is_none();
    let title = if dates && !cat_title.is_empty() {
        let low = categories
            .first()
            .and_then(|(_, c)| c.position)
            .unwrap_or(0.0);
        let high = categories
            .last()
            .and_then(|(_, c)| c.position)
            .unwrap_or(low);
        axes::time_title(cat_title, plan.zone.as_ref(), low, high)
    } else {
        cat_title.to_owned()
    };
    let mut axis = XAxis::new(
        (domain, false),
        (left, bottom),
        width,
        0.0,
        &title,
        |scale| {
            if let Some((lo, hi, step, local)) = time_grid.filter(|(_, _, step, _)| *step < DAY_MS)
            {
                column_time_labels(scale, (left, width), lo, hi, step, local, &zone)
            } else if time_grid.is_some() {
                let format = time_format(domain.1 - domain.0, plan.dates_only);
                let actual_domain = if local {
                    let instant = |ms: f64| zone.instant((ms * 1000.0) as i64) as f64 / 1000.0;
                    (instant(domain.0), instant(domain.1))
                } else {
                    domain
                };
                let clock = Scale {
                    domain: actual_domain,
                    ..*scale
                };
                axes::fit_times(&clock, format, &zone)
                    .into_iter()
                    .filter_map(|(t, label)| {
                        let t = position(t);
                        if let Some(origin) = grid_origin {
                            let intervals = (t - origin) / grid_step;
                            if (intervals - intervals.round()).abs() > 1e-8 {
                                return None;
                            }
                        }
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
                spaced_labels(&categories, scale, width, |i, _| i as f64 + 0.5)
            }
        },
    );
    let slot_size = (axis.x.range.1 - axis.x.range.0) * grid_step / (domain.1 - domain.0);
    if text_categories {
        let room = slot_size - 2.0;
        if room < font::width("M…", FONT) {
            notes.push("category labels do not fit; use render barchart to read them".to_owned());
        } else {
            // These labels have their own slots, so the axis must not thin them.
            let mut shortened = HashMap::new();
            let mut ambiguous = false;
            axis.ticks = categories
                .iter()
                .enumerate()
                .map(|(i, (_, c))| {
                    let tick = i as f64 + 0.5;
                    let at = (axis.x.map(tick), axis.bottom + TICK);
                    let label = Label::new(&c.label, at, Anchor::Top, FONT, room);
                    if shortened
                        .insert(label.text.clone(), c.label.clone())
                        .is_some_and(|previous| previous != c.label)
                    {
                        ambiguous = true;
                    }
                    (tick, label)
                })
                .collect();
            if ambiguous {
                notes.push(
                    "some category labels repeat after shortening; use render barchart to read them"
                        .to_owned(),
                );
            }
        }
    }
    let slots = categories
        .drain(..)
        .enumerate()
        .map(|(i, (category, c))| Slot {
            category,
            center: axis.x.map(if time_grid.is_some() {
                position(c.position.unwrap())
            } else {
                i as f64 + 0.5
            }),
        })
        .collect();
    // Width determines the extra warnings. Shorten the plots after fitting
    // the x labels so the warnings also fit the requested height.
    let reduce = if !notes.is_empty() && height != Height::Auto {
        let all = plan.warnings_for_draw(warnings, notes);
        let warning_h = Warnings::new(&all, width).height();
        let limit = match height {
            Height::Fill(h) | Height::AtMost(h) => f64::from(h),
            Height::Auto => unreachable!(),
        };
        ((chrome + n * plot_h + warning_h - limit) / n).clamp(0.0, plot_h - 52.0)
    } else {
        0.0
    };
    for (i, panel) in panels.iter_mut().enumerate() {
        panel.area.left = left;
        panel.area.right = axis.right;
        panel.area.top -= i as f64 * reduce;
        panel.area.bottom -= (i + 1) as f64 * reduce;
        panel.scale.range = (panel.area.bottom, panel.area.top);
        if let Some(title) = &mut panel.title {
            title.at.1 -= i as f64 * reduce;
        }
    }
    let shortened = n * reduce;
    axis.bottom -= shortened;
    for (_, label) in &mut axis.ticks {
        label.at.1 -= shortened;
    }
    if let Some(title) = &mut axis.title {
        title.at.1 -= shortened;
    }
    Plot {
        direction: plan.direction,
        panels,
        slots,
        slot_size,
        labels: Vec::new(),
        x_axis: Some(axis),
        bottom: bottom - shortened + axis_h,
    }
}

fn grid(
    categories: &[(usize, &Category)],
    zone: &Zone,
    capacity: usize,
) -> Option<(f64, f64, f64, bool)> {
    let utc: Vec<i64> = categories
        .iter()
        .map(|(_, c)| (c.position.unwrap() * 1000.0).round() as i64)
        .collect();
    let fits = |times: &[i64], local| {
        let step = grid_step(times)?;
        let (&low, &high) = times.first().zip(times.last())?;
        if (high - low) / step >= capacity as i64 {
            return None;
        }
        Some((
            low as f64 / 1000.0,
            high as f64 / 1000.0,
            step as f64 / 1000.0,
            local,
        ))
    };
    fits(&utc, false).or_else(|| {
        let wall: Vec<_> = utc.iter().map(|&t| zone.wall(t)).collect();
        (wall.windows(2).all(|w| w[0] < w[1]))
            .then(|| fits(&wall, true))
            .flatten()
    })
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
mod time_grid_tests {
    use super::*;
    use crate::charts::{self, Request, barchart};
    use crate::input;
    use crate::kit::scene::{Anchor, Shape};
    use crate::plan::Options;
    use std::collections::HashSet;

    fn plan(
        start: &str,
        step_minutes: i64,
        count: usize,
        zone_name: &str,
    ) -> (BarPlan, Vec<i64>, Zone) {
        let zone = Zone::named(zone_name).unwrap();
        let start = start.parse::<jiff::Timestamp>().unwrap().as_microsecond();
        let step = step_minutes * 60_000_000;
        let times: Vec<_> = (0..count).map(|i| start + i as i64 * step).collect();
        let mut csv = String::from("time,count\n");
        for (i, &micros) in times.iter().enumerate() {
            csv.push_str(&format!(
                "{},{}\n",
                jiff::Timestamp::from_microsecond(micros).unwrap(),
                i + 10
            ));
        }
        let table = input::read(csv.as_bytes()).unwrap();
        let request = Request::Columnchart(barchart::ColumnFlags::default());
        let chart = charts::plan(
            table,
            &request,
            Options {
                zone: zone.clone(),
                ..Default::default()
            },
        )
        .unwrap();
        let crate::charts::Plan::Columnchart(plan) = chart else {
            unreachable!()
        };
        (plan, times, zone)
    }

    fn labels_on_grid(plan: &BarPlan, times: &[i64], zone: &Zone, style: &Style) -> Vec<String> {
        let (scene, _) = draw(plan, &[], style);
        let mut centers: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect { from, to, .. }
                    if to.0 - from.0 > 2.0
                        && to.0 - from.0 < style.width as f64 / 2.0
                        && to.1 - from.1 > 30.0 =>
                {
                    Some((from.0 + to.0) / 2.0)
                }
                _ => None,
            })
            .collect();
        centers.sort_by(f64::total_cmp);
        centers.dedup_by(|a, b| (*a - *b).abs() < 0.1);
        assert_eq!(
            centers.len(),
            times.len(),
            "couldn't find each column: {centers:?}"
        );

        let expected: HashSet<_> = times
            .iter()
            .flat_map(|&micros| {
                [
                    zone.label_microseconds(micros, "%H:%M"),
                    zone.label_microseconds(micros, "%H:%M:%S%.f"),
                    zone.label_microseconds(micros, "%b %d"),
                    zone.label_microseconds(micros, "%b %d %H:%M"),
                    zone.label_microseconds(micros, "%b %d %H:%M:%S%.f"),
                ]
            })
            .collect();
        let months = [
            "Jan ", "Feb ", "Mar ", "Apr ", "May ", "Jun ", "Jul ", "Aug ", "Sep ", "Oct ", "Nov ",
            "Dec ",
        ];
        let mut labels: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Text {
                    text,
                    at,
                    anchor: Anchor::Top,
                    size,
                    ..
                } if text.contains(':') || months.iter().any(|month| text.starts_with(month)) => {
                    assert!(expected.contains(text), "off-grid time label: {text}");
                    let nearest = centers
                        .iter()
                        .min_by(|a, b| (at.0 - **a).abs().total_cmp(&(at.0 - **b).abs()))
                        .unwrap();
                    assert!(
                        (at.0 - *nearest).abs() < 1.0,
                        "{text} isn't on a column place: x={}, nearest={nearest}",
                        at.0
                    );
                    Some((at.0, text.clone(), font::width(text, *size)))
                }
                _ => None,
            })
            .collect();
        labels.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(labels.len() >= 2, "too few labels: {labels:?}");
        for pair in labels.windows(2) {
            assert!(
                pair[1].0 - pair[0].0 >= (pair[0].2 + pair[1].2) / 2.0 + 12.0,
                "time labels overlap: {pair:?}"
            );
        }
        labels.into_iter().map(|(_, text, _)| text).collect()
    }

    #[test]
    fn labels_follow_grids_across_steps_zones_and_clock_changes() {
        let steps = [5, 10, 15, 20, 45, 60, 90, 120, 180, 240, 300, 360, 480, 720];
        let zones = ["UTC", "America/Los_Angeles", "Asia/Kolkata"];
        let base = "2026-03-01T00:00:00Z"
            .parse::<jiff::Timestamp>()
            .unwrap()
            .as_microsecond();
        let style = Style {
            width: 1600,
            ..Style::saved()
        };
        for (step_index, step) in steps.into_iter().enumerate() {
            for (zone_index, zone_name) in zones.into_iter().enumerate() {
                let offset = ((step_index * 7 + zone_index * 13) % step as usize) as i64;
                let start = jiff::Timestamp::from_microsecond(base + offset * 60_000_000)
                    .unwrap()
                    .to_string();
                let (plan, times, zone) = plan(&start, step, 12, zone_name);
                labels_on_grid(&plan, &times, &zone, &style);
            }
        }

        let (long, times, zone) = plan("2026-03-01T08:30:00Z", 60, 48, "UTC");
        labels_on_grid(&long, &times, &zone, &style);
        let (dst, times, zone) = plan("2026-03-08T07:00:00Z", 60, 48, "America/Los_Angeles");
        let labels = labels_on_grid(&dst, &times, &zone, &style);
        assert!(
            labels.iter().any(|label| label.starts_with("Mar 08")),
            "{labels:?}"
        );
        assert!(
            labels.iter().any(|label| label.starts_with("Mar 09")),
            "{labels:?}"
        );
    }

    #[test]
    fn fifteen_minute_columns_prefer_half_hour_labels() {
        let (plan, times, zone) = plan("2026-01-02T09:00:00Z", 15, 5, "America/Los_Angeles");
        assert_eq!(times.len(), 5);
        let (scene, _) = draw(
            &plan,
            &[],
            &Style {
                width: 1600,
                ..Style::saved()
            },
        );
        let labels: Vec<_> = scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Text { text, .. } if text.contains(':') => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(labels, ["01:00", "01:30", "02:00"]);
        assert!(labels.iter().all(|label| {
            times
                .iter()
                .any(|&micros| zone.label_microseconds(micros, "%H:%M") == *label)
        }));
    }
}
