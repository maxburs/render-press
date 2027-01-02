//! Choosing the flame chart's columns.

use std::cmp::Reverse;

use crate::kit::table::Places;
use crate::plan::pick::{Flag, LABELS, Picker, Rule};
use crate::plan::spans::{self, Ends};
use crate::plan::types::{Kind, TypedColumn};
use crate::plan::{Error, Zone, names};

use super::{Flags, Nesting, Role, Roles};

pub(super) fn choose(
    cols: &mut [TypedColumn],
    flags: &Flags,
    zone: &Zone,
    places: &Places,
) -> Result<Roles, Error> {
    let mut given = spans::time_flags(flags.start, flags.end, flags.duration);
    given.extend([
        Flag::new(Role::Name, "name", flags.name)
            .takes(LABELS, "a label")
            .as_written(),
        // Colors can come from any column, such as the name's.
        Flag::new(Role::Color, "color", flags.color)
            .takes(LABELS, "a label")
            .as_written()
            .shared(),
        Flag::new(Role::Id, "id", flags.id)
            .takes(LABELS, "an id")
            .as_written(),
        Flag::new(Role::Parent, "parent", flags.parent)
            .takes(LABELS, "an id")
            .as_written(),
        Flag::new(Role::Path, "path", flags.path)
            .takes(&[Kind::String, Kind::Nested, Kind::Mixed], "a list or text")
            .as_written(),
    ]);
    let settled = spans::settle("flamechart", cols, &given, zone, places)?;
    let cols = &*cols;
    let mut pick = Picker::new("flamechart", cols, &given)?;
    if flags.path.is_some() && (flags.id.is_some() || flags.parent.is_some()) {
        return Err(pick.fail("give --path, or --id and --parent, not both".to_owned()));
    }
    let is_length = |c: &TypedColumn| !c.text_quantity() || !is_path(&c.name);
    let (start, end) = spans::pick_times(&mut pick, cols, &settled, is_length)?;
    let Some(start) = start else {
        return Err(spans::no_start(&pick));
    };
    // Spans aren't state changes.
    if matches!(end, Ends::Changes) {
        return Err(pick.fail(
            "nothing to draw: no end or duration column; use --end or --duration".to_owned(),
        ));
    }
    let nest = choose_nesting(&mut pick, cols)?;
    let color = pick.first(Role::Color, &[spans::state()]);
    let name = choose_name(&mut pick, cols);
    Ok(Roles {
        start,
        end,
        name,
        nest,
        color,
        picked: pick.done(),
    })
}

/// The columns that nest the spans: an id and its parent's, whose names
/// match, or else a path.
fn choose_nesting(pick: &mut Picker<Role>, cols: &[TypedColumn]) -> Result<Nesting, Error> {
    let name_of = |i: usize| cols[i].name.as_str();
    let kinds = &[Kind::Empty, Kind::Number, Kind::String, Kind::Mixed];
    let ids = pick.matching(&Rule::of(kinds, "an ID").as_written());
    let id_for = |parent: usize| {
        let ids = || ids.iter().copied().filter(|&i| i != parent);
        ids()
            .find(|&i| is_parent_of(name_of(parent), name_of(i)))
            .or_else(|| ids().find(|&i| names::words(name_of(i)) == ["id"]))
    };
    let parents = || ids.iter().copied().filter(|&i| is_parent(name_of(i)));
    let given = |role| pick.given(role).first().copied();
    let (id_given, parent_given) = (given(Role::Id), given(Role::Parent));
    let (id, parent) = if let Some(path) = given(Role::Path) {
        return Ok(Nesting::Path(path));
    } else if let Some(parent) = parent_given {
        let id = id_given.or_else(|| id_for(parent)).ok_or_else(|| {
            pick.fail(format!(
                "no id column for --parent {}; use --id",
                name_of(parent)
            ))
        })?;
        (id, parent)
    } else if let Some(id) = id_given {
        let parent = parents()
            .find(|&i| is_parent_of(name_of(i), name_of(id)))
            .or_else(|| parents().next())
            .ok_or_else(|| {
                pick.fail(format!(
                    "no parent column for --id {}; use --parent",
                    name_of(id)
                ))
            })?;
        (id, parent)
    } else if let Some(pair) = parents().find_map(|parent| Some((id_for(parent)?, parent))) {
        pair
    } else {
        let path = Rule::of(
            &[Kind::String, Kind::Nested, Kind::Duration, Kind::Filesize],
            "a column",
        )
        .named(is_path, "a path")
        .that(|c| matches!(c.kind, Kind::String | Kind::Nested) || !c.fits() || c.text_quantity())
        .as_written();
        return pick.first(Role::Path, &[path]).map(Nesting::Path).ok_or_else(|| {
            pick.fail(
                "nothing to nest the spans by: no id and parent id columns, and no path; use --id and --parent, or --path, or try render timeline"
                    .to_owned(),
            )
        });
    };
    if id_given.is_none() {
        let why = if is_parent_of(name_of(parent), name_of(id)) {
            format!("an ID whose name matches {}", name_of(parent))
        } else {
            "a column named like an ID".to_owned()
        };
        pick.take(Role::Id, id, why);
    }
    if parent_given.is_none() {
        pick.take(
            Role::Parent,
            parent,
            "an ID named like a parent's".to_owned(),
        );
    }
    Ok(Nesting::Ids { id, parent })
}

/// The column of the spans' names. One named like a name, the plainest name
/// first, then the one with the most values, as `service_name` names fewer
/// spans than `operation_name`; else the label with the most values that
/// isn't a category, such as `type`.
fn choose_name(pick: &mut Picker<Role>, cols: &[TypedColumn]) -> Option<usize> {
    if let Some(&i) = pick.given(Role::Name).first() {
        return Some(i);
    }
    let name_of = |i: usize| cols[i].name.as_str();
    let label = Rule::of(&[Kind::String], "a label")
        .unless_named(names::is_state)
        .unless_named(names::is_id);
    let labels = pick.matching(&label);
    let labels = || labels.iter().copied();
    let named = pick.matching(&label.as_written()).into_iter();
    let named = named.filter(|&i| is_name(name_of(i))).max_by_key(|&i| {
        (
            names::words(name_of(i)).len() == 1,
            cols[i].distinct,
            Reverse(i),
        )
    });
    let fullest = || {
        labels()
            .filter(|&i| !is_category(name_of(i)) && !is_path(name_of(i)))
            .max_by_key(|&i| (cols[i].distinct, Reverse(i)))
    };
    let (name, why) = named.map(|i| (i, "text named like a name")).or_else(|| {
        Some((
            fullest()?,
            "text that could be a name, with the most different values",
        ))
    })?;
    pick.take(Role::Name, name, why.to_owned());
    Some(name)
}

/// Named like what a span is called: `name`, `title`, `label`, `step`,
/// `task`, `span`, `operation` or `function`, alone or in a longer name
/// such as `operationName`, but not a category such as `task_type`.
fn is_name(name: &str) -> bool {
    !is_category(name)
        && names::has_word(
            name,
            &[
                "name",
                "title",
                "label",
                "step",
                "task",
                "span",
                "operation",
                "op",
                "activity",
                "action",
                "function",
                "func",
                "frame",
                "method",
                "command",
                "cmd",
                "event",
                "target",
                "job",
                "stage",
            ],
        )
}

/// Named like a category: `type`, `kind`, `category`, `class`, `level`,
/// `group` or `tier`.
fn is_category(name: &str) -> bool {
    names::has_word(
        name,
        &[
            "type", "types", "kind", "kinds", "category", "class", "level", "group", "tier",
        ],
    )
}

/// Named like the id of a span's parent: `parent_id`, `parentId`, `parent`
/// or `parent_span_id`.
fn is_parent(name: &str) -> bool {
    names::has_word(name, &["parent"])
}

/// Whether `id` names the column a parent column points into: `span_id` or
/// `spanId` for `parent_span_id`, and `id` for `parent_id` or `parent`.
fn is_parent_of(parent: &str, id: &str) -> bool {
    let mut want: Vec<String> = names::words(parent)
        .into_iter()
        .filter(|w| w != "parent")
        .collect();
    if want.is_empty() {
        want.push("id".to_owned());
    }
    names::words(id) == want
}

/// Named like the path to a span: `path`, `stack`, `callstack` or
/// `frames`, alone or after `span`, `call`, `step` or `task`, but not a
/// file's path such as `log_path`.
fn is_path(name: &str) -> bool {
    let words = names::words(name);
    match words.as_slice() {
        [last] => ["path", "stack", "callstack", "frames"].contains(&last.as_str()),
        [first, last] => {
            ["span", "call", "stack", "step", "task", "node", "trace"].contains(&first.as_str())
                && ["path", "stack", "frames"].contains(&last.as_str())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_names_parents_and_paths() {
        for name in [
            "name",
            "title",
            "step",
            "operationName",
            "span_name",
            "task",
        ] {
            assert!(is_name(name), "{name}");
        }
        for name in ["type", "task_type", "spanKind", "result", "names_count"] {
            assert!(!is_name(name), "{name}");
        }
        for (parent, id) in [
            ("parent_id", "id"),
            ("parentId", "id"),
            ("parent", "id"),
            ("ParentID", "ID"),
            ("parent_span_id", "spanId"),
            ("parentName", "name"),
        ] {
            assert!(is_parent(parent), "{parent}");
            assert!(is_parent_of(parent, id), "{parent} → {id}");
        }
        assert!(!is_parent("apparent"));
        assert!(!is_parent_of("parent_span_id", "id"));
        for name in ["path", "stack", "call_stack", "spanPath", "frames"] {
            assert!(is_path(name), "{name}");
        }
        for name in ["log_path", "file_path", "paths", "url"] {
            assert!(!is_path(name), "{name}");
        }
    }
}
