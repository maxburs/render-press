//! Values that don't fit the type their column was given.

use std::cmp::Reverse;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Kind, is_empty, label};
use crate::kit::table::Places;

/// The most values a [`Misfits`] lists, and the most characters of each.
const LISTED: usize = 3;
const LONGEST: usize = 30;

/// The values of a column that don't fit its type, which are gaps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Misfits {
    pub(crate) count: usize,
    /// Where the first is: `on line 4`.
    pub(crate) first: String,
    /// The most common, up to [`LISTED`].
    pub(crate) listed: Vec<String>,
    /// There are more than those listed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) more: bool,
}

/// What a chart leaves out for a value that doesn't fit, by the column's
/// role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LeavesOut {
    /// The whole row, which can't be placed without the value.
    Row,
    Value,
    /// Nothing: the chart doesn't use the column, or uses it as written.
    Nothing,
}

impl Misfits {
    /// The cells of a column that aren't empty but have no value.
    pub(super) fn of(values: &[Option<f64>], cells: &[Value], places: &Places) -> Option<Misfits> {
        let mut rows = (0..values.len())
            .filter(|&r| values[r].is_none() && !is_empty(&cells[r]))
            .peekable();
        let first = places.of(*rows.peek()?);
        let mut count = 0;
        // How many times each text comes, and the row it's first in.
        let mut texts: HashMap<String, (usize, usize)> = HashMap::new();
        for r in rows {
            count += 1;
            texts.entry(label(&cells[r])).or_insert((0, r)).0 += 1;
        }
        let mut common: Vec<(String, (usize, usize))> = texts.into_iter().collect();
        common.sort_by_key(|&(_, (times, row))| (Reverse(times), row));
        Some(Misfits {
            count,
            first,
            more: common.len() > LISTED,
            listed: common
                .into_iter()
                .take(LISTED)
                .map(|(text, _)| shorten(text))
                .collect(),
        })
    }

    /// `left out 1 row where day isn't a datetime, on line 4: 2026-13-45`,
    /// or `left out 3 values of load that aren't numbers, first on line 4:
    /// error, n/a`.
    pub(crate) fn warning(&self, column: &str, kind: Kind, row: bool) -> String {
        let (kind, count) = (kind.name(), self.count);
        let what = match (row, count) {
            (true, 1) => format!("1 row where {column} isn't a {kind}"),
            (true, _) => format!("{count} rows where {column} isn't a {kind}"),
            (false, 1) => format!("1 value of {column} that isn't a {kind}"),
            (false, _) => format!("{count} values of {column} that aren't {kind}s"),
        };
        format!("left out {what}, {}", self.place())
    }

    /// `on line 4: 2026-13-45`, or `first on line 4: error, n/a`.
    pub(super) fn place(&self) -> String {
        let first = if self.count == 1 { "" } else { "first " };
        format!("{first}{}: {}", self.first, list(&self.listed, self.more))
    }
}

fn shorten(text: String) -> String {
    if text.chars().count() <= LONGEST {
        return text;
    }
    let mut short: String = text.chars().take(LONGEST - 1).collect();
    short.push('…');
    short
}

/// Values joined with commas, quoted when they'd blur the list, as
/// `"N/A, pending"` or `" "`.
pub(super) fn list(values: &[String], more: bool) -> String {
    let mut listed: Vec<String> = values
        .iter()
        .map(|v| {
            if v.contains(',') || v.trim() != v || v.chars().any(char::is_control) {
                format!("{v:?}")
            } else {
                v.clone()
            }
        })
        .collect();
    if more {
        listed.push("…".to_owned());
    }
    listed.join(", ")
}
