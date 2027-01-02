//! Values that don't fit their column's kind, and words for missing ones.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::Hash;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::flag::nu_update;
use super::{Caveats, Kind, is_gap, is_missing, label, spelled, trimmed};
use crate::kit::table::Places;

/// The most values a [`Misfits`] or a [`Missing`] lists, and the most characters of each.
const LISTED: usize = 3;
const LONGEST: usize = 30;

/// The values of a column that don't fit its kind, which are gaps in one
/// given its type by `--type`. A chart leaves out any other column with
/// some.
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
    /// The type `--type` takes to draw the rest, if the column's name gave
    /// its unit: `ms`. Otherwise it's the kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    /// What the numbers are likelier to be, when most are out of a datetime's
    /// range in the unit the column's name gave: `milliseconds`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    likelier: Option<String>,
    /// The type to suggest in place of the unit's or kind's, which would
    /// read the values otherwise than the rest, as `filesize` reads `720p`
    /// as petabytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instead: Option<Instead>,
    /// What some of the values lack that the column's datetimes have: `a
    /// date`, as with `10:30` beside `2026-01-02T10:30`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lacks: Option<String>,
}

/// What `--type` takes to draw a column's misfits as the rest are read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) enum Instead {
    /// Another type: `number`.
    Type(String),
    /// No type does.
    Nothing,
    /// `filesize` does if a bare `B` is bytes, and `number` if it's
    /// billions, as `569B` may be beside `8.4K`.
    Bytes,
    /// `duration` reads them all, and `datetime` leaves them out, as with
    /// `45:10` beside `12:30`.
    Durations,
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

/// The words for missing values that a column of another kind can hold,
/// which are gaps in it, or the dates that stand for them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Missing {
    pub(crate) count: usize,
    /// The most common, up to [`LISTED`].
    pub(crate) listed: Vec<String>,
    /// There are more than those listed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) more: bool,
}

impl Missing {
    pub(super) fn of(cells: &[Value]) -> Option<Missing> {
        Missing::in_rows((0..cells.len()).filter(|&r| is_missing(&cells[r])), cells)
    }

    /// The cells in these rows, all of which stand for missing ones.
    pub(super) fn in_rows(rows: impl Iterator<Item = usize>, cells: &[Value]) -> Option<Missing> {
        let text = |r: usize| match &cells[r] {
            Value::String(s) => trimmed(s).to_owned(),
            cell => label(cell),
        };
        let common = Common::of(rows, text)?;
        Some(Missing {
            count: common.count,
            listed: common.listed,
            more: common.more,
        })
    }

    /// `temperature has 12 missing values: unavailable, unknown`.
    pub(crate) fn warning(&self, column: &str) -> String {
        let s = if self.count == 1 { "" } else { "s" };
        let listed = list(&self.listed, self.more);
        format!("{column} has {} missing value{s}: {listed}", self.count)
    }

    /// `finished_at has 3 placeholder dates, read as empty: 0001-01-01`.
    pub(crate) fn placeholders_warning(&self, column: &str) -> String {
        let s = if self.count == 1 { "" } else { "s" };
        let listed = list(&self.listed, self.more);
        format!(
            "{column} has {} placeholder date{s}, read as empty: {listed}",
            self.count
        )
    }
}

impl Misfits {
    /// The cells of a column that have no value of its kind, but aren't
    /// empty or a word for a missing value.
    pub(super) fn of(values: &[Option<f64>], cells: &[Value], places: &Places) -> Option<Misfits> {
        let misfit = |&r: &usize| values[r].is_none() && !is_gap(&cells[r]);
        Misfits::in_rows((0..values.len()).filter(misfit), cells, places)
    }

    /// The cells in these rows, none of which has a value.
    pub(super) fn in_rows(
        rows: impl Iterator<Item = usize>,
        cells: &[Value],
        places: &Places,
    ) -> Option<Misfits> {
        let mut rows = rows.peekable();
        let first = places.of(*rows.peek()?);
        let common = Common::of(rows, |r| label(&cells[r]))?;
        Some(Misfits {
            count: common.count,
            first,
            listed: common.listed,
            more: common.more,
            unit: None,
            likelier: None,
            instead: None,
            lacks: None,
        })
    }

    /// Sets the unit, when the column's name gave it: the type `--type`
    /// takes for it, or what the numbers are likelier to be, with its type.
    pub(super) fn set_unit(&mut self, unit: &str, likelier: Option<(&str, &str)>) {
        self.likelier = likelier.map(|(unit, _)| unit.to_owned());
        let unit = likelier.map_or(unit, |(_, name)| name);
        self.unit = Some(unit.to_owned());
    }

    /// What one of the values isn't, or with an `s`, what they aren't. In a
    /// column named with a unit, they're numbers before they're durations or
    /// sizes: `1.5s` isn't one.
    fn noun(&self, kind: Kind, s: &str) -> String {
        let name = match kind {
            Kind::Duration | Kind::Filesize if self.unit.is_some() => Kind::Number.name(),
            _ => kind.name(),
        };
        let with = self.lacks.as_ref().map(|what| format!(" with {what}"));
        format!("{name}{s}{}", with.unwrap_or_default())
    }

    pub(super) fn set_lacks(&mut self, what: Option<&str>) {
        self.lacks = what.map(str::to_owned);
    }

    pub(super) fn set_instead(&mut self, instead: Instead) {
        self.instead = Some(instead);
    }

    /// What a flag to add does, and the flag: `to draw the rest` and `--type
    /// day=datetime`. None if no type draws them as the rest are read.
    pub(crate) fn fix(&self, column: &str, kind: Kind) -> Option<(String, String)> {
        let name = match &self.instead {
            Some(Instead::Nothing) => return None,
            Some(Instead::Bytes) => {
                let (bytes, billions) = (spelled(column, "filesize"), spelled(column, "number"));
                return Some((
                    "if B is bytes".to_owned(),
                    format!("{bytes}; if billions, {billions}"),
                ));
            }
            Some(Instead::Durations) => {
                let (durations, times) = (spelled(column, "duration"), spelled(column, "datetime"));
                return Some((
                    "if they're durations".to_owned(),
                    format!("{durations}; if times of day, {times}"),
                ));
            }
            Some(Instead::Type(name)) => name.as_str(),
            None => self.unit.as_deref().unwrap_or(kind.name()),
        };
        let what = match &self.likelier {
            Some(unit) => format!("is the unit right? For {unit}"),
            None => "to draw the rest".to_owned(),
        };
        Some((what, spelled(column, name)))
    }

    /// `left out 1 row where day isn't a datetime, on line 4: 2026-13-45`,
    /// or `left out 3 values of load that aren't numbers, first on line 4:
    /// error, n/a`.
    pub(crate) fn warning(&self, column: &str, kind: Kind, row: bool) -> String {
        let (one, all, count) = (self.noun(kind, ""), self.noun(kind, "s"), self.count);
        let what = match (row, count) {
            (true, 1) => format!("1 row where {column} isn't a {one}"),
            (true, _) => format!("{count} rows where {column} isn't a {one}"),
            (false, 1) => format!("1 value of {column} that isn't a {one}"),
            (false, _) => format!("{count} values of {column} that aren't {all}"),
        };
        format!("left out {what}, {}", self.place())
    }

    /// `1 value isn't a datetime`, or `3 values aren't datetimes`.
    pub(crate) fn why(&self, kind: Kind) -> String {
        if self.count == 1 {
            format!("1 value isn't a {}", self.noun(kind, ""))
        } else {
            format!("{} values aren't {}", self.count, self.noun(kind, "s"))
        }
    }

    /// `1 value that isn't a datetime`, or `3 values that aren't datetimes`.
    pub(crate) fn that(&self, kind: Kind) -> String {
        if self.count == 1 {
            format!("1 value that isn't a {}", self.noun(kind, ""))
        } else {
            format!("{} values that aren't {}", self.count, self.noun(kind, "s"))
        }
    }

    /// `on line 4: 2026-13-45`, or `first on line 4: error, n/a`.
    pub(crate) fn place(&self) -> String {
        let first = if self.count == 1 { "" } else { "first " };
        format!("{first}{}: {}", self.first, list(&self.listed, self.more))
    }
}

/// Why a chart left out a column it would have picked, and on a second line
/// how to draw it: `day was left out: 1 value isn't a datetime, on line 4:
/// 2026-13-45.` and `To draw the rest: --type day=datetime`.
pub(crate) fn left_out(column: &str, kind: Kind, caveats: &Caveats) -> Option<String> {
    if caveats.mix {
        let update = nu_update(column, "into string", caveats.sparse, false);
        let flag = spelled(column, "ms");
        return Some(format!(
            "{column} was left out: it has a mix of types in Nushell.\n\
             To draw it: `{update}`, and give its type, as in {flag}"
        ));
    }
    if let Some(clock) = &caveats.time_of_day {
        let times = spelled(column, "datetime");
        let durations = spelled(column, "duration");
        return Some(format!(
            "{column} was left out: it has times with no date, as in {clock}.\n\
             If they're times of day, add {times}; if durations, {durations}"
        ));
    }
    if let Some(month) = &caveats.month {
        return Some(format!(
            "{column} was left out: its months have no day, as in {month}.\n\
             For a time axis, add one, as in {month}-01"
        ));
    }
    let misfits = caveats.misfits.as_ref()?;
    let place = misfits.place();
    let end = if place.ends_with('…') { "" } else { "." };
    let left_out = format!("{column} was left out: {}, {place}{end}", misfits.why(kind));
    let Some((what, flag)) = misfits.fix(column, kind) else {
        return Some(left_out);
    };
    let what = what[..1].to_uppercase() + &what[1..];
    Some(format!("{left_out}\n{what}: {flag}"))
}

/// The values in some rows of a column: how many there are, and the most
/// common, up to [`LISTED`].
struct Common {
    count: usize,
    listed: Vec<String>,
    more: bool,
}

impl Common {
    fn of<T: Eq + Hash + Into<String>>(
        rows: impl Iterator<Item = usize>,
        text: impl Fn(usize) -> T,
    ) -> Option<Common> {
        let mut count = 0;
        // How many times each text comes, and the row it's first in.
        let mut texts: HashMap<T, (usize, usize)> = HashMap::new();
        for r in rows {
            count += 1;
            texts.entry(text(r)).or_insert((0, r)).0 += 1;
        }
        let mut common: Vec<(T, (usize, usize))> = texts.into_iter().collect();
        common.sort_by_key(|&(_, (times, row))| (Reverse(times), row));
        (count > 0).then(|| Common {
            count,
            more: common.len() > LISTED,
            listed: common
                .into_iter()
                .take(LISTED)
                .map(|(text, _)| shorten(text.into()))
                .collect(),
        })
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
fn list(values: &[String], more: bool) -> String {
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
