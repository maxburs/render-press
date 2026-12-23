//! Units for durations and file sizes, chosen from the largest value so tick
//! labels stay short.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::types::{Decimal, Kind, parse_number};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Unit {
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
            Unit::Nanoseconds => "ns",
            Unit::Microseconds => "µs",
            Unit::Milliseconds => "ms",
            Unit::Seconds => "s",
            Unit::Minutes => "min",
            Unit::Hours => "h",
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
            Unit::Nanoseconds => 1.0,
            Unit::Microseconds => 1e3,
            Unit::Milliseconds => 1e6,
            Unit::Seconds => 1e9,
            Unit::Minutes => 60e9,
            Unit::Hours => 3600e9,
            Unit::Bytes => 1.0,
            Unit::Kilobytes => 1e3,
            Unit::Megabytes => 1e6,
            Unit::Gigabytes => 1e9,
            Unit::Terabytes => 1e12,
            Unit::Petabytes => 1e15,
        }
    }

    /// The unit for durations whose largest is `nanos`: ms under a second,
    /// s under 2 minutes, min under 2 hours, and h beyond.
    pub(crate) fn for_duration(nanos: f64) -> Unit {
        if nanos < 1e9 {
            Unit::Milliseconds
        } else if nanos < 120e9 {
            Unit::Seconds
        } else if nanos < 7200e9 {
            Unit::Minutes
        } else {
            Unit::Hours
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
    pub(crate) const DURATIONS: [Unit; 6] = [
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
    Duration(f64),
    Filesize(f64),
}

/// Duration units, as Nushell writes them, and `s` and `h`: nanoseconds in
/// one, as a power of 10 times a whole number.
const DURATIONS: [(&str, i32, u64); 12] = [
    ("ns", 0, 1),
    ("us", 3, 1),
    ("µs", 3, 1),
    ("μs", 3, 1),
    ("ms", 6, 1),
    ("sec", 9, 1),
    ("s", 9, 1),
    ("min", 9, 60),
    ("hr", 9, 3600),
    ("h", 9, 3600),
    ("day", 9, 86_400),
    ("wk", 9, 604_800),
];

/// File size units in lowercase, since Nushell takes any case: bytes in
/// one, as a power of 10 times a whole number.
const FILESIZES: [(&str, i32, u64); 13] = [
    ("b", 0, 1),
    ("kb", 3, 1),
    ("mb", 6, 1),
    ("gb", 9, 1),
    ("tb", 12, 1),
    ("pb", 15, 1),
    ("eb", 18, 1),
    ("kib", 0, 1 << 10),
    ("mib", 0, 1 << 20),
    ("gib", 0, 1 << 30),
    ("tib", 0, 1 << 40),
    ("pib", 0, 1 << 50),
    ("eib", 0, 1 << 60),
];

/// A unit bare numbers can be in: its kind, and the nanoseconds or bytes in
/// one, as a power of 10 times a whole number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    pub(crate) kind: Kind,
    times: (i32, u64),
}

impl Scale {
    pub(crate) const BYTES: Scale = Scale {
        kind: Kind::Filesize,
        times: (0, 1),
    };

    /// The unit named `name`, short or long, in any case, as in `ms`,
    /// `Minutes` or `KiB`. `m` and `d` aren't units, as they may be meters
    /// or something else, and of a lone `b` and `B`, only `B` is bytes.
    pub(crate) fn named(name: &str) -> Option<Scale> {
        let lower = name.to_lowercase();
        let short = match lower.as_str() {
            "b" if name == "b" => return None,
            "nsec" | "nanos" | "nanosecond" | "nanoseconds" => "ns",
            "usec" | "micros" | "microsecond" | "microseconds" => "us",
            "msec" | "millis" | "millisecond" | "milliseconds" => "ms",
            "secs" | "second" | "seconds" => "s",
            "mins" | "minute" | "minutes" => "min",
            "hrs" | "hour" | "hours" => "h",
            "days" => "day",
            "wks" | "weeks" => "wk",
            "bytes" => "b",
            other => other,
        };
        let find = |units: &[(&str, i32, u64)], kind| {
            let &(_, power, times) = units.iter().find(|(u, ..)| *u == short)?;
            Some(Scale {
                kind,
                times: (power, times),
            })
        };
        find(&DURATIONS, Kind::Duration).or_else(|| find(&FILESIZES, Kind::Filesize))
    }
}

/// The number written `digits`, a valid number, times 10 to the `power`
/// and `times`. The digits are multiplied as written and rounded once, so
/// `0.067` seconds is exactly 67,000,000 nanoseconds.
pub(crate) fn scaled(digits: &str, (power, times): (i32, u64)) -> Option<f64> {
    let number = Decimal::new(digits)?;
    // The digits times `times`, least significant first.
    let mut product = Vec::new();
    let mut carry = 0u128;
    for digit in number.digits.iter().rev() {
        let v = u128::from(*digit) * u128::from(times) + carry;
        product.push(b'0' + (v % 10) as u8);
        carry = v / 10;
    }
    while carry > 0 {
        product.push(b'0' + (carry % 10) as u8);
        carry /= 10;
    }
    product.reverse();
    let product = String::from_utf8(product).ok()?;
    let sign = if number.negative { "-" } else { "" };
    let exponent = number.exponent.checked_add(power)?;
    parse_number(&format!("{sign}{product}e{exponent}"))
}

impl Quantity {
    /// Reads a number, such as `-5`, or a number followed by a duration or
    /// file size unit, such as `1.5sec`, `500 ms`, `10MiB` or `2KB`.
    pub fn parse(text: &str) -> Result<Quantity, String> {
        let text = text.trim();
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
                "expected a number, a duration such as 2sec, or a file size such as 10MB".into(),
            );
        };
        // None for an unknown unit, and Some(None) for a value too large.
        let in_unit = |units: &[(&str, i32, u64)], name: &str| {
            let &(_, power, times) = units.iter().find(|(u, ..)| *u == name)?;
            Some(scaled(digits, (power, times)))
        };
        let found = if unit.is_empty() {
            Some(Some(Quantity::Number(n)))
        } else if let Some(ns) = in_unit(&DURATIONS, unit) {
            Some(ns.map(Quantity::Duration))
        } else {
            in_unit(&FILESIZES, &unit.to_lowercase()).map(|bytes| bytes.map(Quantity::Filesize))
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
        match (Quantity::parse(&text).ok()?, kind) {
            (Quantity::Duration(v), Kind::Duration) | (Quantity::Filesize(v), Kind::Filesize) => {
                Some(v)
            }
            (Quantity::Number(v), _) => match unit {
                Some(unit) => scaled(&text, unit.times),
                None => (v == 0.0).then_some(0.0),
            },
            _ => None,
        }
    }

    /// The number, nanoseconds or bytes.
    pub(crate) fn value(self) -> f64 {
        match self {
            Quantity::Number(v) | Quantity::Duration(v) | Quantity::Filesize(v) => v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Quantity::{self, Duration, Filesize, Number};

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
