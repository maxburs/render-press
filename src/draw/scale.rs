//! Axis scales: round-number ticks for numbers, and ticks on calendar
//! boundaries for times.

use chrono::{DateTime, Datelike, NaiveDate};

use super::font;

/// Maps values from a domain onto pixels.
#[derive(Debug, Clone, Copy)]
pub(super) struct Linear {
    pub(super) domain: (f64, f64),
    pub(super) range: (f64, f64),
}

impl Linear {
    pub(super) fn map(&self, v: f64) -> f64 {
        let (d0, d1) = self.domain;
        let (r0, r1) = self.range;
        if d1 == d0 {
            (r0 + r1) / 2.0
        } else {
            r0 + (v - d0) / (d1 - d0) * (r1 - r0)
        }
    }
}

/// As many ticks along `x` as fit without their labels at `size` touching,
/// starting from enough for labels about `sample` wide. `make` gives about
/// `count` ticks.
pub(super) fn fit_ticks(
    x: &Linear,
    sample: f64,
    size: f64,
    make: impl Fn(usize) -> Vec<(f64, String)>,
) -> Vec<(f64, String)> {
    let length = (x.range.1 - x.range.0).abs();
    let mut count = ((length / (sample + 40.0)) as usize).max(2);
    loop {
        let ticks = make(count);
        let fits = ticks.windows(2).all(|w| {
            let room = x.map(w[1].0) - x.map(w[0].0);
            room >= (font::width(&w[0].1, size) + font::width(&w[1].1, size)) / 2.0 + 12.0
        });
        if fits || count <= 2 {
            return ticks;
        }
        count -= 1;
    }
}

/// The round step, 1, 2 or 5 times a power of ten, that cuts `span` into at
/// most `count` parts.
pub(super) fn nice_step(span: f64, count: usize) -> f64 {
    let raw = span / count.max(1) as f64;
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|step| *step >= raw * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

/// A y domain from zero to past the values, widened to whole steps, and
/// its step.
pub(super) fn y_domain(low: f64, high: f64, count: usize) -> (f64, f64, f64) {
    let (low, high) = (low.min(0.0), high.max(0.0));
    if low == high {
        return (0.0, 1.0, nice_step(1.0, count));
    }
    let step = nice_step(high - low, count);
    (
        (low / step + 1e-9).floor() * step,
        (high / step - 1e-9).ceil() * step,
        step,
    )
}

/// The multiples of `step` from `low` to `high`.
pub(super) fn number_ticks(low: f64, high: f64, step: f64) -> Vec<f64> {
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    (first..=last).map(|k| k as f64 * step).collect()
}

/// A number with thousands separators and as many decimals as `step` needs.
pub(super) fn format_number(v: f64, step: f64) -> String {
    let decimals = if step >= 1.0 {
        0
    } else {
        (-step.log10() - 1e-9).ceil() as usize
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

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

#[derive(Debug, Clone, Copy)]
enum Every {
    /// Every `0` milliseconds, from `1` past 1970.
    Fixed(i64, i64),
    Months(i32),
    Years(i32),
}

impl Every {
    fn approx_ms(self) -> f64 {
        match self {
            Every::Fixed(ms, _) => ms as f64,
            Every::Months(n) => f64::from(n) * 30.44 * DAY as f64,
            Every::Years(n) => f64::from(n) * 365.25 * DAY as f64,
        }
    }
}

/// The tick spacings that suit each label format, finest first.
fn spacings(format: &str) -> Vec<Every> {
    let fixed = |units: &[i64], size: i64| -> Vec<Every> {
        units.iter().map(|&n| Every::Fixed(n * size, 0)).collect()
    };
    // 1970-01-01 was a Thursday; weeks start on Monday.
    let week = Every::Fixed(7 * DAY, 4 * DAY);
    let months = [1, 2, 3, 6].map(Every::Months);
    let years = [1, 2, 5, 10, 20, 50, 100].map(Every::Years);
    match format {
        "%H:%M:%S" => [
            fixed(&[1, 2, 5, 10, 15, 30], SECOND),
            fixed(&[1, 2, 5], MINUTE),
        ]
        .concat(),
        "%H:%M" => [
            fixed(&[1, 2, 5, 10, 15, 30], MINUTE),
            fixed(&[1, 2, 3, 6, 12], HOUR),
            fixed(&[1], DAY),
        ]
        .concat(),
        "%b %d" => [fixed(&[1, 2], DAY), vec![week], months.to_vec()].concat(),
        _ => [months.to_vec(), years.to_vec()].concat(),
    }
}

/// Ticks at calendar boundaries between two times in milliseconds, about
/// `count` of them if the format allows, labeled with `format`.
pub(super) fn time_ticks(low: f64, high: f64, format: &str, count: usize) -> Vec<(f64, String)> {
    let off_by = |every: &Every| {
        let ticks = (high - low) / every.approx_ms();
        (ticks.max(0.5) / count.max(1) as f64).ln().abs()
    };
    let every = spacings(format)
        .into_iter()
        .min_by(|a, b| off_by(a).total_cmp(&off_by(b)))
        .expect("every format has spacings");
    tick_times(low as i64, high as i64, every)
        .into_iter()
        .map(|t| (t as f64, time_label(t, format)))
        .collect()
}

fn tick_times(low: i64, high: i64, every: Every) -> Vec<i64> {
    match every {
        Every::Fixed(step, offset) => {
            let first = (low - offset).div_euclid(step) * step + offset;
            let first = if first < low { first + step } else { first };
            (0..)
                .map(|k| first + k * step)
                .take_while(|t| *t <= high)
                .collect()
        }
        Every::Months(n) | Every::Years(n) => {
            let n = if let Every::Years(_) = every {
                n * 12
            } else {
                n
            };
            let Some(start) = DateTime::from_timestamp_millis(low) else {
                return Vec::new();
            };
            let mut month = start.year() * 12 + start.month0() as i32;
            month = month.div_euclid(n) * n;
            let month_start = |month: i32| {
                NaiveDate::from_ymd_opt(month.div_euclid(12), month.rem_euclid(12) as u32 + 1, 1)
                    .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
            };
            let mut out = Vec::new();
            while let Some(t) = month_start(month) {
                if t > high {
                    break;
                }
                if t >= low {
                    out.push(t);
                }
                month += n;
            }
            out
        }
    }
}

pub(super) fn time_label(ms: i64, format: &str) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|t| t.naive_utc().format(format).to_string())
        .unwrap_or_default()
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
    fn y_domains_start_at_zero_and_end_on_a_step() {
        assert_eq!(y_domain(1200.0, 15_300.0, 5), (0.0, 20_000.0, 5000.0));
        assert_eq!(y_domain(-3.0, 7.0, 5), (-4.0, 8.0, 2.0));
        assert_eq!(y_domain(0.0, 0.0, 5), (0.0, 1.0, 0.2));
    }

    #[test]
    fn time_ticks_fall_on_calendar_boundaries() {
        let ms = |s: &str| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis() as f64
        };
        let weeks = time_ticks(ms("2026-10-01"), ms("2026-12-29"), "%b %d", 14);
        let labels: Vec<&str> = weeks.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(labels[..3], ["Oct 05", "Oct 12", "Oct 19"]);

        let years = time_ticks(ms("2019-05-01"), ms("2026-02-01"), "%Y-%m", 3);
        let labels: Vec<&str> = years.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(labels, ["2020-01", "2022-01", "2024-01", "2026-01"]);
    }
}
