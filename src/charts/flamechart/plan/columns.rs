//! Choosing the flame chart's columns.

use std::cmp::Reverse;

use crate::plan::columns::Columns;
use crate::plan::spans::{self, Ends, GivenTimes};
use crate::plan::typed::{Kind, TypedColumn};
use crate::plan::{Error, names};

use super::{Flags, Nesting, Roles};

pub(super) fn choose(cols: &[TypedColumn], flags: &Flags) -> Result<Roles, Error> {
    let columns = Columns::new("flamechart", cols);
    let fail = |message: String| columns.fail(message);
    let start_given = columns.find_given(flags.start)?;
    let end_given = columns.find_given(flags.end)?;
    let duration_given = columns.find_given(flags.duration)?;
    let name_given = columns.find_given(flags.name)?;
    let color_given = columns.find_given(flags.color)?;
    let id_given = columns.find_given(flags.id)?;
    let parent_given = columns.find_given(flags.parent)?;
    let path_given = columns.find_given(flags.path)?;
    if end_given.is_some() && duration_given.is_some() {
        return Err(fail("give --end or --duration, not both".to_owned()));
    }
    if path_given.is_some() && (id_given.is_some() || parent_given.is_some()) {
        return Err(fail(
            "give --path, or --id and --parent, not both".to_owned(),
        ));
    }
    // Colors can come from any column, such as the name's.
    let given: Vec<usize> = [
        start_given,
        end_given,
        duration_given,
        name_given,
        id_given,
        parent_given,
        path_given,
    ]
    .into_iter()
    .flatten()
    .collect();
    columns.given_once(given.iter().copied())?;

    let times = spans::check_times(cols, start_given, end_given, duration_given, &fail)?;
    let kind = |i: usize| cols[i].kind;
    for (flag, i, what) in [
        ("name", name_given, "a label"),
        ("color", color_given, "a label"),
        ("id", id_given, "an id"),
        ("parent", parent_given, "an id"),
    ] {
        if let Some(i) = i
            && kind(i) == Kind::Nested
        {
            return Err(fail(format!(
                "--{flag} {} is a nested column, not {what}",
                cols[i].name
            )));
        }
    }
    if let Some(i) = path_given
        && !matches!(kind(i), Kind::String | Kind::Nested | Kind::Mixed)
    {
        return Err(fail(format!(
            "--path {} is {}, not a list or text",
            cols[i].name,
            spans::a_kind(&cols[i])
        )));
    }

    let (start, end) = choose_times(cols, &times, &given, &fail)?;
    let end_col = end.column();
    let all = || 0..cols.len();
    let open = |i: usize| !given.contains(&i) && i != start && Some(i) != end_col;
    let id_like = |i: usize| {
        !matches!(
            kind(i),
            Kind::Nested | Kind::Datetime | Kind::Duration | Kind::Filesize | Kind::Bool
        )
    };
    let name_of = |i: usize| cols[i].name.as_str();
    let id_for = |parent: usize| {
        let ids = || all().filter(|&i| i != parent && open(i) && id_like(i));
        ids()
            .find(|&i| is_parent_of(name_of(parent), name_of(i)))
            .or_else(|| ids().find(|&i| names::words(name_of(i)) == ["id"]))
    };
    let parents = |id: Option<usize>| {
        all().filter(move |&i| Some(i) != id && open(i) && id_like(i) && is_parent(name_of(i)))
    };
    let nest = if let Some(path) = path_given {
        Nesting::Path(path)
    } else if let Some(parent) = parent_given {
        let id = id_given.or_else(|| id_for(parent)).ok_or_else(|| {
            fail(format!(
                "no id column for --parent {}; use --id",
                name_of(parent)
            ))
        })?;
        Nesting::Ids { id, parent }
    } else if let Some(id) = id_given {
        let parent = parents(Some(id))
            .find(|&i| is_parent_of(name_of(i), name_of(id)))
            .or_else(|| parents(Some(id)).next())
            .ok_or_else(|| {
                fail(format!(
                    "no parent column for --id {}; use --parent",
                    name_of(id)
                ))
            })?;
        Nesting::Ids { id, parent }
    } else if let Some((id, parent)) =
        parents(None).find_map(|parent| id_for(parent).map(|id| (id, parent)))
    {
        Nesting::Ids { id, parent }
    } else {
        let path = all().find(|&i| {
            open(i) && matches!(kind(i), Kind::String | Kind::Nested) && is_path(name_of(i))
        });
        Nesting::Path(path.ok_or_else(|| {
            fail(
                "nothing to nest the spans by: no id and parent id columns, and no path; use --id and --parent, or --path, or try render timeline"
                    .to_owned(),
            )
        })?)
    };

    let nest_cols = match nest {
        Nesting::Ids { id, parent } => vec![id, parent],
        Nesting::Path(i) => vec![i],
    };
    let used = |i: usize| !open(i) || nest_cols.contains(&i);
    let color = color_given.or_else(|| {
        all().filter(|&i| !used(i)).find(|&i| {
            names::is_state(name_of(i))
                && !names::is_id(name_of(i))
                && matches!(kind(i), Kind::String | Kind::Number | Kind::Bool)
        })
    });
    let name = name_given.or_else(|| {
        let labels = || {
            all().filter(|&i| {
                !used(i)
                    && kind(i) == Kind::String
                    && !names::is_state(name_of(i))
                    && !names::is_id(name_of(i))
            })
        };
        // A column named like a name, the plainest name first, then the one
        // with the most values, as `service_name` names fewer spans than
        // `operation_name`; else the label with the most values that isn't a
        // category, such as `type`.
        labels()
            .filter(|&i| is_name(name_of(i)))
            .max_by_key(|&i| {
                (
                    names::words(name_of(i)).len() == 1,
                    cols[i].distinct,
                    Reverse(i),
                )
            })
            .or_else(|| {
                labels()
                    .filter(|&i| !is_category(name_of(i)) && !is_path(name_of(i)))
                    .max_by_key(|&i| (cols[i].distinct, Reverse(i)))
            })
    });
    Ok(Roles {
        start,
        end,
        name,
        nest,
        color,
    })
}

/// The start and the end, which flame charts need: spans aren't state
/// changes.
fn choose_times(
    cols: &[TypedColumn],
    times: &GivenTimes,
    given: &[usize],
    fail: &dyn Fn(String) -> Error,
) -> Result<(usize, Ends), Error> {
    let (start, end) = spans::choose_times(cols, times, |i| !given.contains(&i));
    let Some(start) = start else {
        return Err(fail(
            "nothing to draw: no datetime column for the start; use --start".to_owned(),
        ));
    };
    if matches!(end, Ends::Changes) {
        return Err(fail(
            "nothing to draw: no end or duration column; use --end or --duration".to_owned(),
        ));
    }
    Ok((start, end))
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
