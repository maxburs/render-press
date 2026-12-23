//! Units for durations and file sizes, chosen from the largest value so tick
//! labels stay short.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::types::{Decimal, Kind, parse_number};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Unit {
    #[serde(rename = "%")]
    Percent,
    #[serde(rename = "ns")]
    Nanoseconds,
    #[serde(rename = "µs")]
    Microseconds,
    #[serde(rename = "ms")]
    Milliseconds,
    #[serde(rename = "s")]
    Seconds,
    #[serde(rename = "min")]
    Minutes,
    #[serde(rename = "h")]
    Hours,
    #[serde(rename = "day")]
    Days,
    #[serde(rename = "B")]
    Bytes,
    #[serde(rename = "kB")]
    Kilobytes,
    #[serde(rename = "MB")]
    Megabytes,
    #[serde(rename = "GB")]
    Gigabytes,
    #[serde(rename = "TB")]
    Terabytes,
    #[serde(rename = "PB")]
    Petabytes,
}

impl Unit {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Unit::Percent => "%",
            Unit::Nanoseconds => "ns",
            Unit::Microseconds => "µs",
            Unit::Milliseconds => "ms",
            Unit::Seconds => "s",
            Unit::Minutes => "min",
            Unit::Hours => "h",
            Unit::Days => "day",
            Unit::Bytes => "B",
            Unit::Kilobytes => "kB",
            Unit::Megabytes => "MB",
            Unit::Gigabytes => "GB",
            Unit::Terabytes => "TB",
            Unit::Petabytes => "PB",
        }
    }

    /// Nanoseconds or bytes in one of this unit.
    pub(crate) fn size(self) -> f64 {
        match self {
            Unit::Percent => 1.0,
            Unit::Nanoseconds => 1.0,
            Unit::Microseconds => 1e3,
            Unit::Milliseconds => 1e6,
            Unit::Seconds => 1e9,
            Unit::Minutes => 60e9,
            Unit::Hours => 3600e9,
            Unit::Days => 86_400e9,
            Unit::Bytes => 1.0,
            Unit::Kilobytes => 1e3,
            Unit::Megabytes => 1e6,
            Unit::Gigabytes => 1e9,
            Unit::Terabytes => 1e12,
            Unit::Petabytes => 1e15,
        }
    }

    /// The unit for durations whose largest is `nanos`: the largest one it
    /// reaches, except that seconds go up to 2 minutes, minutes to 2 hours
    /// and hours to 2 days. All zeros are in ms.
    pub(crate) fn for_duration(nanos: f64) -> Unit {
        match nanos {
            0.0 => Unit::Milliseconds,
            ..1e3 => Unit::Nanoseconds,
            ..1e6 => Unit::Microseconds,
            ..1e9 => Unit::Milliseconds,
            ..120e9 => Unit::Seconds,
            ..7200e9 => Unit::Minutes,
            ..172_800e9 => Unit::Hours,
            _ => Unit::Days,
        }
    }

    /// The largest decimal unit, as Nushell shows file sizes, that the
    /// largest size `bytes` reaches.
    pub(crate) fn for_filesize(bytes: f64) -> Unit {
        [
            Unit::Petabytes,
            Unit::Terabytes,
            Unit::Gigabytes,
            Unit::Megabytes,
            Unit::Kilobytes,
        ]
        .into_iter()
        .find(|u| bytes >= u.size())
        .unwrap_or(Unit::Bytes)
    }

    /// The units values of a kind are written in, largest first.
    pub(crate) const DURATIONS: [Unit; 7] = [
        Unit::Days,
        Unit::Hours,
        Unit::Minutes,
        Unit::Seconds,
        Unit::Milliseconds,
        Unit::Microseconds,
        Unit::Nanoseconds,
    ];
    pub(crate) const FILESIZES: [Unit; 6] = [
        Unit::Petabytes,
        Unit::Terabytes,
        Unit::Gigabytes,
        Unit::Megabytes,
        Unit::Kilobytes,
        Unit::Bytes,
    ];

    /// The units a log axis's tick labels take, largest first: those that
    /// powers of 10 of nanoseconds or bytes are whole numbers of.
    pub(crate) const LOG_DURATIONS: [Unit; 4] = [
        Unit::Seconds,
        Unit::Milliseconds,
        Unit::Microseconds,
        Unit::Nanoseconds,
    ];
    pub(crate) const LOG_FILESIZES: [Unit; 6] = Unit::FILESIZES;
}

/// A value given on the command line, such as a y range's end: a number, a
/// duration in nanoseconds, or a file size in bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Quantity {
    Number(f64),
    Percent(f64),
    Duration(f64),
    Filesize(f64),
}

/// A unit numbers can be in: its kind, its name as `--type` and `--y-max`
/// take it, and the nanoseconds or bytes in one, as a power of 10 times a
/// whole number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    pub(crate) kind: Kind,
    pub(crate) name: &'static str,
    times: (i32, u64),
}

const fn duration(name: &'static str, power: i32, times: u64) -> Scale {
    Scale {
        kind: Kind::Duration,
        name,
        times: (power, times),
    }
}

const fn filesize(name: &'static str, power: i32, times: u64) -> Scale {
    Scale {
        kind: Kind::Filesize,
        name,
        times: (power, times),
    }
}

const DURATIONS: [Scale; 8] = [
    duration("ns", 0, 1),
    duration("us", 3, 1),
    duration("ms", 6, 1),
    duration("s", 9, 1),
    duration("min", 9, 60),
    duration("h", 9, 3600),
    duration("day", 9, 86_400),
    duration("wk", 9, 604_800),
];

const FILESIZES: [Scale; 13] = [
    Scale::BYTES,
    filesize("kB", 3, 1),
    filesize("MB", 6, 1),
    filesize("GB", 9, 1),
    filesize("TB", 12, 1),
    filesize("PB", 15, 1),
    filesize("EB", 18, 1),
    filesize("KiB", 0, 1 << 10),
    filesize("MiB", 0, 1 << 20),
    filesize("GiB", 0, 1 << 30),
    filesize("TiB", 0, 1 << 40),
    filesize("PiB", 0, 1 << 50),
    filesize("EiB", 0, 1 << 60),
];

impl Scale {
    pub(crate) const BYTES: Scale = filesize("B", 0, 1);

    /// The unit named `name`, short or long, in any case, as in `ms`,
    /// `Minutes` or `KiB`. `m` and `d` aren't units, as they may be meters
    /// or something else, and of a lone `b` and `B`, only `B` is bytes.
    pub(crate) fn named(name: &str) -> Option<Scale> {
        let lower = name.to_lowercase();
        match lower.as_str() {
            "b" if name == "b" => return None,
            "bytes" => return Some(Scale::BYTES),
            _ => {}
        }
        Scale::duration(&lower).or_else(|| Scale::filesize(&lower))
    }

    fn duration(unit: &str) -> Option<Scale> {
        let short = match unit {
            "nsec" | "nanos" | "nanosecond" | "nanoseconds" => "ns",
            "µs" | "μs" | "usec" | "micros" | "microsecond" | "microseconds" => "us",
            "msec" | "millis" | "millisecond" | "milliseconds" => "ms",
            "sec" | "secs" | "second" | "seconds" => "s",
            "mins" | "minute" | "minutes" => "min",
            "hr" | "hrs" | "hour" | "hours" => "h",
            "days" => "day",
            "wks" | "weeks" => "wk",
            other => other,
        };
        DURATIONS.into_iter().find(|u| u.name == short)
    }

    pub(crate) fn duration_text(unit: &str) -> Option<Scale> {
        Scale::duration(match unit {
            "m" => "min",
            "d" => "day",
            "week" => "wk",
            other => other,
        })
    }

    pub(crate) fn decimal(self, digits: &str) -> Option<Decimal> {
        let mut decimal = Decimal::new(digits)?.times(self.times.1);
        decimal.exponent = decimal.exponent.checked_add(self.times.0)?;
        Some(decimal)
    }

    /// The file size unit named `unit`, in any case, as Nushell takes them.
    pub(crate) fn filesize(unit: &str) -> Option<Scale> {
        let named = |u: &Scale| u.name.eq_ignore_ascii_case(unit);
        FILESIZES.into_iter().find(named)
    }

    /// The scale of a suffix without `B`, and whether it's binary.
    pub(crate) fn abbreviated_filesize(unit: &str) -> Option<(Scale, bool)> {
        let index = match unit {
            "k" | "K" => 1,
            "M" => 2,
            "g" | "G" => 3,
            "t" | "T" => 4,
            "p" | "P" => 5,
            "e" | "E" => 6,
            "Ki" => 7,
            "Mi" => 8,
            "Gi" => 9,
            "Ti" => 10,
            "Pi" => 11,
            "Ei" => 12,
            _ => return None,
        };
        Some((FILESIZES[index], index >= 7))
    }

    /// The unit as a sentence names it: `milliseconds`, `bytes` or `MB`.
    pub(crate) fn words(self) -> &'static str {
        match self.name {
            "ns" => "nanoseconds",
            "us" => "microseconds",
            "ms" => "milliseconds",
            "s" => "seconds",
            "min" => "minutes",
            "h" => "hours",
            "day" => "days",
            "wk" => "weeks",
            "B" => "bytes",
            other => other,
        }
    }

    /// The number written `digits`, a valid number, in nanoseconds or bytes.
    pub(crate) fn of(self, digits: &str) -> Option<f64> {
        scaled(digits, self.times)
    }

    /// Microseconds in one of a duration's unit, as a power of 10 times a
    /// whole number.
    pub(crate) fn micros(self) -> (i32, u64) {
        (self.times.0 - 3, self.times.1)
    }
}

/// The number written `digits`, a valid number, times 10 to the `power`
/// and `times`. The digits are multiplied as written and rounded once, so
/// `0.067` seconds is exactly 67,000,000 nanoseconds.
pub(crate) fn scaled(digits: &str, (power, times): (i32, u64)) -> Option<f64> {
    let number = Decimal::new(digits)?.times(times);
    let product: String = number.digits.iter().map(|d| char::from(b'0' + d)).collect();
    let sign = if number.negative { "-" } else { "" };
    let exponent = number.exponent.checked_add(power)?;
    parse_number(&format!("{sign}{product}e{exponent}"))
}

impl Quantity {
    /// Reads a number, such as `-5`, or a number followed by a duration or
    /// file size unit, such as `1.5sec`, `500 ms`, `10MiB` or `2KB`.
    pub fn parse(text: &str) -> Result<Quantity, String> {
        let text = text.trim();
        if let Some(percent) = crate::plan::types::percent_text(text) {
            return Ok(Quantity::Percent(percent));
        }
        if let Some(duration) = crate::plan::types::duration_text(text) {
            // Keep the existing flag precision for a single value with a unit.
            if !duration.single_part {
                return Ok(Quantity::Duration(duration.nanos as f64));
            }
        }
        let digits = text.trim_end_matches(char::is_alphabetic);
        let unit = &text[digits.len()..];
        let digits = digits.trim_end();
        let Some(n) = parse_number(digits) else {
            if text.contains(',') {
                return Err(
                    "write numbers without separators, such as 1000, and repeat the flag for \
                     more than one value"
                        .into(),
                );
            }
            return Err(
                "expected a number, a percent such as 100%, a duration such as 2sec, or a file size such as 10MB".into(),
            );
        };
        // None for an unknown unit, and Some(None) for a value too large.
        let found = if unit.is_empty() {
            Some(Some(Quantity::Number(n)))
        } else if let Some(unit) = Scale::duration_text(unit) {
            Some(unit.of(digits).map(Quantity::Duration))
        } else {
            Scale::filesize(unit)
                .or_else(|| Scale::abbreviated_filesize(unit).map(|(scale, _)| scale))
                .map(|unit| unit.of(digits).map(Quantity::Filesize))
        };
        let mantissa = digits.split(['e', 'E']).next().unwrap_or_default();
        let nonzero = mantissa.bytes().any(|b| matches!(b, b'1'..=b'9'));
        match found {
            // A bare 0 sets every kind of panel, so a number that only
            // reads as 0 can't.
            Some(Some(q)) if q.value() == 0.0 && nonzero => Err("too small to tell from 0".into()),
            Some(Some(q)) if q.value().is_finite() => Ok(q),
            Some(_) => Err("too large".into()),
            None => Err(format!(
                "unknown unit '{unit}': durations take ns, us, ms, sec, min, hr, day or wk, \
                 and file sizes B, kB to EB, or KiB to EiB"
            )),
        }
    }

    /// A cell as a duration or a file size, whichever `kind` is. Bare
    /// numbers are in `unit`; without one, only 0 fits, as it's the same in
    /// any.
    pub(crate) fn in_cell(cell: &Value, kind: Kind, unit: Option<Scale>) -> Option<f64> {
        let text = match cell {
            Value::String(s) => Cow::Borrowed(s.trim()),
            Value::Number(n) => Cow::Owned(n.to_string()),
            _ => return None,
        };
        if kind == Kind::Duration {
            if let Some(duration) = crate::plan::types::duration_text(&text) {
                return Some(duration.nanos as f64);
            }
            let v = parse_number(&text)?;
            return match unit {
                Some(unit) => unit.of(&text),
                None => (v == 0.0).then_some(0.0),
            };
        }
        if let Some(size) = crate::plan::types::size_text(&text, true) {
            return Some(size.bytes as f64);
        }
        let v = parse_number(&text)?;
        match unit {
            Some(unit) => crate::plan::types::whole_size(&text, unit).map(|size| size as f64),
            None => (v == 0.0).then_some(0.0),
        }
    }

    /// The number, nanoseconds or bytes.
    pub(crate) fn value(self) -> f64 {
        match self {
            Quantity::Number(v)
            | Quantity::Percent(v)
            | Quantity::Duration(v)
            | Quantity::Filesize(v) => v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Quantity::{self, Duration, Filesize, Number};
    use super::{Scale, Unit};

    #[test]
    fn durations_are_in_the_unit_their_largest_reaches() {
        for (nanos, unit) in [
            (0.0, "ms"),
            (999.0, "ns"),
            (1e3, "µs"),
            (999_999.0, "µs"),
            (1e6, "ms"),
            (999_999_999.0, "ms"),
            (1e9, "s"),
            (119e9, "s"),
            (120e9, "min"),
            (7199e9, "min"),
            (7200e9, "h"),
            (47.0 * 3600e9, "h"),
            (48.0 * 3600e9, "day"),
            (1e18, "day"),
        ] {
            assert_eq!(Unit::for_duration(nanos).name(), unit, "{nanos}");
        }
    }

    #[test]
    fn units_have_one_name_however_they_are_spelled() {
        let name = |s: &str| Scale::named(s).map(|u| u.name);
        for (spelled, unit) in [
            ("USEC", "us"),
            ("µs", "us"),
            ("μs", "us"),
            ("Seconds", "s"),
            ("hr", "h"),
            ("weeks", "wk"),
            ("bytes", "B"),
            ("B", "B"),
            ("kb", "kB"),
            ("MIB", "MiB"),
        ] {
            assert_eq!(name(spelled), Some(unit), "{spelled}");
        }
        for other in ["m", "d", "week", "b", "sec s", ""] {
            assert_eq!(name(other), None, "{other}");
        }
    }

    #[test]
    fn quantities_read_numbers_durations_and_file_sizes() {
        let read = |s: &str| Quantity::parse(s).unwrap();
        assert_eq!(read("-5"), Number(-5.0));
        assert_eq!(read("2.5e3"), Number(2500.0));
        assert_eq!(read("1.5sec"), Duration(1.5e9));
        assert_eq!(read("-500 ms"), Duration(-5e8));
        assert_eq!(read("20µs"), Duration(20_000.0));
        assert_eq!(read("2h"), Duration(7.2e12));
        assert_eq!(read("10MiB"), Filesize(10_485_760.0));
        assert_eq!(read("2KB"), Filesize(2000.0));
        assert_eq!(read("2kb"), Filesize(2000.0));
        // Decimals in a unit are as exact as written in its base unit.
        assert_eq!(read("0.067s"), Duration(67_000_000.0));
        assert_eq!(read("0.1min"), Duration(6e9));
        assert_eq!(read("6.7e-2sec"), Duration(67_000_000.0));
        assert_eq!(read("0.3kB"), Filesize(300.0));
        assert_eq!(read("1.0738000001min"), Duration(64_428_000_006.0));
        assert_eq!(read("-0.5KiB"), Filesize(-512.0));
        assert_eq!(read("1e-3ms"), Duration(1000.0));
        assert_eq!(read("0.0"), Number(0.0));
    }

    #[test]
    fn quantities_say_what_they_expected() {
        let error = |s: &str| Quantity::parse(s).unwrap_err();
        assert!(error("1,000").contains("without separators"));
        assert!(error("2parsecs").starts_with("unknown unit 'parsecs'"));
        // Durations are lowercase, as Nushell writes them.
        assert!(error("2SEC").starts_with("unknown unit 'SEC'"));
        assert!(error("sec").starts_with("expected a number"));
        assert!(error("").starts_with("expected a number"));
        assert_eq!(error("1e300EiB"), "too large");
        assert_eq!(error("1e-400"), "too small to tell from 0");
        assert_eq!(error("1e-400sec"), "too small to tell from 0");
    }
}
