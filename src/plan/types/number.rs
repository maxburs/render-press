//! Reading numbers.

use std::collections::HashMap;

use serde_json::Value;

use super::trimmed;

pub(super) fn number_cell(cell: &Value) -> Option<f64> {
    match cell {
        Value::Number(n) => n.as_f64().filter(|v| v.is_finite()),
        Value::String(s) => parse_number(trimmed(s)),
        _ => None,
    }
}

pub(super) fn is_integer(cell: &Value) -> bool {
    match cell {
        Value::Number(n) => n.is_i64() || n.is_u64(),
        Value::String(s) => parse_number(trimmed(s)).is_some() && is_whole(s),
        _ => false,
    }
}

/// Whether a valid number is written as a whole one.
fn is_whole(number: &str) -> bool {
    !number.contains(['.', 'e', 'E'])
}

/// A decimal number, with optional comma groups and exponent.
pub(crate) fn parse_number(s: &str) -> Option<f64> {
    let (number, "") = split_number(s)? else {
        return None;
    };
    let parsed = if number.contains(',') {
        number.replace(',', "").parse::<f64>()
    } else {
        number.parse::<f64>()
    };
    parsed.ok().filter(|v| v.is_finite())
}

/// The number `s` starts with, as long as it can be, and the text after it:
/// `21.5` and ` °C`.
fn split_number(s: &str) -> Option<(&str, &str)> {
    let (mantissa, rest) = grouped_decimal_prefix(s)?;
    let b = rest.as_bytes();
    if matches!(b.first(), Some(b'e' | b'E')) {
        let start = 1 + usize::from(matches!(b.get(1), Some(b'-' | b'+')));
        let digits = b[start..].iter().take_while(|b| b.is_ascii_digit()).count();
        if digits > 0 {
            return Some(s.split_at(mantissa.len() + start + digits));
        }
    }
    Some((mantissa, rest))
}

pub(super) fn decimal_prefix(s: &str) -> Option<(&str, &str)> {
    decimal(s, false)
}

pub(super) fn grouped_decimal_prefix(s: &str) -> Option<(&str, &str)> {
    decimal(s, true)
}

fn decimal(s: &str, grouped: bool) -> Option<(&str, &str)> {
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'-' | b'+')));
    let start = i;
    let digits = |i: &mut usize| {
        let start = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        *i - start
    };
    let whole = digits(&mut i);
    if grouped && b.get(i) == Some(&b',') {
        if !(1..=3).contains(&whole) || b[start] == b'0' {
            return None;
        }
        while b.get(i) == Some(&b',') {
            i += 1;
            if digits(&mut i) != 3 {
                return None;
            }
        }
    }
    let mut fraction = 0;
    if b.get(i) == Some(&b'.') {
        i += 1;
        fraction = digits(&mut i);
    }
    if whole == 0 && fraction == 0 {
        return None;
    }
    Some(s.split_at(i))
}

/// Adds magnitudes in a base unit before rounding, without going through a float.
#[derive(Default)]
pub(super) struct WholeUnits {
    whole: u64,
    fraction: Vec<u8>,
}

impl WholeUnits {
    pub(super) fn add(&mut self, number: Decimal) -> Option<()> {
        let mut place = number.exponent;
        let mut whole = 0u64;
        for digit in number.digits.into_iter().rev() {
            if digit != 0 {
                if place < 0 {
                    let i = usize::try_from(-1 - place).ok()?;
                    if self.fraction.len() <= i {
                        self.fraction.resize(i + 1, 0);
                    }
                    self.fraction[i] = self.fraction[i].checked_add(digit)?;
                } else {
                    whole = whole
                        .checked_add(10u64.checked_pow(place as u32)?.checked_mul(digit.into())?)?;
                }
            }
            place = place.checked_add(1)?;
        }
        self.whole = self.whole.checked_add(whole)?;
        Some(())
    }

    pub(super) fn rounded(self, negative: bool) -> Option<i64> {
        let mut carry = 0;
        let mut tenths = 0;
        for digit in self.fraction.into_iter().rev() {
            let sum = digit + carry;
            carry = sum / 10;
            tenths = sum % 10;
        }
        let magnitude = self
            .whole
            .checked_add(u64::from(carry + u8::from(tenths >= 5)))?;
        let signed = i128::from(magnitude);
        i64::try_from(if negative { -signed } else { signed }).ok()
    }
}

/// A valid number as its digits, most significant first, times 10 to the
/// `exponent`.
pub(crate) struct Decimal {
    pub(crate) negative: bool,
    pub(crate) digits: Vec<u8>,
    pub(crate) exponent: i32,
}

impl Decimal {
    /// `None` if the exponent is too large to hold.
    pub(crate) fn new(number: &str) -> Option<Decimal> {
        let (mantissa, exponent) = match number.find(['e', 'E']) {
            Some(i) => (&number[..i], number[i + 1..].parse::<i32>().ok()?),
            None => (number, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        Some(Decimal {
            negative: mantissa.starts_with('-'),
            digits: whole
                .bytes()
                .chain(fraction.bytes())
                .filter(u8::is_ascii_digit)
                .map(|b| b - b'0')
                .collect(),
            exponent: exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?,
        })
    }

    /// The number times `times`, exactly.
    pub(crate) fn times(mut self, times: u64) -> Decimal {
        if times == 1 {
            return self;
        }
        // Least significant first.
        let mut product = Vec::new();
        let mut carry = 0u128;
        for digit in self.digits.iter().rev() {
            let v = u128::from(*digit) * u128::from(times) + carry;
            product.push((v % 10) as u8);
            carry = v / 10;
        }
        while carry > 0 {
            product.push((carry % 10) as u8);
            carry /= 10;
        }
        product.reverse();
        self.digits = product;
        self
    }
}

/// A number and any text after it, as `--type` reads them.
struct Written<'a> {
    value: f64,
    whole: bool,
    text: &'a str,
}

/// Reads a number and the text after it: a letter that multiplies it, as in
/// `12.5k`, or other text. A digit before any letter, as in `1,234` and
/// `2026-12-22`, means the number goes on in a way this can't read, so
/// dropping the text would change its value.
fn written(s: &str) -> Option<Written<'_>> {
    let (number, after) = split_number(s.trim())?;
    if after.starts_with(',')
        || matches!(after.as_bytes(), [b'e' | b'E', b'+' | b'-' | b',', ..])
        || (matches!(number.trim_start_matches(['+', '-']), "0")
            && match after.as_bytes() {
                [b'x' | b'X', d, ..] => d.is_ascii_hexdigit(),
                [b'o' | b'O', d, ..] => matches!(d, b'0'..=b'7'),
                [b'b' | b'B', d, ..] => matches!(d, b'0' | b'1'),
                _ => false,
            })
    {
        return None;
    }
    let text = after.trim_start();
    let first = text.chars().find(|c| c.is_alphanumeric());
    if first.is_some_and(char::is_numeric) {
        return None;
    }
    let power = match text {
        "k" | "K" => 3,
        "M" => 6,
        "G" => 9,
        // After a space, `B` is bytes.
        "B" if after == "B" => 9,
        "T" => 12,
        _ => {
            return Some(Written {
                value: parse_number(number)?,
                whole: is_whole(number),
                text,
            });
        }
    };
    let value = crate::plan::units::scaled(number, (power, 1))?;
    Some(Written {
        value,
        whole: value.fract() == 0.0,
        text: "",
    })
}

/// Reads a column as `--type`'s `number` does, and whether every value is
/// whole. The text after numbers is dropped if it's the same in more than
/// half of the values that have any; a value with other text doesn't fit.
pub(super) fn read_numbers(cells: &[Value]) -> (Vec<Option<f64>>, bool) {
    let written: Vec<Option<Written>> = cells
        .iter()
        .map(|cell| match cell {
            Value::String(s) => written(s),
            _ => Some(Written {
                value: number_cell(cell)?,
                whole: is_integer(cell),
                text: "",
            }),
        })
        .collect();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in written.iter().flatten().filter(|w| !w.text.is_empty()) {
        *counts.entry(w.text).or_default() += 1;
    }
    let texts: usize = counts.values().sum();
    let dropped = counts.into_iter().find(|&(_, n)| n * 2 > texts);
    let dropped = dropped.map_or("", |(text, _)| text);
    let mut whole = true;
    let values = written
        .into_iter()
        .map(|w| {
            let w = w.filter(|w| w.text.is_empty() || w.text == dropped)?;
            whole &= w.whole;
            Some(w.value)
        })
        .collect();
    (values, whole)
}

/// Whether a value is a number with text after it that [`read_numbers`]
/// could drop.
pub(super) fn has_text_after(cell: &Value) -> bool {
    let written = cell.as_str().and_then(written);
    written.is_some_and(|w| !w.text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_pattern() {
        for (s, v) in [
            ("41", 41.0),
            ("-1.5", -1.5),
            ("+.5", 0.5),
            ("2.", 2.0),
            ("1e3", 1000.0),
        ] {
            assert_eq!(parse_number(s), Some(v), "{s}");
        }
        for s in ["", ".", "1,00", "1e", "nan", "inf", "0x10", " 1", "1.2.3"] {
            assert_eq!(parse_number(s), None, "{s}");
        }
    }

    #[test]
    fn grouping_requires_three_digits_after_a_nonzero_first_group() {
        for (text, number) in [
            ("1,234", 1234.0),
            ("-12,345,678.9", -12_345_678.9),
            ("+80,443", 80443.0),
            ("1,234.", 1234.0),
        ] {
            assert_eq!(parse_number(text), Some(number), "{text}");
        }
        for text in [
            "1,2,3",
            "0,125",
            "01,234",
            "1234,567",
            "1,2345",
            "1,234,1000",
            "1,234.5,6",
        ] {
            assert_eq!(parse_number(text), None, "{text}");
        }
    }
}
