//! Durations written with units, as ISO 8601, or as a three-part clock.

use serde_json::Value;

use super::names::Doubt;
use super::number::{WholeUnits, decimal_prefix, grouped_decimal_prefix, number_cell};
use super::{Kind, trimmed};
use crate::plan::units::{Quantity, Scale};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Zero,
    Minutes,
    Clock,
    Clear,
}

pub(crate) struct Duration {
    pub(crate) nanos: i64,
    pub(crate) single_part: bool,
    form: Form,
}

impl Duration {
    pub(super) fn cell(value: &Value) -> Option<Duration> {
        if let Some(duration) = value.as_str().and_then(|s| parse(trimmed(s))) {
            return Some(duration);
        }
        (number_cell(value)? == 0.0).then_some(Duration {
            nanos: 0,
            single_part: false,
            form: Form::Zero,
        })
    }

    pub(super) fn doubt(values: &[Option<Duration>], cells: &[Value]) -> Option<Doubt> {
        let form = form(values)?;
        let (read_as, may_be, other) = match form {
            Form::Minutes => ("minutes", "meters, millicores or months", "number"),
            Form::Clock => ("durations", "times of day", "datetime"),
            _ => return None,
        };
        let example = trimmed(cells[first(values, form)?].as_str()?);
        let source = format!("as in {example}");
        Some(Doubt::value(read_as, &source, may_be, "duration", other))
    }

    /// Whether every value but zero is a clock under 24 hours, as in
    /// 10:30:00, which may be a time of day. 000:10:30 isn't one.
    pub(super) fn clocks(values: &[Option<Duration>]) -> bool {
        form(values) == Some(Form::Clock)
    }

    /// Where the first clock is, preferring one past midnight, to show as an
    /// example.
    pub(super) fn first_clock(values: &[Option<Duration>]) -> Option<usize> {
        first(values, Form::Clock)
    }
}

/// Where the first value written in `form` is, preferring one that isn't
/// zero, to show as an example.
fn first(values: &[Option<Duration>], form: Form) -> Option<usize> {
    let find = |nonzero: bool| {
        values.iter().position(|v| {
            v.as_ref()
                .is_some_and(|d| d.form == form && (d.nanos != 0 || !nonzero))
        })
    };
    find(true).or_else(|| find(false))
}

/// The form every value but zero is written in, if they share one.
fn form(values: &[Option<Duration>]) -> Option<Form> {
    let mut forms = values
        .iter()
        .flatten()
        .map(|d| d.form)
        .filter(|f| *f != Form::Zero);
    let first = forms.next()?;
    forms.all(|f| f == first).then_some(first)
}

/// A cell as `--type`'s `duration` reads it, in nanoseconds, where a clock
/// can have two parts: `10:30` is 10 minutes and 30 seconds.
pub(super) fn flagged(cell: &Value) -> Option<f64> {
    Quantity::in_cell(cell, Kind::Duration, None).or_else(|| {
        let text = cell.as_str()?.trim();
        let (minutes, seconds) = text.split_once(':')?;
        let total = clock(&format!("0:00:{seconds}"))?.nanos;
        let digits = !minutes.is_empty() && minutes.bytes().all(|b| b.is_ascii_digit());
        let minutes = minutes.parse::<i64>().ok().filter(|_| digits)?;
        let nanos = minutes.checked_mul(60_000_000_000)?.checked_add(total)?;
        Some(nanos as f64)
    })
}

pub(crate) fn parse(text: &str) -> Option<Duration> {
    if let Some(rest) = text.strip_prefix(['P', 'p']) {
        return iso(rest);
    }
    if text.contains(':') {
        return clock(text);
    }
    friendly(text)
}

fn friendly(text: &str) -> Option<Duration> {
    let negative = text.starts_with('-');
    let mut rest = text.strip_prefix('-').unwrap_or(text);
    let mut total = WholeUnits::default();
    let mut previous = None;
    let mut more_negative = None;
    let mut parts = 0;
    let mut only_minutes = false;
    while !rest.is_empty() {
        if parts > 0 {
            let signed = rest.starts_with('-');
            if signed && !negative || more_negative.is_some_and(|earlier| earlier != signed) {
                return None;
            }
            more_negative = Some(signed);
            rest = rest.strip_prefix('-').unwrap_or(rest);
        }
        let (digits, suffix) = unsigned(rest, grouped_decimal_prefix)?;
        let suffix = suffix.trim_start_matches([' ', '\t']);
        let end = suffix
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(suffix.len());
        let (unit, after) = suffix.split_at(end);
        let scale = Scale::duration_text(unit)?;
        let rank = scale.micros();
        if previous.is_some_and(|prev| prev <= rank) {
            return None;
        }
        previous = Some(rank);
        only_minutes = parts == 0 && unit == "m";
        parts += 1;
        total.add(scale.decimal(digits)?)?;
        rest = after.trim_start_matches([' ', '\t']);
    }
    (parts > 0).then_some(())?;
    Some(Duration {
        nanos: total.rounded(negative)?,
        single_part: parts == 1,
        form: if only_minutes {
            Form::Minutes
        } else {
            Form::Clear
        },
    })
}

fn iso(mut rest: &str) -> Option<Duration> {
    let mut total = WholeUnits::default();
    let mut previous = None;
    let mut time = false;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(['T', 't']) {
            if time || after.is_empty() {
                return None;
            }
            time = true;
            rest = after;
        }
        let (digits, suffix) = unsigned(rest, decimal_prefix)?;
        if !digits.as_bytes()[0].is_ascii_digit() || digits.ends_with('.') {
            return None;
        }
        let letter = suffix.as_bytes().first()?.to_ascii_uppercase();
        let unit = match (time, letter) {
            (false, b'W') if previous.is_none() && suffix.len() == 1 => "wk",
            (false, b'D') => "day",
            (true, b'H') => "h",
            (true, b'M') => "min",
            (true, b'S') => "s",
            _ => return None,
        };
        let scale = Scale::duration_text(unit)?;
        let rank = scale.micros();
        if previous.is_some_and(|prev| prev <= rank) || digits.contains('.') && suffix.len() != 1 {
            return None;
        }
        previous = Some(rank);
        total.add(scale.decimal(digits)?)?;
        rest = &suffix[1..];
    }
    previous?;
    Some(Duration {
        nanos: total.rounded(false)?,
        single_part: false,
        form: Form::Clear,
    })
}

fn clock(text: &str) -> Option<Duration> {
    let (h, rest) = text.split_once(':')?;
    let (m, s) = rest.split_once(':')?;
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let small = |s: &str| s.len() == 2 && digits(s) && s.as_bytes()[0] < b'6';
    if !digits(h) || !small(m) || !small(whole) || s.contains('.') && !digits(fraction) {
        return None;
    }
    let mut total = WholeUnits::default();
    for (number, unit) in [(h, "h"), (m, "min"), (s, "s")] {
        total.add(Scale::duration_text(unit)?.decimal(number)?)?;
    }
    let hours = h.parse::<u64>().ok()?;
    Some(Duration {
        nanos: total.rounded(false)?,
        single_part: false,
        form: if hours < 24 && h.len() <= 2 {
            Form::Clock
        } else {
            Form::Clear
        },
    })
}

fn unsigned(text: &str, prefix: fn(&str) -> Option<(&str, &str)>) -> Option<(&str, &str)> {
    if text.starts_with(['-', '+']) {
        return None;
    }
    prefix(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn sums_decimal_parts_before_rounding_and_enforces_i64_limits() {
        for (text, expected) in [
            ("1.001sec", Some(1_001_000_000)),
            ("1.5h30m", Some(7_200_000_000_000)),
            ("0.0004us0.4ns", Some(1)),
            ("-1sec 500ms", Some(-1_500_000_000)),
            ("-1sec -500ms", Some(-1_500_000_000)),
            ("9223372036854775807ns", Some(i64::MAX)),
            ("-9223372036854775808ns", Some(i64::MIN)),
            ("9223372036854775807.5ns", None),
        ] {
            assert_eq!(parse(text).map(|d| d.nanos), expected, "{text}");
        }
    }

    proptest! {
        #[test]
        fn duration_formats_round_trip(h in 0i64..120, m in 0i64..60, s in 0i64..60, ns in 0i64..1_000_000_000) {
            let total = ((h * 60 + m) * 60 + s) * 1_000_000_000 + ns;
            let iso = format!("PT{h}H{m}M{s}.{ns:09}S");
            let reference: jiff::SignedDuration = iso.parse().unwrap();
            prop_assert_eq!(reference.as_nanos(), i128::from(total));
            for text in [
                iso,
                format!("{h}:{m:02}:{s:02}.{ns:09}"),
                format!("{h}h{m}m{s}.{ns:09}s"),
                format!("{h}hr {m}min {s}sec {ns}ns"),
            ] {
                prop_assert_eq!(parse(&text).map(|d| d.nanos), Some(total), "{:?}", text);
            }
        }
    }
}
