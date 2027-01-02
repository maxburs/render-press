//! How a chart shows its times, and whether they're evenly spaced.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::Zone;

pub(crate) const DAY_MS: f64 = 86_400_000.0;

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

    /// The zone `times` are shown in, for `--explain`. Dates written with no
    /// zone have none.
    pub(crate) fn zone_name(&self, mut times: impl Iterator<Item = f64>) -> Option<String> {
        match self {
            Calendar::Zone(zone) => Some(zone.name().to_owned()),
            Calendar::Undated(undated) => {
                let offset = undated.offset_name();
                let offset = offset.as_deref().unwrap_or("none");
                Some(format!("{offset}, shown as written with no date"))
            }
            Calendar::Written => {
                let dates = times.all(|t| self.starts_day(t));
                (!dates).then(|| "none, shown as written".to_owned())
            }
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

/// The step of a regular grid that sorted, distinct times lie on, if they
/// do: the most common step among the first 501, spanning no more than 1.25
/// steps per time, with under a fifth of the grid missing.
pub(crate) fn grid_step(times: &[i64]) -> Option<i64> {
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
