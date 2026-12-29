//! What a plan reports about the table's columns: how each was used, the
//! ones ignored, and the warnings every chart starts with.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::times::Calendar;
use super::types::{Caveats, Kind, LeavesOut, TypedColumn, left_out, spelled};

/// How a chart used a column, from its own list of roles.
pub(crate) trait Role: Clone + PartialEq {
    /// The role of a column that wasn't used, and why.
    fn ignoring(why: String) -> Self;
    /// Why the column wasn't used, if it wasn't.
    fn ignored(&self) -> Option<&str>;
    /// The column holds the chart's times, so its times without an offset
    /// may have been read as local times.
    fn is_time(&self) -> bool;
    /// What's left out for a value that doesn't fit the column's type.
    fn leaves_out(&self) -> LeavesOut;
    /// The flag that draws a column of clocks as durations, if any.
    fn as_durations(column: &str) -> Option<String> {
        Some(spelled(column, "duration"))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ColumnUse<R> {
    pub(crate) column: String,
    pub(crate) kind: Kind,
    /// Read from text by type detection.
    pub(crate) converted: bool,
    /// What gave its kind, if its values didn't: `ms, from --type`, or `ms,
    /// from its name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) given: Option<String>,
    #[serde(rename = "use")]
    pub(crate) role: R,
    /// Why it was picked for its role, unless a flag named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) picked: Option<String>,
    /// It would have been picked if all its values fit its kind.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) skipped: bool,
    #[serde(default, skip_serializing_if = "Caveats::is_empty")]
    pub(crate) caveats: Caveats,
}

impl<R> ColumnUse<R> {
    pub(crate) fn new(c: &TypedColumn, role: R, picked: Option<String>) -> Self {
        ColumnUse {
            column: c.name.clone(),
            kind: c.kind,
            converted: c.converted,
            given: c.given.clone(),
            role,
            picked,
            skipped: false,
            caveats: c.caveats.clone(),
        }
    }
}

/// Each column not used, and why.
pub(crate) fn ignored<R: Role>(columns: &[ColumnUse<R>]) -> Vec<(&str, &str)> {
    columns
        .iter()
        .filter_map(|c| Some((c.column.as_str(), c.role.ignored()?)))
        .collect()
}

/// `ignored: a, b`, for `--verbose`, leaving out columns ignored for any of
/// the reasons in `unless`, and those with a warning.
pub(crate) fn ignored_info<R: Role>(columns: &[ColumnUse<R>], unless: &[&str]) -> Option<String> {
    let names: Vec<&str> = (columns.iter().filter(|c| !c.skipped))
        .filter(|c| c.role.ignored().is_some_and(|why| !unless.contains(&why)))
        .map(|c| c.column.as_str())
        .collect();
    (!names.is_empty()).then(|| format!("ignored: {}", names.join(", ")))
}

/// Adds the columns' types, those converted from text, those picked without
/// a flag, and those ignored, to `--explain`'s output.
pub(crate) fn explain_columns<R: Role>(out: &mut Map<String, Value>, columns: &[ColumnUse<R>]) {
    let join = |items: Vec<String>| items.join(", ");
    let types = columns.iter().map(|c| {
        let given = (c.given.as_ref()).map_or(String::new(), |how| format!(" ({how})"));
        if c.kind == Kind::Percent {
            let how = c.given.as_deref().unwrap_or("%");
            format!("{}: number ({how})", c.column)
        } else {
            format!("{}: {}{given}", c.column, c.kind.name())
        }
    });
    out.insert("types".into(), json!(join(types.collect())));
    let converted = columns.iter().filter(|c| c.converted);
    out.insert(
        "converted".into(),
        json!(join(converted.map(|c| c.column.clone()).collect())),
    );
    let reason = |(column, why): (&str, &str)| format!("{column} ({why})");
    let picked = columns
        .iter()
        .filter_map(|c| Some((c.column.as_str(), c.picked.as_deref()?)));
    out.insert("picked".into(), json!(join(picked.map(reason).collect())));
    let ignored = ignored(columns).into_iter();
    out.insert("ignored".into(), json!(join(ignored.map(reason).collect())));
}

/// The warnings every chart starts with, in this order: what reading the
/// input left out; that the local zone wasn't found; then for each column,
/// times read as local times, or that may pass midnight; what else its name
/// or values may mean; values left out as they don't fit its kind; words for
/// missing values; or why the column was left out when it would have been
/// picked.
pub(crate) fn column_warnings<R: Role>(
    input: &[String],
    calendar: &Calendar,
    columns: &[ColumnUse<R>],
) -> Vec<String> {
    let mut warnings = input.to_vec();
    warnings.extend(calendar.zone_warning());
    for c in columns {
        if c.role.is_time() {
            warnings.extend(calendar.local_warning(&c.column, c.caveats.local));
            warnings.extend(c.caveats.midnight_warning(&c.column));
        }
        let leaves_out = c.role.leaves_out();
        if leaves_out != LeavesOut::Nothing {
            let row = leaves_out == LeavesOut::Row;
            // A chart that can't draw durations has no use for the flag that
            // reads times as them.
            let doubt = (c.caveats.doubt.as_ref())
                .filter(|_| c.kind != Kind::Datetime || R::as_durations(&c.column).is_some());
            warnings.extend(doubt.map(|d| d.warning(&c.column)));
            let misfits = c.caveats.misfits.as_ref();
            warnings.extend(misfits.map(|m| m.warning(&c.column, c.kind, row)));
            let missing = c.caveats.missing.as_ref();
            warnings.extend(missing.map(|m| m.warning(&c.column)));
        }
        if c.skipped {
            warnings.extend(left_out(&c.column, c.kind, &c.caveats, R::as_durations));
        }
    }
    warnings
}
