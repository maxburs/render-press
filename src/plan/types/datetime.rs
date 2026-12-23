//! Reading datetimes.

use jiff::civil::Date;
use serde_json::Value;

use super::number::{Decimal, parse_number};
use super::{Today, TypedColumn, trimmed};
use crate::kit::table::Places;
use crate::plan::Zone;
use crate::plan::units::Scale;

/// A datetime as [`parse_datetime`] returns it.
type Parsed = (i64, bool);

pub(super) fn datetime_cell(cell: &Value) -> Option<Parsed> {
    parse_datetime(trimmed(cell.as_str()?))
}

/// Sets a column's values to datetimes. In a column where some have an
/// offset, those without are local times in `zone`.
pub(super) fn set_datetimes(typed: &mut TypedColumn, parsed: Vec<Option<Parsed>>, zone: &Zone) {
    let offsets = parsed.iter().flatten().any(|&(_, offset)| offset);
    if offsets {
        typed.caveats.local = parsed.iter().flatten().filter(|&&(_, o)| !o).count();
    }
    typed.values = parsed
        .into_iter()
        .map(|p| {
            let (micros, offset) = p?;
            let micros = if offsets && !offset {
                zone.instant(micros)
            } else {
                micros
            };
            Some(micros as f64)
        })
        .collect();
    typed.naive = !offsets;
}

/// Reads a column as `--type`'s `datetime` does: datetimes, and times of
/// day on `today`'s date, with what to say about those.
pub(super) fn read_datetimes(
    cells: &[Value],
    today: Date,
    places: &Places,
) -> (Vec<Option<Parsed>>, Option<Today>) {
    const HALF_A_DAY: i64 = 12 * 3600 * 1_000_000;
    let mut found: Option<Today> = None;
    let mut last: Option<(i64, &str)> = None;
    let parsed = cells
        .iter()
        .enumerate()
        .map(|(row, cell)| {
            let text = cell.as_str()?.trim();
            if let Some(datetime) = parse_datetime(text) {
                last = None;
                return Some(datetime);
            }
            let (micros, offset) = time_of_day(text, today)?;
            let found = found.get_or_insert_with(|| Today {
                date: today.to_string(),
                midnight: None,
            });
            if let Some((before, written)) = last
                && found.midnight.is_none()
                && (micros - before).abs() > HALF_A_DAY
            {
                let place = places.of(row);
                found.midnight = Some(format!("{place}, from {written} to {text}"));
            }
            last = Some((micros, text));
            Some((micros, offset))
        })
        .collect();
    (parsed, found)
}

/// A time of day on `today`'s date, such as `10:30`, `9:30:15.5`,
/// `10:30 PM` or `10:30:00Z`.
fn time_of_day(s: &str, today: Date) -> Option<Parsed> {
    let half = |name: &str| {
        let (time, half) = s.split_at_checked(s.len().checked_sub(name.len())?)?;
        half.eq_ignore_ascii_case(name).then(|| time.trim_end())
    };
    let (time, afternoon) = match (half("am"), half("pm")) {
        (Some(time), _) => (time, Some(false)),
        (_, Some(time)) => (time, Some(true)),
        _ => (s, None),
    };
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
    let (micros, offset) = parse_datetime(&format!("{today}T{hour:02}:{rest}"))?;
    (afternoon.is_none() || !offset).then_some((micros, offset))
}

/// The most and least microseconds since 1970 a datetime holds: the years 0
/// to 9999.
const YEARS: std::ops::RangeInclusive<i64> = -62_167_219_200_000_000..=253_402_300_799_999_999;

/// A bare number as a Unix time in `unit`: microseconds since 1970, rounded
/// down. The digits are multiplied as written, so an integer too large for
/// a float keeps its microseconds.
pub(super) fn unix_cell(cell: &Value, unit: Scale) -> Option<Parsed> {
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
        return Some((0, true));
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
    YEARS.contains(&micros).then_some((micros, true))
}

/// An ISO 8601 date or datetime, such as `2026-01-02`, `2026-01-02 10:00`,
/// `2026-01-02T10:00:00.5Z` or `2026-01-02T10:00:00+01:00`: microseconds
/// since 1970 in UTC (as written, if there's no offset), and whether it had
/// an offset.
pub(super) fn parse_datetime(s: &str) -> Option<Parsed> {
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
    let offset = i < b.len();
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
    let micros = i64::try_from(nanos.div_euclid(1000)).ok()?;
    Some((micros - i64::from(offset_seconds) * 1_000_000, offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datetimes_with_and_without_offsets() {
        let base = parse_datetime("2026-01-02T10:00:00Z").unwrap();
        assert!(base.1);
        assert_eq!(parse_datetime("2026-01-02T11:00:00+01:00"), Some(base));
        assert_eq!(parse_datetime("2026-01-02T05:00:00-0500"), Some(base));
        assert_eq!(parse_datetime("2026-01-02 10:00"), Some((base.0, false)));
        assert_eq!(
            parse_datetime("2026-01-02T10:00:00.25"),
            Some((base.0 + 250_000, false))
        );
        assert_eq!(
            parse_datetime("2026-01-02"),
            Some((base.0 - 10 * 3_600_000_000, false))
        );
        assert_eq!(
            parse_datetime("1969-12-31T23:59:59.9999999Z"),
            Some((-1, true))
        );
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
