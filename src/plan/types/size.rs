//! File sizes in decimal and binary units, including bare suffixes.

use serde_json::Value;

use super::names::Doubt;
use super::number::{WholeUnits, grouped_decimal_prefix, number_cell};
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
    pub(super) fn column(cells: &[Value]) -> Vec<Option<Size>> {
        let mut values: Vec<_> = cells
            .iter()
            .map(|cell| cell.as_str().and_then(|s| parse(trimmed(s), false)))
            .collect();
        if values.iter().all(Option::is_none) {
            return values;
        }
        let has = |form| values.iter().flatten().any(|v| v.form == form);
        let explicit = has(Form::Explicit);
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
        (sizes().any(|v| v.form == Form::DecimalSuffix)
            && !sizes().any(|v| {
                matches!(
                    v.form,
                    Form::Explicit | Form::BinarySuffix | Form::ByteSuffix
                )
            }))
        .then(|| {
            let (numbers, _) = super::number::read_numbers(cells);
            let counts_fit = values
                .iter()
                .zip(numbers)
                .all(|(size, number)| size.is_none() || number.is_some());
            let (other, alternate) = if counts_fit {
                ("counts", "number")
            } else {
                ("text labels", "string")
            };
            Doubt::value(
                "decimal file sizes",
                "as in 12.5k",
                other,
                "filesize",
                alternate,
            )
        })
    }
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

pub(crate) fn rounded(number: &str, scale: Scale) -> Option<i64> {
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
