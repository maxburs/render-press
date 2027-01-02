//! Axes of durations: the unit they're labeled in, and the duration they
//! count from.

use serde::{Deserialize, Serialize};

use super::units::Unit;

/// How many times as far from 0 as it's long an axis of durations is before
/// it counts from its lowest value. This is a judgment: clocks that count
/// from when a computer started fall on both sides of it.
const FAR: f64 = 100.0;

/// What an axis of durations counts, as a plan keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct Counting {
    /// The unit of the tick labels.
    pub(crate) unit: Unit,
    /// The duration that ticks count from, in the same unit as the plan's
    /// other values, or `None` for 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<f64>,
}

impl Counting {
    /// The axis from `low` to `high` in nanoseconds, with `from` in
    /// nanoseconds too.
    ///
    /// Far from 0, every tick would repeat where the axis starts, as in
    /// 2h 15m 34.299s and 2h 15m 34.300s, so they count from there instead.
    pub(crate) fn over(low: f64, high: f64) -> Counting {
        let length = high - low;
        let far = length > 0.0 && low.abs() > FAR * length;
        let largest = if far {
            length
        } else {
            low.abs().max(high.abs())
        };
        Counting {
            unit: Unit::for_duration(largest),
            from: far.then_some(low),
        }
    }

    /// The duration it counts from, if it isn't 0: `2h 15m 34.299s`. `from`
    /// and `step`, the space between ticks, are in units of `size`
    /// nanoseconds.
    pub(crate) fn origin(self, step: f64, size: f64) -> Option<String> {
        self.from.map(|from| written(from * size, step * size))
    }

    /// An axis's title with its unit, and the duration it counts from as
    /// precisely as its ticks: `ts (ms from 2h 15m 34.299s)`. That stays when
    /// there's no other title.
    pub(crate) fn title(self, title: Option<&str>, step: f64, size: f64) -> String {
        let unit = self.unit.name();
        match (title, self.origin(step, size)) {
            (Some(title), None) => format!("{title} ({unit})"),
            (Some(title), Some(from)) => format!("{title} ({unit} from {from})"),
            (None, Some(from)) => format!("{unit} from {from}"),
            (None, None) => String::new(),
        }
    }
}

/// A duration in nanoseconds as people write one, `2h 15m 34.299s` or
/// `250.3ms`, rounded to what ticks `step` nanoseconds apart can tell apart.
fn written(nanos: f64, step: f64) -> String {
    const SECOND: i128 = 1_000_000_000;
    const UNITS: [(&str, i128); 4] = [
        ("d", 86_400 * SECOND),
        ("h", 3600 * SECOND),
        ("m", 60 * SECOND),
        ("s", SECOND),
    ];
    // Too long to count in nanoseconds.
    let days = nanos / UNITS[0].1 as f64;
    if days.abs() >= 1e15 {
        return format!("{days:e}d");
    }
    let digit = match step {
        ..1.0 => 1,
        // The place of the step's first digit, so 10ms for a step of 20ms.
        ..60e9 => 10i128.pow((step.log10() + 1e-9) as u32),
        _ => {
            let fits = |(_, size): &&(&str, i128)| *size as f64 <= step;
            UNITS.iter().find(fits).map_or(SECOND, |(_, size)| *size)
        }
    };
    let total = (nanos.abs() / digit as f64).round() as i128 * digit;
    let sign = if nanos < 0.0 && total > 0 { "−" } else { "" };
    if total < SECOND {
        let unit = Unit::for_duration(total as f64);
        return format!("{sign}{}{}", total as f64 / unit.size(), unit.name());
    }
    let mut rest = total;
    let mut parts = Vec::new();
    for (name, size) in UNITS {
        let count = rest / size;
        rest %= size;
        let fraction = if size == SECOND { rest } else { 0 };
        if fraction > 0 {
            let digits = format!("{fraction:09}");
            parts.push(format!("{count}.{}{name}", digits.trim_end_matches('0')));
        } else if count > 0 {
            parts.push(format!("{count}{name}"));
        }
    }
    format!("{sign}{}", parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::{Counting, written};

    const MS: f64 = 1e6;
    const S: f64 = 1e9;
    const H: f64 = 3600e9;

    #[test]
    fn an_axis_counts_from_its_lowest_value_past_100_times_its_length() {
        let from = |low: f64, high: f64| {
            let axis = Counting::over(low, high);
            (axis.from, axis.unit.name())
        };
        assert_eq!(from(100.0 * S, 101.0 * S), (None, "s"));
        assert_eq!(from(100.1 * S, 101.1 * S), (Some(100.1 * S), "s"));
        assert_eq!(from(2.0 * H, 2.0 * H + 6.0 * MS), (Some(2.0 * H), "ms"));
        assert_eq!(from(-2.0 * H, 6.0 * MS - 2.0 * H), (Some(-2.0 * H), "ms"));
        assert_eq!(from(-3.0 * S, 1.0 * S), (None, "s"));
        // All the same.
        assert_eq!(from(2.0 * H, 2.0 * H), (None, "h"));
    }

    #[test]
    fn titles_give_what_ticks_count_from() {
        let boot = 2.0 * 3600e3 + 15.0 * 60e3 + 34_299.0;
        let axis = Counting::over(boot * MS, (boot + 6.0) * MS);
        let axis = Counting {
            from: axis.from.map(|from| from / MS),
            ..axis
        };
        let title = |title| axis.title(title, 1.0, MS);
        assert_eq!(title(Some("ts")), "ts (ms from 2h 15m 34.299s)");
        assert_eq!(title(None), "ms from 2h 15m 34.299s");
        let axis = Counting::over(0.0, 5.0 * S);
        assert_eq!(axis.title(Some("ts"), 1.0, S), "ts (s)");
        assert_eq!(axis.title(None, 1.0, S), "");
    }

    #[test]
    fn durations_are_as_precise_as_the_ticks() {
        let nanos = 2.0 * H + 15.0 * 60.0 * S + 34.299_456 * S;
        for (step, text) in [
            (0.5, "2h 15m 34.299456s"),
            (MS, "2h 15m 34.299s"),
            (5.0 * MS, "2h 15m 34.299s"),
            (20.0 * MS, "2h 15m 34.3s"),
            (S, "2h 15m 34s"),
            (20.0 * S, "2h 15m 30s"),
            (120.0 * S, "2h 16m"),
            (H, "2h"),
        ] {
            assert_eq!(written(nanos, step), text, "{step}");
        }
        for (nanos, text) in [
            (250.3 * MS, "250.3ms"),
            (-1500.0, "−1.5µs"),
            (90_000.0 * S, "1d 1h"),
            (3600.5 * S, "1h 0.5s"),
            (999.999_6 * MS, "999.9996ms"),
        ] {
            assert_eq!(written(nanos, 1.0), text);
        }
        // Rounded up to the next unit.
        assert_eq!(written(999.999_6 * MS, 1e3), "1s");
        assert_eq!(written(59.999_9 * S, MS), "1m");
        // Past what a count of nanoseconds holds.
        assert_eq!(written(864e38, MS), "1e27d");
    }
}
