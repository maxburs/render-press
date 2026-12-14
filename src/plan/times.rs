//! How a time axis is labeled, for every chart kind with one.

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
