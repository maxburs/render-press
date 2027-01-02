//! Choosing the flame chart's columns.

use std::cmp::Reverse;

use crate::kit::table::Places;
use crate::plan::pick::{Flag, LABELS, Picker, Rule};
use crate::plan::spans::{self, Ends};
use crate::plan::types::{Kind, Named, TypedColumn};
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
    let is_length = |c: &TypedColumn| !c.text_quantity() || !is_for_words(&c.name);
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
/// match, or else a path. Of each, columns of quantities such as `5m` come
/// last, as most are measurements.
fn choose_nesting(pick: &mut Picker<Role>, cols: &[TypedColumn]) -> Result<Nesting, Error> {
    let name_of = |i: usize| cols[i].name.as_str();
    let kinds = &[Kind::Empty, Kind::Number, Kind::String, Kind::Mixed];
    let id = Rule::of(kinds, "an ID").as_written().that(|c| !measures(c));
    let any = pick.matching(&id);
    let likely: Vec<usize> = (any.iter().copied())
        .filter(|&i| !cols[i].only_text_quantities())
        .collect();
    let id_in = |ids: &[usize], parent: usize| {
        let ids = || ids.iter().copied().filter(|&i| i != parent);
        ids()
            .find(|&i| is_parent_of(name_of(parent), name_of(i)))
            .or_else(|| ids().find(|&i| names::words(name_of(i)) == ["id"]))
    };
    let id_for = |parent: usize| id_in(&likely, parent).or_else(|| id_in(&any, parent));
    let parents = |ids: &[usize]| -> Vec<usize> {
        (ids.iter().copied())
            .filter(|&i| is_parent(name_of(i)))
            .collect()
    };
    let parent_for = |ids: &[usize], id: usize| {
        let parents = parents(ids);
        (parents.iter().copied())
            .find(|&i| is_parent_of(name_of(i), name_of(id)))
            .or_else(|| parents.first().copied())
    };
    let pair_in = |ids: &[usize]| {
        (parents(ids).into_iter()).find_map(|parent| Some((id_in(ids, parent)?, parent)))
    };
    let path = Rule::of(&[Kind::String, Kind::Nested], "a column")
        .named(is_path, "a path")
        .as_written();
    let words = path.clone().that(|c| !c.only_text_quantities());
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
        let parent = parent_for(&likely, id)
            .or_else(|| parent_for(&any, id))
            .ok_or_else(|| {
                pick.fail(format!(
                    "no parent column for --id {}; use --parent",
                    name_of(id)
                ))
            })?;
        (id, parent)
    } else if let Some(pair) = pair_in(&likely) {
        pair
    } else if let Some(path) = pick.first(Role::Path, &[words, path]) {
        return Ok(Nesting::Path(path));
    } else if let Some(pair) = pair_in(&any) {
        pair
    } else {
        return Err(pick.fail(
            "nothing to nest the spans by: no id and parent id columns, and no path; use --id and --parent, or --path, or try render timeline"
                .to_owned(),
        ));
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
/// isn't a category, such as `type`. Names such as `5m` count if no other text
/// is named like a name.
fn choose_name(pick: &mut Picker<Role>, cols: &[TypedColumn]) -> Option<usize> {
    if let Some(&i) = pick.given(Role::Name).first() {
        return Some(i);
    }
    let name_of = |i: usize| cols[i].name.as_str();
    let label = Rule::of(&[Kind::String], "a label")
        .unless_named(names::is_state)
        .unless_named(names::is_id)
        .unless_named(is_parent);
    let labels = pick.matching(&label);
    let labels = || labels.iter().copied();
    let named = pick.matching(
        &label
            .as_written()
            .that(|c| is_name(&c.name) && !measures(c)),
    );
    let named = named.into_iter().max_by_key(|&i| {
        (
            !cols[i].only_text_quantities(),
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

/// Whether a column holds only quantities, such as `5m`, and its name doesn't
/// say that they're names or IDs.
fn measures(c: &TypedColumn) -> bool {
    c.only_text_quantities() && !is_for_words(&c.name)
}

/// Named like an ID, a path or a name, so quantities in it are words: `id`,
/// `parent`, `step` or `span_name`, but not `parent_cost`, `step_time` or
/// `span_in_seconds`, nor `bytes_per_frame`, where the noun comes first.
fn is_for_words(name: &str) -> bool {
    let joins = [
        "per", "of", "for", "to", "in", "by", "at", "since", "until", "before", "after", "between",
    ];
    let words = names::words(name);
    let noun = (words.iter().map(String::as_str))
        .take_while(|word| !joins.contains(word))
        .last();
    let names_a_span = || noun.is_some_and(|word| is_name(word) || is_parent(word));
    let measured = names::is_length(name) || Named::of(name).is_some();
    !measured && (names::is_id(name) || is_path(name) || names_a_span())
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
        for name in ["id", "parent", "span_id", "step", "name_of_step", "path"] {
            assert!(is_for_words(name), "{name}");
        }
        for name in [
            "parent_cost",
            "step_time",
            "time_to_first_frame",
            "time_per_step",
            "percent_of_parent",
            "wait_for_parent",
            "span_in_seconds",
        ] {
            assert!(!is_for_words(name), "{name}");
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
