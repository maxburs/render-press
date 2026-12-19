//! How a time axis is labeled, for every chart kind with one.

use super::Zone;

pub(crate) const DAY_MS: f64 = 86_400_000.0;

/// One label format for the whole time axis, from its span. Spans under 5
/// minutes show seconds, so their ticks don't all read the same minute.
/// Dates without a time of day never get a clock format.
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
