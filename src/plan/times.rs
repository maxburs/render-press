//! How a chart shows its times, and whether they're evenly spaced.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

use jiff::SignedDuration;
use jiff::civil::{Date, date};
use serde::{Deserialize, Serialize};

use super::Zone;

pub(crate) const DAY_MS: f64 = 86_400_000.0;
pub(crate) const DAY_US: i64 = DAY_MS as i64 * 1000;

static UTC: LazyLock<Zone> = LazyLock::new(Zone::utc);

/// How a chart shows its times: in a zone, or as they're written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(untagged, expecting = "expected a known time zone's name")]
pub(crate) enum Calendar {
    /// Instants, shown as local times in a zone.
    Zone(Zone),
    /// Times of day with no date, counted from 1970-01-01, which is never
    /// shown. Later days are later times: a job that starts at 23:50 and
    /// takes 20 minutes ends at 00:10.
    Undated(Undated),
    /// Dates and times with no offset.
    #[default]
    Written,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Undated {
    /// The offset from UTC every time is written with, in seconds, if they
    /// have one.
    pub(crate) offset: Option<i32>,
}

impl Undated {
    /// `UTC`, `UTC-03` or `UTC+05:30`.
    fn offset_name(&self) -> Option<String> {
        let offset = jiff::tz::Offset::from_seconds(self.offset?).ok()?;
        Some(if offset.is_zero() {
            "UTC".to_owned()
        } else {
            format!("UTC{offset}")
        })
    }
}

impl Calendar {
    /// The zone its days and hours are in: UTC for times as written, which
    /// are counted as if they were in it.
    pub(crate) fn zone(&self) -> &Zone {
        match self {
            Calendar::Zone(zone) => zone,
            Calendar::Undated(_) | Calendar::Written => &UTC,
        }
    }

    /// Whether times have dates to show.
    pub(crate) fn has_dates(&self) -> bool {
        !matches!(self, Calendar::Undated(_))
    }

    /// Whether a time in milliseconds is the start of a day, and so reads as
    /// a date. A time with no date never does.
    pub(crate) fn starts_day(&self, ms: f64) -> bool {
        self.has_dates() && self.zone().starts_day(ms)
    }

    /// How wide an axis is around a lone time: a day, or an hour where a day
    /// would start and end at one time of day.
    pub(crate) fn around_one(&self) -> f64 {
        if self.has_dates() {
            DAY_MS
        } else {
            3_600_000.0
        }
    }

    /// One label format for the whole time axis, from its span. Spans under
    /// 5 minutes show seconds, so their ticks don't all read the same minute.
    /// Dates without a time of day never get a clock format, and times with
    /// no date always do. Where dated times cross midnight on a clock format,
    /// the first tick of each day shows its date.
    pub(crate) fn format(&self, span_ms: f64, dates_only: bool) -> &'static str {
        if self.has_dates() && span_ms > 730.0 * DAY_MS {
            "%Y-%m"
        } else if self.has_dates() && (span_ms > 2.0 * DAY_MS || dates_only) {
            "%b %d"
        } else if span_ms >= 300_000.0 {
            "%H:%M"
        } else {
            "%H:%M:%S"
        }
    }

    /// A time in microseconds, for a message or a category: `2026-12-20
    /// 04:00`, with seconds only if it has them, `2026-12-20` at midnight, or
    /// `04:00` if it has no date.
    pub(crate) fn text(&self, micros: i64) -> String {
        if !self.has_dates() {
            let text = self.zone().label_microseconds(micros, "%H:%M:%S%.f");
            return text.strip_suffix(":00").unwrap_or(&text).to_owned();
        }
        let format = "%Y-%m-%d %H:%M:%S%.f";
        let text = self.zone().label_microseconds(micros, format);
        let minutes = text.strip_suffix(":00").unwrap_or(&text);
        minutes.strip_suffix(" 00:00").unwrap_or(minutes).to_owned()
    }

    /// A time axis's title with the zone or offset its times are in, if they
    /// have one: `started_at (PDT/PST)` between two times in milliseconds
    /// either side of a clock change, or `time (UTC+01)`.
    pub(crate) fn title(&self, title: &str, low: f64, high: f64) -> String {
        let zone = match self {
            Calendar::Zone(zone) => Some(zone.abbreviations(low, high)),
            Calendar::Undated(undated) => undated.offset_name(),
            Calendar::Written => None,
        };
        zone.map_or_else(|| title.to_owned(), |zone| format!("{title} ({zone})"))
    }

    /// How `--explain` names the zone times are shown in.
    pub(crate) fn zone_name(&self) -> Cow<'_, str> {
        match self {
            Calendar::Zone(zone) => zone.name().into(),
            Calendar::Undated(undated) => match undated.offset_name() {
                Some(offset) => format!("{offset}, shown as written with no date").into(),
                None => "none, shown as written with no date".into(),
            },
            Calendar::Written => "none, shown as written".into(),
        }
    }

    /// A warning when the local zone wasn't found, so times are shown in UTC.
    pub(crate) fn zone_warning(&self) -> Option<String> {
        self.zone().fallback().map(str::to_owned)
    }

    /// A warning for times without an offset read as local times:
    /// `end has 3 values with no offset, read as America/Los_Angeles time`.
    pub(crate) fn local_warning(&self, column: &str, count: usize) -> Option<String> {
        let Calendar::Zone(zone) = self else {
            return None;
        };
        let values = if count == 1 { "value" } else { "values" };
        (count > 0).then(|| {
            format!(
                "{column} has {count} {values} with no offset, read as {} time",
                zone.name()
            )
        })
    }
}

/// What a grid's step is measured in. Months and years differ in length, so
/// they're counted on a calendar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum StepUnit {
    Microseconds,
    Months,
}

/// The regular grid that evenly spaced times lie on, with some of it missing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Grid<'a> {
    pub(crate) step: i64,
    pub(crate) unit: StepUnit,
    /// The zone whose local times are evenly spaced, if those in UTC aren't.
    pub(crate) local: Option<&'a Zone>,
}

impl<'a> Grid<'a> {
    /// The grid that sorted, distinct times in microseconds lie on, in UTC or
    /// else in local time, where days and months stay even across a daylight
    /// saving change.
    pub(crate) fn of(times: &[i64], zone: &'a Zone) -> Option<Grid<'a>> {
        let found = |times: &[i64], local: Option<&'a Zone>| {
            // Months come first, as four years can each be 365 days long.
            let months = months(times).and_then(|months| grid_step(&months));
            let (step, unit) = match months {
                Some(step) => (step, StepUnit::Months),
                None => (grid_step(times)?, StepUnit::Microseconds),
            };
            Some(Grid { step, unit, local })
        };
        found(times, None).or_else(|| {
            let mut wall: Vec<i64> = times.iter().map(|&t| zone.wall(t)).collect();
            wall.sort_unstable();
            wall.dedup();
            found(&wall, Some(zone))
        })
    }

    /// A time in microseconds as a position in the grid's unit, where its
    /// steps are even.
    pub(crate) fn place(&self, micros: i64) -> i64 {
        let micros = self.local.map_or(micros, |zone| zone.wall(micros));
        match self.unit {
            StepUnit::Microseconds => micros,
            StepUnit::Months => month(day(micros)),
        }
    }
}

/// The date of a time in microseconds, as if in UTC.
fn day(micros: i64) -> Date {
    date(1970, 1, 1).saturating_add(SignedDuration::from_hours(24 * micros.div_euclid(DAY_US)))
}

/// A date's month, counted from the start of year 0.
fn month(day: Date) -> i64 {
    i64::from(day.year()) * 12 + i64::from(day.month()) - 1
}

/// The months of sorted times, if all of them are at one time of day on one
/// day of the month, or on the last day of a month too short to have it, as
/// 01-31, 02-28 and 03-31 are.
fn months(times: &[i64]) -> Option<Vec<i64>> {
    // No month is shorter than 28 days. Most times are closer, so this is
    // quick for them.
    if times.windows(2).any(|w| w[1] - w[0] < 28 * DAY_US) {
        return None;
    }
    let days: Vec<Date> = times.iter().map(|&t| day(t)).collect();
    let (clock, last) = (
        times.first()?.rem_euclid(DAY_US),
        days.iter().map(|d| d.day()).max()?,
    );
    let same = times.iter().all(|t| t.rem_euclid(DAY_US) == clock)
        && (days.iter()).all(|d| d.day() == last.min(d.days_in_month()));
    same.then(|| days.into_iter().map(month).collect())
}

/// The step of a regular grid that sorted, distinct times or months lie on,
/// if they do: the most common step among the first 501, spanning no more
/// than 1.25 steps per time, with at most a fifth of the grid missing.
fn grid_step(times: &[i64]) -> Option<i64> {
    if times.len() < 4 {
        return None;
    }
    let mut counts: HashMap<i64, (usize, usize)> = HashMap::new();
    for (i, w) in times[..times.len().min(501)].windows(2).enumerate() {
        counts.entry(w[1] - w[0]).or_insert((0, i)).0 += 1;
    }
    // Ties go to the step seen first latest, as the prototype's sort did.
    let (&step, _) = counts.iter().max_by_key(|(_, v)| **v)?;
    let span = times[times.len() - 1] - times[0];
    if span as f64 / step as f64 > times.len() as f64 * 1.25 {
        return None;
    }
    if times.iter().any(|t| (t - times[0]) % step != 0) {
        return None;
    }
    let grid = span / step + 1;
    let missing = grid - times.len() as i64;
    (missing as f64 <= grid as f64 / 5.0).then_some(step)
}
