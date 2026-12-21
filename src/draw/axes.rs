//! Axis scales: round-number ticks for numbers, and ticks on calendar
//! boundaries for times.

use jiff::civil::{Date, Weekday};
use jiff::tz::AmbiguousOffset;

use crate::kit::scene::font;
use crate::plan::Zone;

/// Maps values from a domain onto pixels.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Linear {
    pub(crate) domain: (f64, f64),
    pub(crate) range: (f64, f64),
}

impl Linear {
    pub(crate) fn map(&self, v: f64) -> f64 {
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
pub(crate) fn fit_ticks(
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
pub(crate) fn nice_step(span: f64, count: usize) -> f64 {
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
pub(crate) fn y_domain(low: f64, high: f64, count: usize) -> (f64, f64, f64) {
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
pub(crate) fn number_ticks(low: f64, high: f64, step: f64) -> Vec<f64> {
    let first = (low / step - 1e-9).ceil() as i64;
    let last = (high / step + 1e-9).floor() as i64;
    (first..=last).map(|k| k as f64 * step).collect()
}

/// A number with thousands separators and as many decimals as `step` needs.
pub(crate) fn format_number(v: f64, step: f64) -> String {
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
/// `format`.
pub(crate) fn time_ticks(
    low: f64,
    high: f64,
    format: &str,
    count: usize,
    zone: &Zone,
) -> Vec<(f64, String)> {
    let off_by = |every: &Every| {
        let ticks = (high - low) / every.approx_ms();
        (ticks.max(0.5) / count.max(1) as f64).ln().abs()
    };
    let every = spacings(format)
        .into_iter()
        .min_by(|a, b| off_by(a).total_cmp(&off_by(b)))
        .expect("every format has spacings");
    tick_times(low as i64, high as i64, every, zone)
        .into_iter()
        .map(|t| (t as f64, zone.label(t, format)))
        .collect()
}

/// A time axis title with the zone its times are shown in, as in
/// `started_at (PDT/PST)`, or as it is for times shown as written.
pub(crate) fn time_title(title: &str, zone: Option<&Zone>, low: f64, high: f64) -> String {
    match zone {
        Some(zone) => format!("{title} ({})", zone.abbreviations(low, high)),
        None => title.to_owned(),
    }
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
    fn y_domains_start_at_zero_and_end_on_a_step() {
        assert_eq!(y_domain(1200.0, 15_300.0, 5), (0.0, 20_000.0, 5000.0));
        assert_eq!(y_domain(-3.0, 7.0, 5), (-4.0, 8.0, 2.0));
        assert_eq!(y_domain(0.0, 0.0, 5), (0.0, 1.0, 0.2));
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
}
