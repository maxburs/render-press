//! What a plan reports about the table's columns: how each was used, the
//! ones ignored, and the warnings every chart starts with.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::Zone;
use super::times::{local_warning, zone_warning};
use super::types::{Caveats, Kind, LeavesOut, TypedColumn};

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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ColumnUse<R> {
    pub(crate) column: String,
    pub(crate) kind: Kind,
    /// Read from text by type detection.
    pub(crate) converted: bool,
    /// How `--type` gave its kind, if it did: `ms, from --type`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) given: Option<String>,
    #[serde(rename = "use")]
    pub(crate) role: R,
    /// Why it was picked for its role, unless a flag named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) picked: Option<String>,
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
/// the reasons in `unless`.
pub(crate) fn ignored_info<R: Role>(columns: &[ColumnUse<R>], unless: &[&str]) -> Option<String> {
    let names: Vec<&str> = ignored(columns)
        .into_iter()
        .filter(|(_, why)| !unless.contains(why))
        .map(|(c, _)| c)
        .collect();
    (!names.is_empty()).then(|| format!("ignored: {}", names.join(", ")))
}

/// Adds the columns' types, those converted from text, those picked without
/// a flag, and those ignored, to `--explain`'s output.
pub(crate) fn explain_columns<R: Role>(out: &mut Map<String, Value>, columns: &[ColumnUse<R>]) {
    let join = |items: Vec<String>| items.join(", ");
    let types = columns.iter().map(|c| {
        let given = (c.given.as_ref()).map_or(String::new(), |how| format!(" ({how})"));
        format!("{}: {}{given}", c.column, c.kind.name())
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
/// times read as local times in `zone` or on today's date, values left out
/// as they don't fit its type, and, as `almost` says, whether it's worth a
/// warning that it was kept as text.
pub(crate) fn column_warnings<R: Role>(
    input: &[String],
    zone: Option<&Zone>,
    columns: &[ColumnUse<R>],
    almost: impl Fn(&str, &Caveats) -> Option<String>,
) -> Vec<String> {
    let mut warnings = input.to_vec();
    warnings.extend(zone_warning(zone));
    for c in columns {
        if c.role.is_time() {
            warnings.extend(local_warning(&c.column, c.caveats.local, zone));
            warnings.extend(c.caveats.today.as_ref().map(|t| t.warning(&c.column)));
        }
        let leaves_out = c.role.leaves_out();
        if let Some(misfits) = &c.caveats.misfits
            && leaves_out != LeavesOut::Nothing
        {
            let row = leaves_out == LeavesOut::Row;
            warnings.push(misfits.warning(&c.column, c.kind, row));
        }
        warnings.extend(almost(&c.column, &c.caveats));
    }
    warnings
}
