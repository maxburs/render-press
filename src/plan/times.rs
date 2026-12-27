//! How a time axis is labeled, for every chart kind with one, and whether
//! times are evenly spaced.

use std::collections::HashMap;

use super::Zone;

pub(crate) const DAY_MS: f64 = 86_400_000.0;

/// One label format for the whole time axis, from its span. Spans under 5
/// minutes show seconds, so their ticks don't all read the same minute.
/// Dates without a time of day never get a clock format. Where an axis with a
/// clock format crosses midnight, the first tick of each day shows its date.
pub(crate) fn time_format(span_ms: f64, dates_only: bool) -> &'static str {
    if span_ms > 730.0 * DAY_MS {
        "%Y-%m"
    } else if span_ms > 2.0 * DAY_MS || dates_only {
        "%b %d"
    } else if span_ms >= 300_000.0 {
        "%H:%M"
    } else {
        "%H:%M:%S"
    }
}

/// An instant in milliseconds as a local time in `zone`, for a message:
/// `2026-12-20 04:00`, with seconds only if it has them, or `2026-12-20` at
/// midnight.
pub(crate) fn time_text(ms: i64, zone: &Zone) -> String {
    let text = zone.label(ms, "%Y-%m-%d %H:%M:%S%.f");
    time_text_tail(text)
}

/// An instant in microseconds as a local time in `zone`, for a category.
pub(crate) fn time_text_microseconds(micros: i64, zone: &Zone) -> String {
    let text = zone.label_microseconds(micros, "%Y-%m-%d %H:%M:%S%.f");
    time_text_tail(text)
}

fn time_text_tail(text: String) -> String {
    let minutes = text.strip_suffix(":00").unwrap_or(&text);
    minutes.strip_suffix(" 00:00").unwrap_or(minutes).to_owned()
}

/// How `--explain` names the zone times are shown in.
pub(crate) fn zone_name(zone: Option<&Zone>) -> &str {
    zone.map_or("none, shown as written", Zone::name)
}

/// A warning when the local zone wasn't found, so times are shown in UTC.
pub(crate) fn zone_warning(zone: Option<&Zone>) -> Option<String> {
    zone.and_then(Zone::fallback).map(str::to_owned)
}

/// A warning for times without an offset read as local times:
/// `end has 3 values with no offset, read as America/Los_Angeles time`.
pub(crate) fn local_warning(column: &str, count: usize, zone: Option<&Zone>) -> Option<String> {
    let zone = zone.filter(|_| count > 0)?;
    let values = if count == 1 { "value" } else { "values" };
    Some(format!(
        "{column} has {count} {values} with no offset, read as {} time",
        zone.name()
    ))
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
