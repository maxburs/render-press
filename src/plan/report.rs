//! What a plan reports about the table's columns: how each was used, the
//! ones ignored, and the warnings every chart starts with.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::times::Calendar;
use super::types::{Caveats, Kind, LeavesOut, TypedColumn, left_out};

/// How a chart used a column, from its own list of roles.
pub(crate) trait Role: Clone + PartialEq {
    /// The role of a column that wasn't used, and why.
    fn ignoring(why: String) -> Self;
    /// Why the column wasn't used, if it wasn't.
    fn ignored(&self) -> Option<&str>;
    /// The flag that names columns for it, without its dashes, if it's used.
    fn flag(&self) -> Option<&'static str>;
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
    /// What gave its kind, if its values didn't: `ms, from --type`, or `ms,
    /// from its name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) given: Option<String>,
    #[serde(rename = "use")]
    pub(crate) role: R,
    /// Why it was picked for its role, unless a flag named it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) picked: Option<String>,
    /// Another role a flag named it for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) also: Option<R>,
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
            also: None,
            skipped: false,
            caveats: c.caveats.clone(),
        }
    }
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

/// Each column for `--explain`: its type, each flag it's used for and why,
/// or why it isn't used.
pub(crate) fn explain_columns<R: Role>(columns: &[ColumnUse<R>]) -> Value {
    let explain = |c: &ColumnUse<R>| {
        let given = c.given.as_deref();
        let ty = match (c.kind, given) {
            (Kind::Percent, _) => format!("number ({})", given.unwrap_or("%")),
            (kind, Some(given)) => format!("{} ({given})", kind.name()),
            (kind, None) => kind.name().to_owned(),
        };
        let from_flag = |flag: &str| format!("from --{flag}");
        let mut uses = Map::new();
        if let Some(flag) = c.role.flag() {
            let why = c.picked.clone().unwrap_or_else(|| from_flag(flag));
            uses.insert(flag.into(), json!(why));
        }
        if let Some(flag) = c.also.as_ref().and_then(Role::flag) {
            uses.insert(flag.into(), json!(from_flag(flag)));
        }
        debug_assert!(
            uses.is_empty() == c.role.ignored().is_some(),
            "{} is neither used nor ignored, or both",
            c.column
        );
        let mut column = json!({"name": c.column, "type": ty, "use": uses});
        if let Some(why) = c.role.ignored() {
            column["unused"] = json!(why);
        }
        column
    };
    columns.iter().map(explain).collect()
}

/// The most names `--explain` lists of what's left out, or of colors.
pub(crate) const MOST_LISTED: usize = 100;

/// The names of things left out or added: the first [`MOST_LISTED`], and how
/// many more there are.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Names {
    listed: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    more: usize,
}

impl Names {
    /// The names of `count` things, making only those it lists.
    pub(crate) fn new<S: Into<String>>(count: usize, names: impl Iterator<Item = S>) -> Self {
        let listed: Vec<String> = names.take(MOST_LISTED).map(Into::into).collect();
        let more = count - listed.len();
        Names { listed, more }
    }

    /// These, then `count` more.
    pub(crate) fn and<S: Into<String>>(self, count: usize, names: impl Iterator<Item = S>) -> Self {
        let total = self.listed.len() + self.more + count;
        let listed = self.listed.into_iter();
        Names::new(total, listed.chain(names.map(Into::into)))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.listed.is_empty()
    }

    /// Adds them to `--explain`'s output, if there are any, and how many it
    /// doesn't list.
    pub(crate) fn explain(&self, key: &str, out: &mut Map<String, Value>) {
        if !self.is_empty() {
            out.insert(key.into(), json!(self.listed));
        }
        if self.more > 0 {
            out.insert(format!("{key}_not_listed"), json!(self.more));
        }
    }
}

pub(crate) fn is_zero(n: &usize) -> bool {
    *n == 0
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
            let placeholders = c.caveats.placeholders.as_ref();
            warnings.extend(placeholders.map(|p| p.placeholders_warning(&c.column)));
        }
        let leaves_out = c.role.leaves_out();
        if leaves_out != LeavesOut::Nothing {
            let row = leaves_out == LeavesOut::Row;
            let doubt = c.caveats.doubt.as_ref();
            warnings.extend(doubt.map(|d| d.warning(&c.column)));
            let misfits = c.caveats.misfits.as_ref();
            warnings.extend(misfits.map(|m| m.warning(&c.column, c.kind, row)));
            let missing = c.caveats.missing.as_ref();
            warnings.extend(missing.map(|m| m.warning(&c.column)));
        }
        if c.skipped {
            warnings.extend(left_out(&c.column, c.kind, &c.caveats));
        }
    }
    warnings
}
