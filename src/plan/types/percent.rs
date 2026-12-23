//! Percentages keep their written scale: 45% is 45, not 0.45.

use serde_json::Value;

use super::number::{grouped_decimal_prefix, number_cell, parse_number};
use super::trimmed;

pub(crate) fn parse(text: &str) -> Option<f64> {
    let text = text.strip_suffix('%')?.trim_end_matches([' ', '\t']);
    if text.starts_with('+') {
        return None;
    }
    let (number, "") = grouped_decimal_prefix(text)? else {
        return None;
    };
    parse_number(number)
}

pub(super) fn cell(value: &Value, allow_bare: bool) -> Option<f64> {
    if let Some(percent) = value.as_str().and_then(|s| parse(trimmed(s))) {
        return Some(percent);
    }
    number_cell(value).filter(|v| allow_bare || *v == 0.0)
}
