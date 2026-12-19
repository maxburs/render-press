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
