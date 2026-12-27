//! File sizes in decimal and binary units, including bare suffixes.

use serde_json::Value;

use super::misfit::Instead;
use super::names::Doubt;
use super::number::{
    WholeUnits, grouped_decimal_prefix, has_text_after, number_cell, read_numbers,
};
use super::{is_gap, trimmed};
use crate::plan::units::Scale;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Bare,
    ZeroBytes,
    ByteSuffix,
    DecimalSuffix,
    BinarySuffix,
    Explicit,
}

pub(crate) struct Size {
    pub(crate) bytes: i64,
    form: Form,
}

impl Size {
    /// The sizes in a column's text. A bare `B` is bytes beside units that can
    /// only be sizes, or in a column `named` like sizes unless one is a
    /// fraction, which says billions.
    pub(super) fn column(cells: &[Value], named: bool) -> Vec<Option<Size>> {
        let mut values: Vec<_> = cells
            .iter()
            .map(|cell| cell.as_str().and_then(|s| parse(trimmed(s), false)))
            .collect();
        if values.iter().all(Option::is_none) {
            return values;
        }
        let has = |form| values.iter().flatten().any(|v| v.form == form);
        // Units that can only be sizes, such as GB or Mi, say a bare B is
        // bytes, as in `free -h`'s 0B beside 1.5Gi.
        let fraction =
            (cells.iter().filter_map(Value::as_str)).any(|s| whole_b(trimmed(s)) == Some(false));
        let explicit = has(Form::Explicit) || has(Form::BinarySuffix) || (named && !fraction);
        let abbreviated = has(Form::DecimalSuffix);
        let zeros = values.iter().zip(cells).all(|(value, cell)| {
            is_gap(cell)
                || value.as_ref().is_some_and(|v| v.form == Form::ZeroBytes)
                || number_cell(cell) == Some(0.0)
        });
        for (value, cell) in values.iter_mut().zip(cells) {
            match value.as_ref().map(|size| size.form) {
                Some(Form::ByteSuffix) if !explicit => *value = None,
                Some(Form::ZeroBytes) if !explicit && !zeros => *value = None,
                None => {
                    if let Some(n) = number_cell(cell)
                        && (n == 0.0 || abbreviated)
                    {
                        let bytes = if n == 0.0 {
                            Some(0)
                        } else {
                            match cell {
                                Value::String(s) => rounded(trimmed(s), Scale::BYTES),
                                _ => rounded(&cell.to_string(), Scale::BYTES),
                            }
                        };
                        *value = bytes.map(|bytes| Size {
                            bytes,
                            form: Form::Bare,
                        });
                    }
                }
                _ => {}
            }
        }
        values
    }

    pub(super) fn doubt(values: &[Option<Size>], cells: &[Value]) -> Option<Doubt> {
        let sizes = || values.iter().flatten();
        let has = |forms: &[Form]| sizes().any(|v| forms.contains(&v.form));
        let (read_as, source, may_be) = if has(&[Form::Explicit, Form::BinarySuffix]) {
            return None;
        } else if has(&[Form::ByteSuffix]) {
            // Only the column's name made the B bytes.
            let (_, byte) = (values.iter().zip(cells))
                .find(|(v, _)| v.as_ref().is_some_and(|v| v.form == Form::ByteSuffix))?;
            let byte = trimmed(byte.as_str()?);
            let source = format!("with {byte} as bytes");
            (
                "file sizes",
                source,
                ("counts, with B as billions", "text labels"),
            )
        } else if has(&[Form::DecimalSuffix]) {
            let (_, size) = (values.iter().zip(cells))
                .find(|(v, _)| v.as_ref().is_some_and(|v| v.form == Form::DecimalSuffix))?;
            let source = format!("as in {}", trimmed(size.as_str()?));
            ("decimal file sizes", source, ("counts", "text labels"))
        } else {
            return None;
        };
        let (numbers, _) = read_numbers(cells);
        let sizes = (cells.iter().zip(&numbers).zip(values)).filter(|(_, v)| v.is_some());
        let (other, alternate) = if alike(sizes.map(|(read, _)| read)) {
            (may_be.0, "number")
        } else {
            (may_be.1, "string")
        };
        Some(Doubt::value(
            read_as,
            &source,
            other,
            "filesize",
            Some(alternate),
        ))
    }
}

/// The type that reads a size column's misfits as the rest are read, if
/// `filesize` doesn't. It reads `720p` as petabytes, which no type draws
/// beside sizes, and `1.2B` as bytes, though a fraction says billions, which
/// `number` reads if it reads all the values alike, as it does `1.5M` and
/// `1.2B`. A whole `569B` may be either. With a `unit` from the name, no
/// type reads a resolution or a fraction of a B as the rest, and the unit's
/// reads a whole B as well as any. None if `filesize`, or the unit's type,
/// reads them as the rest.
pub(super) fn instead(bytes: &[Option<f64>], cells: &[Value], unit: bool) -> Option<Instead> {
    let misfits = (cells.iter().zip(bytes))
        .filter(|(c, b)| b.is_none() && !is_gap(c))
        .filter_map(|(c, _)| c.as_str().map(trimmed));
    let (mut resolution, mut whole, mut fraction) = (false, false, false);
    for text in misfits {
        resolution |= is_resolution(text);
        match whole_b(text) {
            Some(true) => whole = true,
            Some(false) => fraction = true,
            None => {}
        }
    }
    if !(resolution || whole || fraction) {
        return None;
    }
    let (numbers, _) = read_numbers(cells);
    let alike = alike(cells.iter().zip(&numbers).filter(|(c, _)| !is_gap(c)));
    Some(match (resolution, fraction) {
        (true, _) => Instead::Nothing,
        (false, true) if alike && !unit => Instead::Type("number".to_owned()),
        (false, true) => Instead::Nothing,
        (false, false) if alike && !unit => Instead::Bytes,
        (false, false) => return None,
    })
}

/// Whether text is a resolution such as `720p` or `1080 p`.
fn is_resolution(text: &str) -> bool {
    matches!(grouped_decimal_prefix(text), Some((_, unit)) if unit.trim_start() == "p")
}

/// Whether text such as `569B` or `1.2B` is a whole number of B, if it's a
/// number other than zero with B after it and no space.
fn whole_b(text: &str) -> Option<bool> {
    let Some((number, "B" | "b")) = grouped_decimal_prefix(text) else {
        return None;
    };
    if !number.bytes().any(|b| b.is_ascii_digit() && b != b'0') {
        return None;
    }
    let decimals = number.split_once('.').map_or("", |(_, d)| d);
    Some(decimals.bytes().all(|b| b == b'0'))
}

/// Whether `--type number` reads these values alike: it multiplies every
/// suffix, as in `12.5k` and `2G`, or drops every one, as in `45g` and
/// `50g`, but not some of each, as in `1.5k` and `1.5g`.
fn alike<'a>(read: impl Iterator<Item = (&'a Value, &'a Option<f64>)>) -> bool {
    let (mut multiplied, mut dropped) = (false, false);
    for (cell, number) in read {
        if number.is_none() {
            return false;
        }
        if has_text_after(cell) {
            dropped = true;
        } else if number_cell(cell).is_none() {
            multiplied = true;
        }
    }
    !(multiplied && dropped)
}

/// A size with a unit. Explicit sizes take spellings that would be ambiguous
/// without `--type` or on a flag where a unit is expected.
pub(crate) fn parse(text: &str, explicit: bool) -> Option<Size> {
    if text.starts_with('+') {
        return None;
    }
    let (number, after) = grouped_decimal_prefix(text)?;
    let unit = after.trim_start_matches([' ', '\t']);
    // `720p` is far likelier a resolution than petabytes.
    if !explicit && unit == "p" {
        return None;
    }
    let (scale, form) = match unit {
        "B" | "b" => (
            Scale::BYTES,
            if unit != after {
                Form::Explicit
            } else if number.bytes().all(|b| matches!(b, b'0' | b'.' | b'-')) {
                Form::ZeroBytes
            } else {
                Form::ByteSuffix
            },
        ),
        _ if let Some((scale, binary)) = Scale::abbreviated_filesize(unit) => (
            scale,
            if binary {
                Form::BinarySuffix
            } else {
                Form::DecimalSuffix
            },
        ),
        _ => {
            if !explicit
                && matches!(
                    unit.as_bytes(),
                    [b'K' | b'M' | b'G' | b'T' | b'P' | b'E', b'b']
                )
            {
                return None;
            }
            (Scale::filesize(unit)?, Form::Explicit)
        }
    };
    Some(Size {
        bytes: rounded(number, scale)?,
        form,
    })
}

fn rounded(number: &str, scale: Scale) -> Option<i64> {
    let decimal = scale.decimal(number)?;
    if i64::from(decimal.exponent) + i64::try_from(decimal.digits.len()).ok()? < 0 {
        return Some(0);
    }
    let negative = decimal.negative;
    let mut total = WholeUnits::default();
    total.add(decimal)?;
    total.rounded(negative)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn fractional_bytes_and_limits_round_in_decimal() {
        for (text, expected) in [
            ("1.001kB", Some(1001)),
            ("1.5 B", Some(2)),
            ("-1.5 B", Some(-2)),
            ("9.223372036854775807 EB", Some(i64::MAX)),
            ("-9.223372036854775808 EB", Some(i64::MIN)),
            ("9.223372036854775808 EB", None),
        ] {
            assert_eq!(
                parse(text, false).map(|size| size.bytes),
                expected,
                "{text}"
            );
        }
    }

    proptest! {
        #[test]
        fn decimal_and_binary_sizes_round_trip(n in 0i64..1_000_000, fraction in 0i64..1000) {
            for (text, expected) in [
                (format!("{n}.{fraction:03}kB"), n * 1000 + fraction),
                (format!("{n}.{fraction:03} KiB"), n * 1024 + (fraction * 1024 + 500) / 1000),
            ] {
                prop_assert_eq!(parse(&text, false).map(|size| size.bytes), Some(expected), "{:?}", text);
            }
        }
    }
}
