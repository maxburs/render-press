//! Reading datetimes, and times of day with no date.

use serde_json::Value;

use super::names::Doubt;
use super::number::{Decimal, parse_number};
use super::{Kind, TypedColumn, is_gap, trimmed};
use crate::kit::table::Places;
use crate::plan::Zone;
use crate::plan::times::{Calendar, Undated};
use crate::plan::units::Scale;

/// A date and time as written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Written {
    /// Microseconds since 1970-01-01, as if in UTC.
    pub(super) micros: i64,
    /// The offset from UTC it's written with, in seconds.
    offset: Option<i32>,
}

impl Written {
    /// Microseconds since 1970-01-01 in UTC, or as written if there's no
    /// offset.
    pub(super) fn instant(self) -> i64 {
        self.micros - i64::from(self.offset.unwrap_or(0)) * 1_000_000
    }
}

pub(super) fn datetime_cell(cell: &Value) -> Option<Written> {
    parse_datetime(trimmed(cell.as_str()?))
}

/// A cell that's a time of day with no date, on 1970-01-01.
pub(super) fn clock_cell(cell: &Value) -> Option<Written> {
    time_of_day(cell.as_str()?.trim())
}

/// Sets a column's values to datetimes. In a column where some have an
/// offset, those without are local times in `zone`.
pub(super) fn set_datetimes(typed: &mut TypedColumn, parsed: Vec<Option<Written>>, zone: &Zone) {
    let offsets = parsed.iter().flatten().any(|t| t.offset.is_some());
    if offsets {
        typed.caveats.local = parsed
            .iter()
            .flatten()
            .filter(|t| t.offset.is_none())
            .count();
        typed.calendar = Calendar::Zone(zone.clone());
    }
    typed.values = parsed
        .into_iter()
        .map(|p| {
            let t = p?;
            let micros = if offsets && t.offset.is_none() {
                zone.instant(t.micros)
            } else {
                t.instant()
            };
            Some(micros as f64)
        })
        .collect();
}

/// Reads a column as datetimes. If none of its values has a date and
/// `clocks` allows it, they're times of day, all with the first one's offset
/// from UTC, or none if it has none.
pub(super) fn read_datetimes(
    typed: &mut TypedColumn,
    cells: &[Value],
    clocks: bool,
    places: &Places,
    zone: &Zone,
) {
    let dated: Vec<_> = cells
        .iter()
        .map(|c| parse_datetime(c.as_str()?.trim()))
        .collect();
    let undated = clocks && dated.iter().all(Option::is_none);
    let times: Vec<_> = cells
        .iter()
        .map(|c| clock_cell(c).filter(|_| undated))
        .collect();
    let Some(first) = times.iter().flatten().next() else {
        return set_datetimes(typed, dated, zone);
    };
    let offset = first.offset;
    typed.values = times
        .iter()
        .map(|t| Some(t.filter(|t| t.offset == offset)?.micros as f64))
        .collect();
    typed.calendar = Calendar::Undated(Undated { offset });
    typed.caveats.midnight = midnight(&typed.values, cells, places);
}

/// What a time of day that was left out of a column of datetimes lacks: a
/// date, or in a column with none, the offset of the first.
pub(super) fn lacks(typed: &TypedColumn, cells: &[Value]) -> Option<&'static str> {
    let left_out = |(c, v): (&Value, &Option<f64>)| v.is_none() && clock_cell(c).is_some();
    let some = typed.kind == Kind::Datetime && cells.iter().zip(&typed.values).any(left_out);
    some.then_some(match typed.calendar.has_dates() {
        true => "a date",
        false => "the first one's offset",
    })
}

/// The first place times of day jump by more than half a day against the
/// order they're in, and so may pass midnight: `on line 5, from 23:59:50 to
/// 00:00:10`.
fn midnight(values: &[Option<f64>], cells: &[Value], places: &Places) -> Option<String> {
    const HALF_A_DAY: f64 = 12.0 * 3600e6;
    let times: Vec<(usize, f64)> = values
        .iter()
        .enumerate()
        .filter_map(|(r, v)| Some((r, (*v)?)))
        .collect();
    let steps = || times.windows(2).map(|w| (w[0].0, w[1].0, w[1].1 - w[0].1));
    let small = |sign: f64| {
        let small = |s: f64| s > 0.0 && s <= HALF_A_DAY;
        steps().filter(|&(_, _, step)| small(step * sign)).count()
    };
    // The newest is first in some logs, where passing midnight is a jump
    // forward.
    let back = if small(-1.0) > small(1.0) { 1.0 } else { -1.0 };
    let (from, to, _) = steps().find(|(_, _, step)| step * back > HALF_A_DAY)?;
    let text = |r: usize| cells[r].as_str().unwrap_or_default().trim();
    Some(format!(
        "{}, from {} to {}",
        places.of(to),
        text(from),
        text(to)
    ))
}

/// What times of day with no date may be instead, if no value settles it as
/// an offset or AM or PM does.
pub(super) fn doubt(typed: &TypedColumn, cells: &[Value]) -> Option<Doubt> {
    let Calendar::Undated(Undated { offset: None }) = typed.calendar else {
        return None;
    };
    let times = || {
        cells
            .iter()
            .zip(&typed.values)
            .filter_map(|(c, v)| Some((c, (*v)?)))
    };
    let text = |c: &Value| c.as_str().unwrap_or_default().trim().to_owned();
    if times().any(|(c, _)| half_day(&text(c)).1.is_some()) {
        return None;
    }
    let (example, _) = times()
        .find(|(_, v)| *v != 0.0)
        .or_else(|| times().next())?;
    let source = format!("as in {}", text(example));
    let other = "duration";
    Some(Doubt::value(
        "times of day",
        &source,
        "durations",
        "datetime",
        other,
    ))
}

/// The first month, such as `2026-01`, if every value but the gaps is a month
/// with no day.
pub(super) fn first_month(cells: &[Value]) -> Option<String> {
    let is_month = |s: &str| s.len() == 7 && parse_datetime(&format!("{s}-01")).is_some();
    let mut values = (cells.iter().filter(|c| !is_gap(c))).map(|c| c.as_str().map(str::trim));
    let first = values.next()??;
    (is_month(first) && values.all(|v| v.is_some_and(is_month))).then(|| first.to_owned())
}

/// Whether its times of day all have seconds, as in `10:30:00`.
pub(super) fn have_seconds(cells: &[Value]) -> bool {
    let mut clocks = cells.iter().filter(|c| clock_cell(c).is_some());
    clocks.all(|c| c.as_str().is_some_and(|s| s.matches(':').count() == 2))
}

/// A time without its `AM` or `PM`, and whether that was `PM`.
fn half_day(s: &str) -> (&str, Option<bool>) {
    let half = |name: &str| {
        let (time, half) = s.split_at_checked(s.len().checked_sub(name.len())?)?;
        half.eq_ignore_ascii_case(name).then(|| time.trim_end())
    };
    match (half("am"), half("pm")) {
        (Some(time), _) => (time, Some(false)),
        (_, Some(time)) => (time, Some(true)),
        _ => (s, None),
    }
}

/// A time of day, such as `10:30`, `9:30:15.5`, `10:30 PM` or `10:30:00Z`,
/// on 1970-01-01.
fn time_of_day(s: &str) -> Option<Written> {
    let (time, afternoon) = half_day(s);
    let (hour, rest) = time.split_once(':')?;
    if !matches!(hour.len(), 1 | 2) || !hour.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut hour: u32 = hour.parse().ok()?;
    if let Some(afternoon) = afternoon {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + if afternoon { 12 } else { 0 };
    }
    let written = parse_datetime(&format!("1970-01-01T{hour:02}:{rest}"))?;
    (afternoon.is_none() || written.offset.is_none()).then_some(written)
}

/// The most and least microseconds since 1970 a datetime holds: the years 0
/// to 9999.
const YEARS: std::ops::RangeInclusive<i64> = -62_167_219_200_000_000..=253_402_300_799_999_999;

/// A bare number as a Unix time in `unit`: microseconds since 1970, rounded
/// down. The digits are multiplied as written, so an integer too large for
/// a float keeps its microseconds.
pub(super) fn unix_cell(cell: &Value, unit: Scale) -> Option<Written> {
    let utc = |micros| Written {
        micros,
        offset: Some(0),
    };
    let text = match cell {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_owned(),
        _ => return None,
    };
    parse_number(&text)?;
    let (power, times) = unit.micros();
    let number = Decimal::new(&text)?.times(times);
    let first = number.digits.iter().position(|&d| d > 0);
    let digits = &number.digits[first.unwrap_or(number.digits.len())..];
    // The digits before the point, once it's moved.
    let whole = digits.len() as i64 + i64::from(number.exponent) + i64::from(power);
    if digits.is_empty() {
        return Some(utc(0));
    }
    let whole = usize::try_from(whole.max(0)).ok().filter(|&n| n <= 18)?;
    let digit = |i: usize| digits.get(i).copied().unwrap_or(0);
    let micros = (0..whole).fold(0, |n, i| n * 10 + i64::from(digit(i)));
    let micros = if number.negative {
        let rest = digits.iter().skip(whole).any(|&d| d > 0);
        -micros - i64::from(rest)
    } else {
        micros
    };
    YEARS.contains(&micros).then_some(utc(micros))
}

/// An ISO 8601 date or datetime, such as `2026-01-02`, `2026-01-02 10:00`,
/// `2026-01-02T10:00:00.5Z` or `2026-01-02T10:00:00+01:00`.
pub(super) fn parse_datetime(s: &str) -> Option<Written> {
    let b = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<u32> {
        let part = b.get(from..from + len)?;
        part.iter()
            .all(u8::is_ascii_digit)
            .then(|| part.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
    };
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let date =
        jiff::civil::Date::new(num(0, 4)? as i16, num(5, 2)? as i8, num(8, 2)? as i8).ok()?;
    let mut i = 10;
    let mut time = jiff::civil::Time::midnight();
    if matches!(b.get(i), Some(b'T' | b't' | b' ')) {
        if b.get(i + 3) != Some(&b':') {
            return None;
        }
        let (hour, minute) = (num(i + 1, 2)?, num(i + 4, 2)?);
        i += 6;
        let mut second = 0;
        let mut nanos = 0;
        if b.get(i) == Some(&b':') {
            second = num(i + 1, 2)?;
            i += 3;
            if b.get(i) == Some(&b'.') {
                i += 1;
                let start = i;
                while b.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                let digits = &s[start..i.min(start + 9)];
                nanos = digits.parse::<u32>().ok()? * 10u32.pow(9 - digits.len() as u32);
            }
        }
        let small = |n: u32| i8::try_from(n).ok();
        time = jiff::civil::Time::new(small(hour)?, small(minute)?, small(second)?, nanos as i32)
            .ok()?;
    }
    let mut offset_seconds = 0i32;
    match b.get(i) {
        None => {}
        Some(b'Z' | b'z') if i + 1 == b.len() => {}
        Some(sign @ (b'+' | b'-')) => {
            let hours = num(i + 1, 2)?;
            let minutes = match b.len() - i {
                3 => 0,
                5 => num(i + 3, 2)?,
                6 if b[i + 3] == b':' => num(i + 4, 2)?,
                _ => return None,
            };
            if minutes > 59 {
                return None;
            }
            offset_seconds = i32::try_from(hours * 3600 + minutes * 60).ok()?;
            if *sign == b'-' {
                offset_seconds = -offset_seconds;
            }
        }
        _ => return None,
    }
    jiff::tz::Offset::from_seconds(offset_seconds).ok()?;
    // Counted from 1970 in civil time, as jiff's instants end on 9999-12-30,
    // and rounded down, so a time just before a daylight saving change stays
    // before it.
    let epoch = jiff::civil::date(1970, 1, 1).at(0, 0, 0, 0);
    let nanos = date.to_datetime(time).duration_since(epoch).as_nanos();
    Some(Written {
        micros: i64::try_from(nanos.div_euclid(1000)).ok()?,
        offset: (i < b.len()).then_some(offset_seconds),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datetimes_with_and_without_offsets() {
        let read = |s| parse_datetime(s).map(|t| (t.instant(), t.offset));
        let (base, offset) = read("2026-01-02T10:00:00Z").unwrap();
        assert_eq!(offset, Some(0));
        for (s, expected) in [
            ("2026-01-02T11:00:00+01:00", (base, Some(3600))),
            ("2026-01-02T05:00:00-0500", (base, Some(-5 * 3600))),
            ("2026-01-02 10:00", (base, None)),
            ("2026-01-02T10:00:00.25", (base + 250_000, None)),
            ("2026-01-02", (base - 10 * 3_600_000_000, None)),
            ("1969-12-31T23:59:59.9999999Z", (-1, Some(0))),
        ] {
            assert_eq!(read(s), Some(expected), "{s}");
        }
        assert!(parse_datetime("9999-12-31").is_some());
        for s in [
            "2026-13-01",
            "2026-01-02T25:00",
            "2026-01-02T10",
            "20260102",
            "2026-01-02x",
        ] {
            assert_eq!(parse_datetime(s), None, "{s}");
        }
    }
}
