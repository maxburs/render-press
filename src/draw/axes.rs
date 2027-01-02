//! Axis scales: round-number ticks for numbers, ticks on powers of 10 for
//! log scales, and ticks on calendar boundaries for times.

use jiff::civil::{Date, Weekday};
use jiff::tz::AmbiguousOffset;

use super::layout::{EDGE, FONT, Label};
use super::theme::Colors;
use crate::kit::scene::font;
use crate::kit::scene::{Anchor, Canvas};
use crate::plan::Zone;
use crate::plan::times::Calendar;
use crate::plan::units::Unit;

/// Maps values from a domain onto pixels: evenly, or on a log scale by
/// their logarithms.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale {
    pub(crate) domain: (f64, f64),
    pub(crate) range: (f64, f64),
    pub(crate) log: bool,
}

impl Scale {
    pub(crate) fn map(&self, v: f64) -> f64 {
        let (d0, d1) = self.domain;
        let (r0, r1) = self.range;
        // Halved, so a domain wider than the largest float still maps.
        let half = if self.gap(d0, d1).is_finite() {
            1.0
        } else {
            0.5
        };
        let span = self.gap(d0 * half, d1 * half);
        if span == 0.0 {
            (r0 + r1) / 2.0
        } else {
            r0 + self.gap(d0 * half, v * half) / span * (r1 - r0)
        }
    }

    /// How far `b` is past `a` where the scale is even: their difference,
    /// or on a log scale the logarithm of their ratio.
    pub(crate) fn gap(&self, a: f64, b: f64) -> f64 {
        if self.log { ln_ratio(b, a) } else { b - a }
    }
}

/// The natural logarithm of `b / a`, for positive values, exact enough to
/// tell apart values too close for their own logarithms to differ.
fn ln_ratio(b: f64, a: f64) -> f64 {
    if (0.5..=2.0).contains(&(b / a)) {
        // Exact, as the values are within a factor of 2.
        let d = b - a;
        (d / a).ln_1p()
    } else {
        b.ln() - a.ln()
    }
}

/// The height of a line of text.
const ROW: f64 = 18.0;
const PAD: f64 = 8.0;
/// Space between tick labels and the plot, enough that the first is clear of
/// the y axis's lowest.
const TICK: f64 = 6.0;

/// The x axis under a chart's plots: its scale, its ticks, and its title.
pub(crate) struct XAxis {
    pub(crate) x: Scale,
    /// Where the plots end, which leaves room for the last tick's label.
    pub(crate) right: f64,
    /// The bottom of the plots, where the axis starts.
    pub(crate) bottom: f64,
    /// The ticks whose labels fit in the image.
    pub(crate) ticks: Vec<(f64, Label)>,
    pub(crate) title: Option<Label>,
}

impl XAxis {
    /// The height the axis takes under the plots, with a title or without.
    pub(crate) fn height(title: &str) -> f64 {
        let title = if title.is_empty() { 0.0 } else { ROW };
        TICK + ROW + title + 2.0
    }

    /// An axis over `domain`, on a log scale if `log`, for a chart `width`
    /// wide, whose plots start at `left` and end `bottom`. The scale ends
    /// `fade` short of the plots. `ticks` gives the ticks along a scale, with
    /// empty text for one to leave blank, and `title` the title for them. An
    /// empty one leaves the title out.
    pub(crate) fn new(
        (domain, log): ((f64, f64), bool),
        (left, bottom): (f64, f64),
        width: f64,
        fade: f64,
        title: impl Fn(&[(f64, String)]) -> String,
        ticks: impl Fn(&Scale) -> Vec<(f64, String)>,
    ) -> XAxis {
        let mut right = width - PAD;
        let mut x = Scale {
            domain,
            range: (left, right - fade),
            log,
        };
        let mut labels = Vec::new();
        // Leave room for the last tick label, which is centered on its tick.
        // Shortening the axis moves the tick by less, so it can take a few
        // passes.
        for _ in 0..12 {
            x.range = (left, right - fade);
            labels = ticks(&x);
            let last = labels.iter().rfind(|(_, l)| !l.is_empty());
            let overflow = last.map_or(0.0, |(v, l)| {
                x.map(*v) + font::width(l, FONT) / 2.0 - (width - EDGE)
            });
            if overflow <= 0.0 {
                break;
            }
            right = (right - overflow).floor();
        }
        let title = title(&labels);
        // Labels outside the image are left out, then any that would still
        // touch the one before, which the fewest ticks can leave.
        let mut ticks: Vec<(f64, Label)> = Vec::new();
        let mut cut_off = None;
        for (v, text) in labels {
            let at = x.map(v);
            let label = Label::new(&text, (at, bottom + TICK), Anchor::Top, FONT, f64::INFINITY);
            let last = ticks.iter().rfind(|(_, last)| !last.text.is_empty());
            let fits = text.is_empty()
                || last.is_none_or(|(_, last)| apart(at - last.at.0, last.width, label.width));
            if label.inside(width) && fits {
                ticks.push((v, label));
            } else if ticks.is_empty() && cut_off.is_none() {
                cut_off = Some((v, label));
            }
        }
        // One label doesn't give a scale, so the first moves inside.
        let mut shown = ticks.iter().filter(|(_, label)| !label.text.is_empty());
        if let (Some((_, next)), None, Some((v, mut label))) = (shown.next(), shown.next(), cut_off)
        {
            label.move_inside(width, EDGE);
            if apart(next.at.0 - label.at.0, label.width, next.width) {
                ticks.insert(0, (v, label));
            }
        }
        let center = ((left + right) / 2.0, bottom + TICK + ROW);
        let title = (!title.is_empty()).then(|| {
            let mut label = Label::new(&title, center, Anchor::Top, FONT, f64::INFINITY);
            if !label.inside(width) {
                // Off center, and shortened if need be, so it's inside the
                // image's sides.
                let room = width - 2.0 * PAD;
                let title = shorten_title(&title, room);
                label = Label::new(&title, center, Anchor::Top, FONT, room);
                label.move_inside(width, PAD);
            }
            label
        });
        XAxis {
            x,
            right,
            bottom,
            ticks,
            title,
        }
    }

    /// Paints the ticks, their labels, and the title. A label can be to the
    /// side of its tick, to stay inside the image.
    pub(crate) fn paint(&self, c: &mut Canvas, colors: &Colors) {
        for (t, label) in &self.ticks {
            let (at, top) = (self.x.map(*t), self.bottom);
            c.line((at, top), (at, top + 4.0), colors.axis, 1.0);
            if !label.text.is_empty() {
                label.paint(c, colors.text);
            }
        }
        if let Some(title) = &self.title {
            title.paint(c, colors.text);
        }
    }
}

/// An axis's title at most `room` wide, with its name shortened rather than
/// the unit or zone after it: `a_long…name (ms from 2h 15m 34.299s)`.
fn shorten_title(title: &str, room: f64) -> String {
    let unit = title.rfind(" (").filter(|_| title.ends_with(')'));
    let (name, unit) = title.split_at(unit.unwrap_or(title.len()));
    let room = room - font::width(unit, FONT);
    let name = Label::new(name, (0.0, 0.0), Anchor::Top, FONT, room);
    format!("{}{unit}", name.text)
}

/// As many ticks along `x` as fit without their labels at `size` touching,
/// starting from enough for labels about `sample` wide. `make` gives about
/// `count` ticks.
pub(crate) fn fit_ticks(
    x: &Scale,
    sample: f64,
    size: f64,
    make: impl Fn(usize) -> Vec<(f64, String)>,
) -> Vec<(f64, String)> {
    let length = (x.range.1 - x.range.0).abs();
    let mut count = ((length / (sample + 40.0)) as usize).max(2);
    loop {
        let ticks = make(count);
        if count <= 2 || all_apart(x, size, &ticks) {
            return ticks;
        }
        count -= 1;
    }
}

/// Whether the labels of `ticks` at `size` leave space between them.
fn all_apart(x: &Scale, size: f64, ticks: &[(f64, String)]) -> bool {
    ticks.windows(2).all(|w| {
        let room = x.map(w[1].0) - x.map(w[0].0);
        apart(room, font::width(&w[0].1, size), font::width(&w[1].1, size))
    })
}

/// As many round-number ticks along `x` as fit, counted from `from` in units
/// of `size`, both in the scale's own unit. If every one of `values` is a whole
/// number of them, the ticks are too, and numbers wider than `room` are in
/// scientific notation.
pub(crate) fn fit_numbers(
    x: &Scale,
    (from, size): (f64, f64),
    mut values: impl Iterator<Item = f64>,
    room: f64,
) -> Vec<(f64, String)> {
    let count_of = |v: f64| (v - from) / size;
    let (low, high) = (count_of(x.domain.0), count_of(x.domain.1));
    // Dividing by the unit can leave one a hair off.
    let hair = (high - low) * 1e-6;
    let whole = values.all(|v| (count_of(v) - count_of(v).round()).abs() <= hair);
    let make = |count: usize| -> Vec<(f64, String)> {
        let mut step = nice_step(high - low, count);
        if whole {
            step = step.max(1.0);
        }
        let mut ticks = number_ticks(low, high, step);
        if ticks.is_empty() {
            // The step is wider than the axis, so it can miss it.
            step = finer(step);
            ticks = number_ticks(low, high, step);
        }
        let labels = number_labels(&ticks, step, room, FONT);
        ticks
            .into_iter()
            .map(|v| from + v * size)
            .zip(labels)
            .collect()
    };
    let sample = font::width(&number_labels(&[high], 1.0, room, FONT)[0], FONT);
    fit_ticks(x, sample, FONT, make)
}

/// How far apart ticks are, or 0 with fewer than two.
pub(crate) fn step(ticks: &[(f64, String)]) -> f64 {
    match ticks {
        [(first, _), (second, _), ..] => second - first,
        _ => 0.0,
    }
}

/// How far an axis around the lone value `v` reaches either side of it: one
/// `unit`, or a tenth of a value so large that adding one can leave it as it
/// was.
pub(crate) fn around(v: f64, unit: f64) -> f64 {
    if v.abs() > 1e15 * unit {
        v.abs() / 10.0
    } else {
        unit
    }
}

/// As many ticks along a time axis as fit with labels in `format`, without
/// touching. Where the times have dates, but `format` has none and the axis
/// isn't within one day, the first tick of each day shows its date: alone
/// where the day starts, as in `Dec 21`, or else before the time, as in
/// `Dec 20 18:00`. A time that would touch a date leaves its tick blank. Of
/// dates that would touch, the latest stays, as the times after it would seem
/// to be the day before's without it. Where dates alone are too far apart for
/// two on the axis, as months can be over a few weeks, they're every nth of a
/// finer spacing instead, such as every second week.
pub(crate) fn fit_times(x: &Scale, format: &str, calendar: &Calendar) -> Vec<(f64, String)> {
    let (low, high) = x.domain;
    let zone = calendar.zone();
    let label = |t: f64, format: &str| zone.label(t.floor() as i64, format);
    let day = |t: f64| zone.datetime(t.floor() as i64).map(|t| t.date());
    let dated = calendar.has_dates() && format.starts_with("%H") && day(low) != day(high);

    let sample = font::width(&label(low, format), FONT);
    let make = |count: usize| {
        let mut ticks = time_ticks(low, high, format, count, zone);
        let mut before = None;
        for (t, text) in ticks.iter_mut().filter(|_| dated) {
            let today = day(*t);
            if today != before && zone.starts_day(*t) {
                *text = label(*t, "%b %d");
            }
            before = today;
        }
        ticks
    };
    let ticks = fit_ticks(x, sample, FONT, make);
    if !dated {
        if ticks.len() >= 2 && all_apart(x, FONT, &ticks) {
            return ticks;
        }
        let every_nth = |finer: Vec<(f64, String)>| {
            (1..finer.len())
                .map(|n| finer.iter().step_by(n).cloned().collect::<Vec<_>>())
                .find(|thinned| all_apart(x, FONT, thinned))
        };
        return (3..=12).map(make).find_map(every_nth).unwrap_or(ticks);
    }

    // The first tick of each day with room at the image's left edge.
    let inside = |t: f64, width: f64| x.map(t) - width / 2.0 >= EDGE;
    let mut firsts: Vec<usize> = (0..ticks.len())
        .filter(|&i| inside(ticks[i].0, font::width(&ticks[i].1, FONT)))
        .collect();
    firsts.dedup_by_key(|i| day(ticks[*i].0));
    let dates = firsts.into_iter().rev().map(|i| {
        let t = ticks[i].0;
        match zone.starts_day(t) {
            true => (i, label(t, "%b %d")),
            false => (i, format!("{} {}", label(t, "%b %d"), ticks[i].1)),
        }
    });
    let times = ticks.iter().map(|(_, text)| text.clone()).enumerate();
    // Each tick's label and how wide it is.
    let mut placed = vec![(String::new(), 0.0); ticks.len()];
    for (i, text) in dates.chain(times) {
        let width = font::width(&text, FONT);
        let at = |i: usize| x.map(ticks[i].0);
        let touches = |(j, (other, other_width)): (usize, &(String, f64))| {
            !other.is_empty() && !apart((at(j) - at(i)).abs(), width, *other_width)
        };
        if inside(ticks[i].0, width) && !placed.iter().enumerate().any(touches) {
            placed[i] = (text, width);
        }
    }
    let labels = placed.into_iter().map(|(text, _)| text);
    ticks.iter().map(|(t, _)| *t).zip(labels).collect()
}

/// Whether labels `a` and `b` pixels wide, centered `room` apart, leave
/// space between them.
pub(crate) fn apart(room: f64, a: f64, b: f64) -> bool {
    room >= (a + b) / 2.0 + 12.0
}

/// The round step, 1, 2 or 5 times a power of ten, that cuts `span` into at
/// most `count` parts.
pub(crate) fn nice_step(span: f64, count: usize) -> f64 {
    let raw = span / count.max(1) as f64;
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|step| *step >= raw * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

/// The next round step below `step`: 5 after 10, 2 after 5, 1 after 2.
pub(crate) fn finer(step: f64) -> f64 {
    let power = 10f64.powf(step.log10().floor());
    match (step / power).round() as u32 {
        5 => 2.0 * power,
        2 => power,
        _ => step / 2.0,
    }
}

/// A y axis's domain, step and ticks, cut into at most `count` parts. An
/// end given in `ends` is kept as it is. An end that isn't given is past
/// the values inside the range, `values`, and 0, unless a given end leaves
/// 0 out, and widened to a whole step, unless that's past the largest
/// float. With no room between the ends, the axis reaches past a given end
/// by a tenth of its size, and at least 1. A given end needn't fall on a
/// step, so where the step leaves fewer than two ticks on the axis, it's
/// made finer, and the ticks that gives are thinned to `count` parts.
/// `whole` says the values and given ends are whole numbers, so the steps
/// can be too.
pub(crate) fn y_axis(
    values: Option<(f64, f64)>,
    (min, max): (Option<f64>, Option<f64>),
    count: usize,
    whole: bool,
) -> (f64, f64, f64, Vec<f64>) {
    let holds_zero = min.is_none_or(|v| v <= 0.0) && max.is_none_or(|v| v >= 0.0);
    let values = match values {
        Some((lo, hi)) if holds_zero => Some((lo.min(0.0), hi.max(0.0))),
        None if holds_zero => Some((0.0, 0.0)),
        values => values,
    };
    let reach = |end: f64| (end.abs() / 10.0).max(1.0);
    let low = min.or(values.map(|v| v.0));
    let high = max.or(values.map(|v| v.1));
    let (low, high) = match (low, high) {
        (Some(low), Some(high)) if low < high => (low, high),
        _ => match (min, max) {
            (Some(min), _) => (min, (min + reach(min)).min(f64::MAX)),
            (None, Some(max)) => ((max - reach(max)).max(f64::MIN), max),
            (None, None) => (0.0, 1.0),
        },
    };
    let count = if whole {
        count.min((high - low).ceil().max(1.0) as usize)
    } else {
        count
    };
    // Rounding takes off a hair past a step, which values must keep.
    let domain = |step: f64| {
        let low_step = (low / step + 1e-9).floor() * step;
        let high_step = (high / step - 1e-9).ceil() * step;
        let rounded = (
            min.unwrap_or(low_step.min(low)),
            max.unwrap_or(high_step.max(high)),
        );
        if (rounded.1 - rounded.0).is_finite() {
            rounded
        } else {
            (low, high)
        }
    };
    let step = nice_step(high - low, count);
    if step == 0.0 || !step.is_finite() {
        return (low, high, step, Vec::new());
    }
    let (d0, d1) = domain(step);
    let ticks = number_ticks(d0, d1, step);
    if ticks.len() >= 2 {
        return (d0, d1, step, ticks);
    }
    // Each finer step is at most half the last, so a few reach a third of
    // the span, which always holds two ticks, unless the span is too small
    // for floats to cut, when the first step stays.
    let mut next = step;
    for _ in 0..8 {
        next = finer(next);
        if (whole && next < 1.0) || next <= 0.0 {
            break;
        }
        let (d0, d1) = domain(next);
        let finer_ticks = number_ticks(d0, d1, next);
        if finer_ticks.len() >= 2 {
            let ticks = spread(finer_ticks, (d1 - d0) / count as f64, |v| v);
            return (d0, d1, next, ticks);
        }
    }
    (d0, d1, step, ticks)
}

/// Ticks at least `gap` apart where `at` places them, from the first, or
/// the first and last where no other is that far from it.
fn spread(ticks: Vec<f64>, gap: f64, at: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut kept: Vec<f64> = Vec::new();
    for &v in &ticks {
        if kept
            .last()
            .is_none_or(|&last| at(v) - at(last) >= gap * (1.0 - 1e-9))
        {
            kept.push(v);
        }
    }
    match (kept.len(), ticks.first(), ticks.last()) {
        (1, Some(&first), Some(&last)) if ticks.len() >= 2 => vec![first, last],
        _ => kept,
    }
}

/// The multiples of `step` from `low` to `high`: none if the step is zero,
/// as it is for a span too small for a float to cut into parts. A step
/// finer than the floats between the ends gives each float once.
pub(crate) fn number_ticks(low: f64, high: f64, step: f64) -> Vec<f64> {
    if !(step > 0.0 && step.is_finite() && low.is_finite() && high.is_finite()) {
        return Vec::new();
    }
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    // A step is a part of the span, so this is a step too fine for it.
    if last.saturating_sub(first) > 1000 {
        return Vec::new();
    }
    let slack = step * 1e-6;
    let mut ticks: Vec<f64> = (first..=last)
        .map(|k| k as f64 * step)
        .filter(|v| low - slack <= *v && *v <= high + slack)
        .map(|v| v.clamp(low, high))
        .collect();
    ticks.dedup();
    ticks
}

/// The power of 10 with exponent `k`, read rather than multiplied so it's
/// the float nearest it.
fn power(k: i32) -> f64 {
    format!("1e{k}").parse().unwrap_or(f64::NAN)
}

/// The exponent of the largest power of 10 at or below `v`, above 0.
fn power_below(v: f64) -> i32 {
    let k = (v.log10().floor() as i32).clamp(-400, 400);
    if power(k) > v {
        k - 1
    } else if power(k + 1) <= v {
        k + 1
    } else {
        k
    }
}

/// The exponent of the smallest power of 10 at or above `v`, above 0.
fn power_above(v: f64) -> i32 {
    let k = power_below(v);
    if power(k) < v { k + 1 } else { k }
}

/// A log axis's ends: those given, `min` and `max`, and otherwise the
/// powers of 10 at or past `values`, the extent of the values inside the
/// range. Where that leaves no room, each end not given goes a power of 10
/// further, and with no values and no ends the axis runs from 1 to 10.
pub(crate) fn log_domain(
    values: Option<(f64, f64)>,
    (min, max): (Option<f64>, Option<f64>),
) -> (f64, f64) {
    let (Some(low), Some(high)) = (
        min.or(values.map(|v| v.0)).or(max),
        max.or(values.map(|v| v.1)).or(min),
    ) else {
        return (1.0, 10.0);
    };
    let (below, above) = (power_below(low), power_above(high));
    // The powers of 10 `further` past those, inside the floats above 0.
    let ends = |further: i32| {
        (
            min.unwrap_or_else(|| power(below - further).max(f64::from_bits(1))),
            max.unwrap_or_else(|| power(above + further).min(f64::MAX)),
        )
    };
    match ends(0) {
        (low, high) if low < high => (low, high),
        _ => ends(1),
    }
}

pub(crate) fn log_units(kind: crate::plan::Kind) -> &'static [Unit] {
    match kind {
        crate::plan::Kind::Duration => &Unit::LOG_DURATIONS,
        crate::plan::Kind::Filesize => &Unit::LOG_FILESIZES,
        _ => &[],
    }
}

/// About `count` ticks on a log axis from `low` to `high`, each with the
/// step its label needs. They fall on powers of 10 and, when the axis spans
/// less than 100 times, on 2 and 5 times each too, or on round values as on
/// a linear axis when fewer than two of those fit, at least two of them. Too
/// many are thinned.
pub(crate) fn log_ticks(low: f64, high: f64, count: usize) -> Vec<(f64, f64)> {
    let count = count.max(2);
    let inside = |v: f64| v.is_finite() && low * (1.0 - 1e-9) <= v && v <= high * (1.0 + 1e-9);
    let (first, last) = (power_below(low), power_above(high));
    // Every nth power, from the one that keeps the most, and then from one
    // whose exponent divides by n.
    let thin = |ticks: Vec<(f64, f64, i32)>| -> Vec<(f64, f64)> {
        let n = ticks.len().div_ceil(count).max(1);
        let start = (0..n.min(ticks.len()))
            .max_by_key(|&s| ((ticks.len() - s).div_ceil(n), ticks[s].2 % n as i32 == 0))
            .unwrap_or(0);
        ticks
            .into_iter()
            .skip(start)
            .step_by(n)
            .map(|(v, step, _)| (v, step))
            .collect()
    };
    if high < 100.0 * low {
        let ticks: Vec<(f64, f64, i32)> = (first..=last)
            .flat_map(|k| {
                [1, 2, 5].map(|m| {
                    let step = power(k).max(f64::from_bits(1));
                    (format!("{m}e{k}").parse().unwrap_or(f64::NAN), step, k)
                })
            })
            .filter(|t| inside(t.0))
            .collect();
        if ticks.len() >= 2 {
            let powers: Vec<_> = ticks.iter().copied().filter(|t| t.0 == t.1).collect();
            return if ticks.len() <= count {
                ticks.into_iter().map(|(v, step, _)| (v, step)).collect()
            } else if powers.len() >= 2 {
                thin(powers)
            } else {
                let n = ticks.len().div_ceil(count);
                ticks
                    .into_iter()
                    .step_by(n)
                    .map(|(v, step, _)| (v, step))
                    .collect()
            };
        }
        let step = nice_step(high - low, count);
        let mut ticks = (step, number_ticks(low, high, step));
        let mut next = step;
        for _ in 0..8 {
            if ticks.1.len() >= 2 {
                break;
            }
            next = finer(next);
            if next <= 0.0 {
                break;
            }
            let finer_ticks = number_ticks(low, high, next);
            if finer_ticks.len() >= 2 {
                let gap = ln_ratio(high, low) / count as f64;
                ticks = (next, spread(finer_ticks, gap, |v| ln_ratio(v, low)));
            }
        }
        let (step, ticks) = ticks;
        return ticks.into_iter().map(|v| (v, step)).collect();
    }
    thin(
        (first..=last)
            .map(|k| (power(k), power(k), k))
            .filter(|t| inside(t.0))
            .collect(),
    )
}

/// Labels for ticks on a log axis, each with the decimals its step needs,
/// that fit in `room` at `size` if they can. With `units`, largest first,
/// each is in the largest that its step is a whole number of, such as
/// `100µs` or `1ms`. If any is too wide, they're all in scientific notation.
pub(crate) fn log_labels(
    ticks: &[(f64, f64)],
    units: &[Unit],
    room: f64,
    size: f64,
) -> Vec<String> {
    let whole = |x: f64| x >= 1.0 - 1e-9 && (x - x.round()).abs() <= 1e-9 * x;
    let unit_of = |step: f64| {
        units
            .iter()
            .copied()
            .find(|u| whole(step / u.size()))
            .or(units.last().copied())
    };
    let label = |&(v, step): &(f64, f64), write: fn(f64, f64) -> String| match unit_of(step) {
        Some(u) => format!("{}{}", write(v / u.size(), step / u.size()), u.name()),
        None => write(v, step),
    };
    let full: Vec<String> = ticks.iter().map(|t| label(t, format_number)).collect();
    if full.iter().all(|l| font::width(l, size) <= room) {
        return full;
    }
    ticks.iter().map(|t| label(t, scientific)).collect()
}

/// A number with thousands separators and as many decimals as `step` needs.
pub(crate) fn format_number(v: f64, step: f64) -> String {
    let decimals = if step >= 1.0 {
        0
    } else {
        // At most the decimals of the smallest float, for a step of 0.
        ((-step.log10() - 1e-9).ceil() as usize).min(330)
    };
    let text = format!("{:.*}", decimals, v.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    if v < 0.0 && text.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        out.push('−');
    }
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

/// Labels for the ticks `values`, `step` apart, that fit in `room` at
/// `size` if they can: written out, or, if any is too wide for that, all
/// in scientific notation where it's shorter, such as `2.5e60`.
pub(crate) fn number_labels(values: &[f64], step: f64, room: f64, size: f64) -> Vec<String> {
    let widest =
        |labels: &[String]| (labels.iter().map(|l| font::width(l, size))).fold(0.0, f64::max);
    let full: Vec<String> = values.iter().map(|&v| format_number(v, step)).collect();
    if widest(&full) <= room {
        return full;
    }
    let short: Vec<String> = values.iter().map(|&v| scientific(v, step)).collect();
    if widest(&short) < widest(&full) {
        short
    } else {
        full
    }
}

/// A number in scientific notation, with as many digits as `step` needs.
fn scientific(v: f64, step: f64) -> String {
    if v == 0.0 {
        return "0".to_owned();
    }
    let digits = |x: f64| (x.abs().log10() + 1e-9).floor();
    let decimals = (digits(v) - digits(step)).clamp(0.0, 17.0) as usize;
    let text = format!("{v:.decimals$e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = if mantissa.contains('.') {
        mantissa.trim_end_matches('0').trim_end_matches('.')
    } else {
        mantissa
    };
    format!("{mantissa}e{exponent}").replace('-', "−")
}

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// A tick spacing. Ticks of an hour or less step in real time, so they
/// repeat a label when clocks go back; longer ones fall on local calendar
/// boundaries.
#[derive(Debug, Clone, Copy)]
enum Every {
    /// Milliseconds, from a local boundary.
    Real(i64),
    /// Local hours that divide by this.
    Hours(i8),
    /// Local days since 1970 that divide by this.
    Days(i64),
    /// Mondays.
    Weeks,
    /// Months since year 0 that divide by this.
    Months(i32),
}

impl Every {
    fn approx_ms(self) -> f64 {
        match self {
            Every::Real(ms) => ms as f64,
            Every::Hours(n) => (i64::from(n) * HOUR) as f64,
            Every::Days(n) => (n * DAY) as f64,
            Every::Weeks => (7 * DAY) as f64,
            Every::Months(n) => f64::from(n) * 30.44 * DAY as f64,
        }
    }

    /// What labels add to their format, for spacings below a second: as many
    /// decimals as the spacing has.
    fn decimals(self) -> &'static str {
        match self {
            Every::Real(..10) => "%.3f",
            Every::Real(..100) => "%.2f",
            Every::Real(..SECOND) => "%.1f",
            _ => "",
        }
    }
}

/// The tick spacings that suit each label format, finest first.
fn spacings(format: &str) -> Vec<Every> {
    let real = |units: &[i64], size: i64| -> Vec<Every> {
        units.iter().map(|&n| Every::Real(n * size)).collect()
    };
    let months = [1, 2, 3, 6].map(Every::Months);
    let years = [1, 2, 5, 10, 20, 50, 100].map(|n| Every::Months(n * 12));
    match format {
        "%H:%M:%S" => [
            real(&[1, 2, 5, 10, 20, 50, 100, 200, 500], 1),
            real(&[1, 2, 5, 10, 15, 30], SECOND),
            real(&[1, 2, 5], MINUTE),
        ]
        .concat(),
        "%H:%M" => [
            real(&[1, 2, 5, 10, 15, 30], MINUTE),
            real(&[1], HOUR),
            [2, 3, 6, 12].map(Every::Hours).to_vec(),
            vec![Every::Days(1)],
        ]
        .concat(),
        "%b %d" => [
            vec![Every::Days(1), Every::Days(2), Every::Weeks],
            months.to_vec(),
        ]
        .concat(),
        _ => [months.to_vec(), years.to_vec()].concat(),
    }
}

/// Ticks at calendar boundaries in `zone` between two times in
/// milliseconds, about `count` of them if the format allows, labeled with
/// `format`, and decimals if they're less than a second apart.
fn time_ticks(low: f64, high: f64, format: &str, count: usize, zone: &Zone) -> Vec<(f64, String)> {
    let off_by = |every: &Every| {
        let ticks = (high - low) / every.approx_ms();
        (ticks.max(0.5) / count.max(1) as f64).ln().abs()
    };
    let every = spacings(format)
        .into_iter()
        .min_by(|a, b| off_by(a).total_cmp(&off_by(b)))
        .expect("every format has spacings");
    let format = format!("{format}{}", every.decimals());
    // Ticks are whole milliseconds, which can be before `low`. On a short axis
    // that's visibly outside it.
    let first = low - (high - low) * 1e-3;
    tick_times(low.floor() as i64, high.floor() as i64, every, zone)
        .into_iter()
        .filter(|t| *t as f64 >= first)
        .map(|t| (t as f64, zone.label(t, &format)))
        .collect()
}

/// Days since 1970-01-01, as written.
fn epoch_day(date: Date) -> i64 {
    date.duration_since(jiff::civil::date(1970, 1, 1)).as_secs() / 86_400
}

fn tick_times(low: i64, high: i64, every: Every, zone: &Zone) -> Vec<i64> {
    let (Some(first), Some(last)) = (zone.datetime(low), zone.datetime(high)) else {
        return Vec::new();
    };
    // A day either side, for a change that moves the clock back past midnight.
    let days = || {
        let mut date = first.date().yesterday().unwrap_or(first.date());
        let end = last.date().tomorrow().unwrap_or(last.date());
        std::iter::from_fn(move || {
            let today = date;
            date = date.tomorrow().ok()?;
            Some(today)
        })
        .take_while(move |d| *d <= end)
    };
    let within = |t: &i64| (low..=high).contains(t);
    let mut ticks: Vec<i64> = match every {
        Every::Real(step) => {
            let offset = zone.wall(low * 1000) / 1000 - low;
            let first = (low + offset + step - 1).div_euclid(step) * step - offset;
            (0..)
                .map(|k| first + k * step)
                .take_while(|t| *t <= high)
                .collect()
        }
        Every::Hours(n) => days()
            .flat_map(|date| {
                (0i8..24)
                    .step_by(n as usize)
                    .map(move |h| date.at(h, 0, 0, 0))
            })
            .filter_map(|at| {
                let at = zone.tz().to_ambiguous_timestamp(at);
                let skipped = matches!(at.offset(), AmbiguousOffset::Gap { .. });
                (!skipped).then(|| at.earlier().ok()).flatten()
            })
            .map(|t| t.as_millisecond())
            .filter(within)
            .collect(),
        Every::Days(n) => days()
            .filter(|date| epoch_day(*date) % n == 0)
            .filter_map(|date| zone.day_start(date))
            .filter(within)
            .collect(),
        Every::Weeks => days()
            .filter(|date| date.weekday() == Weekday::Monday)
            .filter_map(|date| zone.day_start(date))
            .filter(within)
            .collect(),
        Every::Months(n) => {
            let start = first.date();
            let mut month = i32::from(start.year()) * 12 + i32::from(start.month()) - 1;
            month = month.div_euclid(n) * n;
            let mut out = Vec::new();
            loop {
                let year = i16::try_from(month.div_euclid(12)).ok();
                let Some(date) =
                    year.and_then(|y| Date::new(y, (month.rem_euclid(12) + 1) as i8, 1).ok())
                else {
                    break;
                };
                month += n;
                let Some(t) = zone.day_start(date) else {
                    continue;
                };
                if t > high {
                    break;
                }
                if t >= low {
                    out.push(t);
                }
            }
            out
        }
    };
    ticks.sort_unstable();
    ticks.dedup();
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_have_thousands_separators() {
        assert_eq!(format_number(15_000.0, 5000.0), "15,000");
        assert_eq!(format_number(1_234_567.0, 1.0), "1,234,567");
        assert_eq!(format_number(-2500.0, 500.0), "−2,500");
        assert_eq!(format_number(0.30000000000000004, 0.1), "0.3");
        assert_eq!(format_number(-0.0, 0.5), "0.0");
    }

    #[test]
    fn numbers_too_wide_switch_to_scientific_notation() {
        let ticks = [0.0, 1000.0, 2000.0];
        assert_eq!(
            number_labels(&ticks, 1000.0, 72.0, 12.0),
            ["0", "1,000", "2,000"]
        );
        let ticks = number_ticks(0.0, 1.5e60, 5e59);
        let labels = number_labels(&ticks, 5e59, 72.0, 12.0);
        assert_eq!(labels, ["0", "5e59", "1e60", "1.5e60"]);
        let ticks = number_ticks(-2e-7, 3e-7, 1e-7);
        let labels = number_labels(&ticks, 1e-7, 40.0, 12.0);
        assert_eq!(labels, ["−2e−7", "−1e−7", "0", "1e−7", "2e−7", "3e−7"]);
    }

    #[test]
    fn x_labels_that_would_touch_are_left_out_after_those_outside_the_image() {
        let kept = |at: &'static [f64]| -> Vec<f64> {
            let axis = XAxis::new(
                ((0.0, 100.0), false),
                (8.0, 100.0),
                400.0,
                0.0,
                |_| String::new(),
                |_| {
                    at.iter()
                        .map(|&v| (v, "1,000,000,000".to_owned()))
                        .collect()
                },
            );
            axis.ticks.iter().map(|(v, _)| *v).collect()
        };
        assert_eq!(kept(&[40.0, 45.0, 70.0]), [40.0, 70.0]);
        // The first hangs off the image, so the one that would touch it
        // stays.
        assert_eq!(kept(&[0.0, 10.0, 50.0]), [10.0, 50.0]);
    }

    #[test]
    fn an_axis_with_two_labels_keeps_the_first() {
        let drawn = |text: &str| -> Vec<(String, f64)> {
            let axis = XAxis::new(
                ((0.0, 100.0), false),
                (8.0, 100.0),
                240.0,
                0.0,
                |_| String::new(),
                |_| vec![(0.0, text.to_owned()), (100.0, text.to_owned())],
            );
            let labels = axis.ticks.into_iter().map(|(_, l)| (l.text, l.at.0));
            labels.collect()
        };
        let labels = drawn("10,000");
        assert_eq!(labels.len(), 2);
        // Beside its tick, at the image's edge.
        let half = font::width("10,000", FONT) / 2.0;
        assert!((labels[0].1 - half - EDGE).abs() < 1e-9);
        // With no room for both, only the last stays.
        assert_eq!(drawn("1,000,000,000,000,000").len(), 1);
    }

    #[test]
    fn long_titles_keep_their_unit_whole() {
        let drawn = |title: &str| {
            let axis = XAxis::new(
                ((0.0, 1.0), false),
                (8.0, 100.0),
                240.0,
                0.0,
                |_| title.to_owned(),
                |_| Vec::new(),
            );
            axis.title.unwrap().text
        };
        for name in ["operation_start → operation_end", "Ünïcode ÀVAWATo"] {
            for unit in [" (ms from 2h 15m 34.299s)", " (America/Los_Angeles)"] {
                let title = drawn(&format!("{}{unit}", name.repeat(3)));
                let name = title.strip_suffix(unit);
                assert!(name.is_some_and(|name| name.contains('…')), "{title}");
                assert!(font::width(&title, FONT) <= 240.0 - 2.0 * PAD, "{title}");
            }
        }
    }

    #[test]
    fn a_span_too_small_to_cut_into_steps_has_no_ticks() {
        let span = 3.8e-322;
        assert!(number_ticks(0.0, span, nice_step(span, 40)).is_empty());
        let next = 1.0f64.next_up();
        let ticks = number_ticks(1.0, next, nice_step(next - 1.0, 5));
        assert_eq!(ticks, [1.0, next]);
        let (low, high, _, ticks) = y_axis(Some((0.0, 1e-323)), (None, None), 5, false);
        assert_eq!((low, high), (0.0, 1e-323));
        assert!(ticks.is_empty());
        // Given ends too close to cut keep the tick the first step has.
        let ends = (Some(3.77), Some(3.77f64.next_up()));
        assert_eq!(y_axis(None, ends, 5, false).3.len(), 1);
        assert_eq!(log_ticks(3.77, 3.77f64.next_up(), 5).len(), 1);
    }

    /// The domain and step of a y axis.
    fn y_domain(
        values: Option<(f64, f64)>,
        ends: (Option<f64>, Option<f64>),
        count: usize,
        whole: bool,
    ) -> (f64, f64, f64) {
        let (low, high, step, _) = y_axis(values, ends, count, whole);
        (low, high, step)
    }

    #[test]
    fn y_domains_start_at_zero_and_end_on_a_step() {
        let none = (None, None);
        assert_eq!(
            y_domain(Some((1200.0, 15_300.0)), none, 5, true),
            (0.0, 20_000.0, 5000.0)
        );
        assert_eq!(y_domain(Some((-3.0, 7.0)), none, 5, true), (-4.0, 8.0, 2.0));
        assert_eq!(y_domain(Some((0.0, 0.0)), none, 5, true), (0.0, 1.0, 1.0));
        assert_eq!(y_domain(Some((0.0, 0.0)), none, 5, false), (0.0, 1.0, 0.2));
        assert_eq!(y_domain(None, none, 5, false), (0.0, 1.0, 0.2));
        // An end a hair inside the values, from rounding, moves out to them.
        for top in [0.000005, 1.0000000001] {
            let (_, high, _) = y_domain(Some((top, top)), none, 5, false);
            assert!(high >= top, "{high} < {top}");
        }
    }

    #[test]
    fn y_domains_near_the_largest_float_stay_finite() {
        let none = (None, None);
        for (values, ends) in [
            (Some((0.0, 1.7e308)), none),
            (Some((0.0, 1.7e308)), (Some(0.0), None)),
            (None, (Some(1.62e308), None)),
            (None, (Some(f64::MAX), None)),
            (None, (None, Some(f64::MIN))),
            (Some((0.0, 7e307)), (Some(-1e308), None)),
        ] {
            let (low, high, step) = y_domain(values, ends, 5, false);
            assert!((high - low).is_finite(), "{values:?} {ends:?}");
            assert!(number_ticks(low, high, step).len() <= 6);
        }
        let wide = Scale {
            domain: (-1e308, 1e308),
            range: (0.0, 100.0),
            log: false,
        };
        assert_eq!(wide.map(0.0), 50.0);
    }

    #[test]
    fn y_domains_keep_the_ends_given() {
        // The other end is past the values, rounded to a step.
        assert_eq!(
            y_domain(Some((12.0, 47.0)), (Some(10.0), None), 5, true),
            (10.0, 50.0, 10.0)
        );
        assert_eq!(
            y_domain(Some((12.0, 47.0)), (None, Some(45.0)), 5, true),
            (0.0, 45.0, 10.0)
        );
        // Both given: neither is rounded, and the ticks fall between.
        assert_eq!(
            y_domain(Some((1.0, 2.0)), (Some(-0.5), Some(3.3)), 5, false),
            (-0.5, 3.3, 1.0)
        );
        // 0 above --y-max isn't drawn.
        assert_eq!(
            y_domain(Some((-48.0, -21.0)), (None, Some(-10.0)), 5, true),
            (-50.0, -10.0, 10.0)
        );
    }

    #[test]
    fn y_domains_with_ends_given_keep_two_ticks_on_short_panels() {
        let ticks = |(_, _, _, ticks): (f64, f64, f64, Vec<f64>)| {
            ticks
                .into_iter()
                .map(|v| (v * 1e9).round() / 1e9)
                .collect::<Vec<_>>()
        };
        // A step of 0.5 or 50 has no multiple, or one, between the ends.
        assert_eq!(
            ticks(y_axis(Some((1.1, 1.3)), (Some(1.01), Some(1.45)), 2, false)),
            [1.2, 1.4]
        );
        assert_eq!(
            ticks(y_axis(
                Some((60.0, 99.0)),
                (Some(51.0), Some(99.0)),
                2,
                true
            )),
            [60.0, 80.0]
        );
        assert_eq!(
            ticks(y_axis(Some((60.0, 99.0)), (Some(51.0), None), 2, true)),
            [60.0, 100.0]
        );
        // Whole numbers keep a whole step, which ends a unit apart allow.
        assert_eq!(
            ticks(y_axis(None, (Some(51.0), Some(52.0)), 2, true)),
            [51.0, 52.0]
        );
        // The finer step's ticks are thinned to the parts that fit.
        assert_eq!(
            ticks(y_axis(Some((6.0, 14.0)), (Some(5.1), Some(14.9)), 2, false)),
            [6.0, 12.0]
        );
    }

    #[test]
    fn y_domains_reach_past_an_end_with_nothing_beside_it() {
        assert_eq!(
            y_domain(None, (Some(100.0), None), 5, true),
            (100.0, 110.0, 2.0)
        );
        assert_eq!(
            y_domain(None, (None, Some(-100.0)), 5, true),
            (-110.0, -100.0, 2.0)
        );
        // Values all at the given end, or none left past a small one.
        assert_eq!(
            y_domain(Some((5.0, 5.0)), (Some(5.0), None), 5, true),
            (5.0, 6.0, 1.0)
        );
        assert_eq!(y_domain(None, (Some(0.0), None), 5, true), (0.0, 1.0, 1.0));
        // A negative --y-min with no values keeps 0 in the range.
        assert_eq!(
            y_domain(None, (Some(-5.0), None), 5, true),
            (-5.0, 0.0, 1.0)
        );
    }

    fn ms(s: &str) -> f64 {
        s.parse::<jiff::Timestamp>().unwrap().as_millisecond() as f64
    }

    fn labels(ticks: &[(f64, String)]) -> Vec<&str> {
        ticks.iter().map(|(_, l)| l.as_str()).collect()
    }

    #[test]
    fn time_ticks_fall_on_calendar_boundaries() {
        let utc = Zone::utc();
        let weeks = time_ticks(
            ms("2026-10-01T00:00Z"),
            ms("2026-12-29T00:00Z"),
            "%b %d",
            14,
            &utc,
        );
        assert_eq!(labels(&weeks)[..3], ["Oct 05", "Oct 12", "Oct 19"]);

        let years = time_ticks(
            ms("2019-05-01T00:00Z"),
            ms("2026-02-01T00:00Z"),
            "%Y-%m",
            3,
            &utc,
        );
        assert_eq!(labels(&years), ["2020-01", "2022-01", "2024-01", "2026-01"]);
    }

    #[test]
    fn time_ticks_below_a_second_have_the_decimals_they_need() {
        let ticks = |low: &str, high: &str, count| {
            let day = |time: &str| ms(&format!("2026-10-01T{time}Z"));
            let ticks = time_ticks(day(low), day(high), "%H:%M:%S", count, &Zone::utc());
            labels(&ticks).join(" ")
        };
        assert_eq!(
            ticks("10:30:02.4", "10:30:04.1", 4),
            "10:30:02.5 10:30:03.0 10:30:03.5 10:30:04.0"
        );
        assert_eq!(
            ticks("10:30:02.985", "10:30:03.03", 2),
            "10:30:03.00 10:30:03.02"
        );
        assert_eq!(
            ticks("10:30:02.998", "10:30:03.002", 5),
            "10:30:02.998 10:30:02.999 10:30:03.000 10:30:03.001 10:30:03.002"
        );
        assert_eq!(
            ticks("10:30:01.5", "10:30:04.5", 3),
            "10:30:02 10:30:03 10:30:04"
        );
        // No tick is after the end, before 1970 either.
        let ticks = time_ticks(-20.5, -10.5, "%H:%M:%S", 5, &Zone::utc());
        assert_eq!(labels(&ticks).last(), Some(&"23:59:59.988"));
    }

    #[test]
    fn number_ticks_count_from_where_they_say() {
        let x = Scale {
            domain: (8_134_299.0, 8_134_305.0),
            range: (0.0, 300.0),
            log: false,
        };
        let ticks = fit_numbers(&x, (8_134_299.0, 1.0), [8_134_305.0].into_iter(), 1e3);
        assert_eq!(ticks[0], (8_134_299.0, "0".to_owned()));
        let (at, label) = ticks.last().unwrap();
        assert_eq!(*at - 8_134_299.0, label.parse::<f64>().unwrap());
        // Whole numbers get no ticks between them, but others do.
        let x = Scale {
            domain: (0.0, 2.0),
            ..x
        };
        let labels_of = |values: [f64; 2]| {
            let ticks = fit_numbers(&x, (0.0, 1.0), values.into_iter(), 1e3);
            labels(&ticks).join(" ")
        };
        assert_eq!(labels_of([0.0, 2.0]), "0 1 2");
        assert!(labels_of([0.5, 2.0]).starts_with("0.0 0."));
    }

    #[test]
    fn time_ticks_follow_local_time_across_daylight_saving_changes() {
        let la = Zone::named("America/Los_Angeles").unwrap();
        let days = time_ticks(
            ms("2026-10-31T00:00-07:00"),
            ms("2026-11-02T00:00-08:00"),
            "%b %d",
            3,
            &la,
        );
        let at: Vec<f64> = days.iter().map(|(t, _)| *t).collect();
        assert_eq!(
            at,
            [
                ms("2026-10-31T00:00-07:00"),
                ms("2026-11-01T00:00-07:00"),
                ms("2026-11-02T00:00-08:00")
            ]
        );
        assert_eq!(labels(&days), ["Oct 31", "Nov 01", "Nov 02"]);

        let hours = time_ticks(
            ms("2026-11-01T00:00-07:00"),
            ms("2026-11-01T02:00-08:00"),
            "%H:%M",
            4,
            &la,
        );
        assert_eq!(labels(&hours), ["00:00", "01:00", "01:00", "02:00"]);

        let quarters = time_ticks(
            ms("2026-11-01T00:00-07:00"),
            ms("2026-11-02T00:00-08:00"),
            "%H:%M",
            4,
            &la,
        );
        assert_eq!(
            labels(&quarters),
            ["00:00", "06:00", "12:00", "18:00", "00:00"]
        );
        assert_eq!(quarters[1].0, ms("2026-11-01T06:00-08:00"));

        let spring = time_ticks(
            ms("2026-03-08T00:00-08:00"),
            ms("2026-03-08T08:00-07:00"),
            "%H:%M",
            4,
            &la,
        );
        assert_eq!(labels(&spring), ["00:00", "04:00", "06:00", "08:00"]);
    }

    /// The labels of a time axis over `times`, in clock times where they
    /// aren't dates, that starts `left` pixels into the image and is `width`
    /// long.
    fn time_labels(times: [&str; 2], (left, width): (f64, f64), zone: &Zone) -> Vec<String> {
        let x = Scale {
            domain: (ms(times[0]), ms(times[1])),
            range: (left, left + width),
            log: false,
        };
        let ticks = fit_times(&x, "%H:%M", &Calendar::Zone(zone.clone()));
        ticks.into_iter().map(|(_, l)| l).collect()
    }

    #[test]
    fn the_first_tick_of_each_day_shows_the_date() {
        let utc = Zone::utc();
        let days = ["2026-12-20T00:00Z", "2026-12-21T21:00Z"];
        assert_eq!(
            time_labels(days, (50.0, 700.0), &utc),
            [
                "Dec 20", "06:00", "12:00", "18:00", "Dec 21", "06:00", "12:00", "18:00"
            ]
        );
        // With the time where the day doesn't start at the tick.
        let night = ["2026-12-20T17:00Z", "2026-12-21T09:00Z"];
        assert_eq!(
            time_labels(night, (50.0, 400.0), &utc),
            ["Dec 20 18:00", "21:00", "Dec 21", "03:00", "06:00", "09:00"]
        );
        // The same times are within one day in Los Angeles.
        let la = Zone::named("America/Los_Angeles").unwrap();
        let day = ["2026-12-20T20:00Z", "2026-12-21T04:00Z"];
        assert_eq!(
            time_labels(day, (50.0, 330.0), &la),
            ["12:00", "14:00", "16:00", "18:00", "20:00"]
        );
        assert_eq!(
            time_labels(day, (50.0, 330.0), &utc),
            ["Dec 20 20:00", "22:00", "Dec 21", "02:00", "04:00"]
        );
    }

    #[test]
    fn a_short_axis_of_dates_has_every_nth_week_where_months_are_too_coarse() {
        let dates = |from: &str, to: &str, width: f64| {
            let x = Scale {
                domain: (ms(from), ms(to)),
                range: (40.0, 40.0 + width),
                log: false,
            };
            let ticks = fit_times(&x, "%b %d", &Calendar::Zone(Zone::utc()));
            ticks.into_iter().map(|(_, l)| l).collect::<Vec<_>>()
        };
        // No month starts here, and only November does below.
        let january = ("2026-01-01T12:00Z", "2026-01-31T12:00Z");
        assert_eq!(
            dates(january.0, january.1, 300.0),
            ["Jan 05", "Jan 12", "Jan 19", "Jan 26"]
        );
        assert_eq!(dates(january.0, january.1, 200.0), ["Jan 05", "Jan 19"]);
        assert_eq!(dates(january.0, january.1, 100.0), ["Jan 05", "Jan 26"]);
        assert_eq!(
            dates("2026-10-02T00:00Z", "2026-11-30T00:00Z", 300.0),
            ["Oct 05", "Oct 19", "Nov 02", "Nov 16", "Nov 30"]
        );
        // Two months start here, too close together for both their dates.
        assert_eq!(
            dates("2026-01-15T12:00Z", "2026-03-20T12:00Z", 110.0),
            ["Jan 19", "Feb 23"]
        );
    }

    #[test]
    fn a_day_that_skips_midnight_shows_its_date_where_it_starts() {
        // 00:00 to 01:00 on March 8 doesn't exist.
        let zone = Zone::named("CST5CDT,M3.2.0/0,M11.1.0/1").unwrap();
        let spring = ["2026-03-07T22:00-05:00", "2026-03-08T04:00-04:00"];
        assert_eq!(
            time_labels(spring, (50.0, 400.0), &zone),
            ["Mar 07 22:00", "23:00", "Mar 08", "02:00", "03:00", "04:00"]
        );
    }

    #[test]
    fn dates_are_the_last_labels_to_go() {
        let utc = Zone::utc();
        let night = ["2026-12-20T20:00Z", "2026-12-21T09:00Z"];
        assert_eq!(time_labels(night, (50.0, 150.0), &utc), ["Dec 21", "06:00"]);
        assert_eq!(time_labels(night, (50.0, 60.0), &utc), ["Dec 21", ""]);
        // The latest date stays, or the times after it would seem to be on
        // the day before.
        let days = ["2026-12-20T00:00Z", "2026-12-21T09:00Z"];
        assert_eq!(
            time_labels(days, (50.0, 100.0), &utc),
            ["Dec 20", "", "Dec 21"]
        );
        assert_eq!(time_labels(days, (50.0, 60.0), &utc), ["", "", "Dec 21"]);
        // A blank tick beside a date doesn't hide it.
        let last = ["2026-12-20T19:10Z", "2026-12-21T00:00Z"];
        let axis = XAxis::new(
            ((ms(last[0]), ms(last[1])), false),
            (188.0, 100.0),
            240.0,
            0.0,
            |_| String::new(),
            |x| fit_times(x, "%H:%M", &Calendar::Written),
        );
        let drawn: Vec<&str> = axis.ticks.iter().map(|(_, l)| l.text.as_str()).collect();
        assert_eq!(drawn, ["", "", "Dec 21"]);
        // Where a date has no room at the image's edge, the next tick has it.
        assert_eq!(
            time_labels(days, (16.0, 400.0), &utc),
            ["", "Dec 20 06:00", "12:00", "18:00", "Dec 21", "06:00"]
        );
        // A date and time too wide for the image's edge is only the time.
        let edge = ["2026-12-20T20:30Z", "2026-12-21T09:00Z"];
        assert_eq!(
            time_labels(edge, (16.0, 400.0), &utc),
            ["21:00", "Dec 21", "03:00", "06:00", "09:00"]
        );
    }

    #[test]
    fn time_ticks_skip_a_day_that_never_happened() {
        // Samoa skipped 2011-12-30, crossing the date line.
        let apia = Zone::named("Pacific/Apia").unwrap();
        let days = time_ticks(
            ms("2011-12-29T00:00-10:00"),
            ms("2011-12-31T00:00+14:00"),
            "%b %d",
            3,
            &apia,
        );
        assert_eq!(labels(&days), ["Dec 29", "Dec 31"]);
    }

    #[test]
    fn log_domains_reach_the_powers_of_10_past_the_values() {
        assert_eq!(log_domain(Some((30.0, 70.0)), (None, None)), (10.0, 100.0));
        assert_eq!(log_domain(Some((0.02, 3e5)), (None, None)), (0.01, 1e6));
        // Ends given are kept, and those on a power of 10 aren't widened.
        assert_eq!(
            log_domain(Some((30.0, 70.0)), (Some(20.0), None)),
            (20.0, 100.0)
        );
        assert_eq!(log_domain(Some((10.0, 100.0)), (None, None)), (10.0, 100.0));
        // With no room, each end not given goes a power of 10 further.
        assert_eq!(
            log_domain(Some((100.0, 100.0)), (None, None)),
            (10.0, 1000.0)
        );
        assert_eq!(log_domain(None, (Some(100.0), None)), (100.0, 1000.0));
        assert_eq!(log_domain(None, (None, Some(1e-5))), (1e-6, 1e-5));
        assert_eq!(log_domain(None, (None, None)), (1.0, 10.0));
        // And stays inside the floats above 0.
        let (low, high) = log_domain(Some((f64::from_bits(1), f64::MAX)), (None, None));
        assert_eq!((low, high), (f64::from_bits(1), f64::MAX));
        let (low, high) = log_domain(Some((1e308, 1e308)), (None, None));
        assert_eq!((low, high), (1e307, f64::MAX));
    }

    #[test]
    fn log_ticks_fall_on_powers_of_10_or_between_them_when_few_fit() {
        let values = |ticks: Vec<(f64, f64)>| ticks.into_iter().map(|t| t.0).collect::<Vec<_>>();
        assert_eq!(values(log_ticks(1.0, 1e4, 8)), [1.0, 10.0, 100.0, 1e3, 1e4]);
        // Thinned to every other power, keeping the most.
        assert_eq!(values(log_ticks(1.0, 1e6, 5)), [1.0, 100.0, 1e4, 1e6]);
        assert_eq!(values(log_ticks(10.0, 1e6, 3)), [100.0, 1e4, 1e6]);
        // Under 100 times: 2 and 5 times each power too.
        assert_eq!(
            log_ticks(10.0, 100.0, 5),
            [(10.0, 10.0), (20.0, 10.0), (50.0, 10.0), (100.0, 100.0)]
        );
        assert_eq!(values(log_ticks(1.0, 50.0, 3)), [1.0, 10.0]);
        // Fewer than two of those: round values, as on a linear axis.
        let narrow = log_ticks(1.1, 1.5, 5);
        assert_eq!(narrow.len(), 5);
        assert!(narrow.iter().all(|&(_, step)| (step - 0.1).abs() < 1e-12));
        assert_eq!(values(log_ticks(3.0, 30.0, 5)), [5.0, 10.0, 20.0]);
        // At least two, even where the step the count gives has fewer.
        assert_eq!(values(log_ticks(21.0, 49.0, 2)), [30.0, 40.0]);
        let narrow = values(log_ticks(1.01, 1.45, 2));
        assert_eq!(narrow.len(), 2);
        assert!((narrow[0] - 1.2).abs() < 1e-9 && (narrow[1] - 1.4).abs() < 1e-9);
        // Thinned where the log scale brings them together.
        assert_eq!(values(log_ticks(5.1, 14.9, 2)), [6.0, 12.0]);
        // Even where the range is too narrow for log10 to tell its ends
        // apart.
        let (low, high): (f64, f64) = (1_000_999_000.999_001, 1_000_999_000.999_001_7);
        assert_eq!(low.log10(), high.log10());
        assert_eq!(log_ticks(low, high, 2).len(), 2);
    }

    #[test]
    fn log_labels_are_in_the_largest_unit_each_tick_is_a_whole_number_of() {
        let durations = [
            Unit::Seconds,
            Unit::Milliseconds,
            Unit::Microseconds,
            Unit::Nanoseconds,
        ];
        let ticks: Vec<(f64, f64)> = [1e4, 1e5, 1e6, 1e9, 1e12].map(|v| (v, v)).to_vec();
        assert_eq!(
            log_labels(&ticks, &durations, 100.0, 12.0),
            ["10µs", "100µs", "1ms", "1s", "1,000s"]
        );
        let sizes = [Unit::Megabytes, Unit::Kilobytes, Unit::Bytes];
        assert_eq!(
            log_labels(&[(1e4, 1e3), (2e4, 1e4), (1e6, 1e6)], &sizes, 100.0, 12.0),
            ["10kB", "20kB", "1MB"]
        );
        // Plain numbers get the decimals they need.
        assert_eq!(
            log_labels(&[(0.01, 0.01), (1.0, 1.0), (1e3, 1e3)], &[], 100.0, 12.0),
            ["0.01", "1", "1,000"]
        );
        // A step under a nanosecond stays in nanoseconds.
        assert_eq!(
            log_labels(&[(0.5, 0.1)], &durations, 100.0, 12.0),
            ["0.5ns"]
        );
        // Too wide for the room: all in scientific notation.
        assert_eq!(
            log_labels(&[(1.0, 1.0), (1e20, 1e20)], &[], 60.0, 12.0),
            ["1e0", "1e20"]
        );
    }

    #[test]
    fn log_axes_reach_the_smallest_and_largest_floats() {
        let labels = |values: (f64, f64)| {
            let (low, high) = log_domain(Some(values), (None, None));
            let ticks = log_ticks(low, high, 5);
            assert!(
                ticks.iter().all(|t| t.0.is_finite() && t.1 > 0.0),
                "{ticks:?}"
            );
            log_labels(&ticks, &[], 60.0, 12.0)
        };
        assert_eq!(labels((5e-324, 5e-324)), ["5e−324", "1e−323"]);
        assert_eq!(labels((1.1e308, 1.1e308)).len(), 4);
        assert_eq!(labels((1.0, 1.1e308))[0], "1e0");
    }

    #[test]
    fn a_log_scale_maps_values_too_close_for_their_logarithms_to_differ() {
        let x = Scale {
            domain: (1e15, 1e15 + 2.0),
            range: (0.0, 100.0),
            log: true,
        };
        let mapped = [1e15, 1e15 + 1.0, 1e15 + 2.0].map(|v| x.map(v));
        assert_eq!((mapped[0], mapped[2]), (0.0, 100.0));
        assert!((mapped[1] - 50.0).abs() < 1e-9, "{mapped:?}");
    }
}
