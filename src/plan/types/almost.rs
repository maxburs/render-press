//! Columns kept as text, or read as mixed, by a few words among their
//! numbers or datetimes, and how to clean them.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Kind;
use super::datetime::parse_datetime;
use super::is_empty;
use super::number::parse_number;

/// The most words an [`Almost`] lists.
const WORDS_LISTED: usize = 3;

/// A column kept as text by a few words among numbers or datetimes, such as
/// Home Assistant's `unavailable`: most of its values are one kind, and the
/// rest are words without digits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Almost {
    /// [`Kind::Number`] or [`Kind::Datetime`].
    pub(crate) kind: Kind,
    /// Cells holding words.
    pub(crate) words: usize,
    /// The most common words, up to [`WORDS_LISTED`].
    pub(crate) listed: Vec<String>,
    /// There are more words than those listed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) more: bool,
    /// The column is [`Kind::Mixed`], as JSON numbers among strings are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) mixed: bool,
    /// Some cells are null, perhaps from records without the column.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) sparse: bool,
}

impl Almost {
    /// `state is text because 12 values aren't numbers: unavailable, unknown`.
    pub(crate) fn warning(&self, column: &str) -> String {
        let (because, listed) = self.because();
        format!("{column} {because}: {listed}")
    }

    /// The warning and how to empty the words, for an error's help.
    pub(super) fn help(&self, column: &str) -> String {
        let (because, listed) = self.because();
        let them = if self.words == 1 { "it" } else { "them" };
        format!(
            "{column} {because} ({listed}); empty {them} first, for example with `{}` in Nushell",
            self.cleanup(column)
        )
    }

    /// `is text because 12 values aren't numbers`, and the words listed.
    fn because(&self) -> (String, String) {
        let kind = self.kind.name();
        let is = if self.mixed { "mixed" } else { "text" };
        let because = if self.words == 1 {
            format!("is {is} because 1 value isn't a {kind}")
        } else {
            format!("is {is} because {} values aren't {kind}s", self.words)
        };
        // Quoted when they'd blur the list, as `"N/A, pending"` or `" "`.
        let mut listed: Vec<String> = self
            .listed
            .iter()
            .map(|w| {
                if w.contains(',') || w.trim() != w || w.chars().any(char::is_control) {
                    format!("{w:?}")
                } else {
                    w.clone()
                }
            })
            .collect();
        if self.more {
            listed.push("…".to_owned());
        }
        (because, listed.join(", "))
    }

    /// How to empty the words in Nushell: `update state { try { into float } }`.
    /// `into datetime` would read words such as `now` as times, so a
    /// datetime column's words are emptied by name, or as values without
    /// digits when there are more than are listed.
    fn cleanup(&self, column: &str) -> String {
        let bare = column.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && column
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');
        let mut path = if bare {
            column.to_owned()
        } else {
            format!("{column:?}")
        };
        if self.sparse {
            path.push('?');
        }
        match self.kind {
            Kind::Datetime if self.more => {
                format!("update {path} {{ try {{ if $in =~ '\\d' {{ $in }} }} }}")
            }
            Kind::Datetime => {
                let words: Vec<String> = self.listed.iter().map(|w| format!("{w:?}")).collect();
                format!(
                    "update {path} {{ if $in not-in [{}] {{ $in }} }}",
                    words.join(" ")
                )
            }
            _ => format!("update {path} {{ try {{ into float }} }}"),
        }
    }
}

/// Whether a text or mixed column is almost all one kind, as [`Almost`]
/// says: more values of that kind than words.
pub(super) fn almost(cells: &[Value], present: usize, mixed: bool) -> Option<Almost> {
    let (mut numbers, mut datetimes, mut words) = (0, 0, 0);
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for cell in cells.iter().filter(|c| !is_empty(c)) {
        match cell {
            Value::Number(_) => numbers += 1,
            Value::String(s) if parse_number(s).is_some() => numbers += 1,
            Value::String(s) if parse_datetime(s).is_some() => datetimes += 1,
            Value::String(s) if !s.bytes().any(|b| b.is_ascii_digit()) => {
                words += 1;
                if words * 2 >= present {
                    return None;
                }
                *counts.entry(s).or_default() += 1;
            }
            _ => return None,
        }
    }
    let kind = match (numbers, datetimes) {
        (n, 0) if n > words => Kind::Number,
        (0, d) if d > words => Kind::Datetime,
        _ => return None,
    };
    if words == 0 {
        return None;
    }
    let mut common: Vec<(&str, usize)> = counts.into_iter().collect();
    common.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    Some(Almost {
        kind,
        words,
        more: common.len() > WORDS_LISTED,
        listed: common
            .iter()
            .take(WORDS_LISTED)
            .map(|(w, _)| (*w).to_owned())
            .collect(),
        mixed,
        sparse: cells.iter().any(Value::is_null),
    })
}
