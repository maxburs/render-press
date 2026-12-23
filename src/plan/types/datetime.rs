//! Reading datetimes.

use serde_json::Value;

use super::TypedColumn;
use crate::plan::Zone;

/// Reads datetimes. In a column where some have an offset, those without
/// are local times in `zone`.
pub(super) fn set_datetimes(typed: &mut TypedColumn, cells: &[Value], zone: &Zone) {
    let parsed: Vec<Option<(i64, bool)>> = cells
        .iter()
        .map(|cell| parse_datetime(cell.as_str()?))
        .collect();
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

/// An ISO 8601 date or datetime, such as `2026-01-02`, `2026-01-02 10:00`,
/// `2026-01-02T10:00:00.5Z` or `2026-01-02T10:00:00+01:00`: microseconds
/// since 1970 in UTC (as written, if there's no offset), and whether it had
/// an offset.
pub(super) fn parse_datetime(s: &str) -> Option<(i64, bool)> {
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
