//! Linking each span to its parent, by id or by path, and keeping the spans
//! that fit.

use std::collections::HashMap;

use serde_json::Value;

use crate::plan::types::{self, label};

use super::{Node, Notes};

/// Points each row at its parent's row by id. A parent id on several rows
/// means the one that last started by the child's start; a parent id on no
/// row makes the child a root.
pub(super) fn link_ids(
    nodes: &mut [Node],
    ids: &[Option<String>],
    parents: &[Option<String>],
    notes: &mut Notes,
) {
    let mut rows_of: HashMap<&str, Vec<usize>> = HashMap::new();
    for (r, id) in ids.iter().enumerate() {
        if let Some(id) = id {
            rows_of.entry(id).or_default().push(r);
        }
    }
    for (r, id) in ids.iter().enumerate() {
        if let Some(id) = id
            && rows_of[id.as_str()].len() > 1
            && rows_of[id.as_str()][0] == r
        {
            notes.duplicates.add(id);
        }
    }
    for (r, parent) in parents.iter().enumerate() {
        if nodes[r].name.is_empty() {
            nodes[r].name = ids[r].clone().unwrap_or_default();
        }
        let Some(parent) = parent else { continue };
        match rows_of.get(parent.as_str()) {
            Some(rows) => nodes[r].parent = Some(pick(rows, r, nodes)),
            None => notes.unknown_parent.add(&nodes[r].name),
        }
    }
}

/// Points each row at its parent by path: the row whose path is its path
/// without the last part. A part of a path with no row gets a span added.
/// Returns what text paths are split on.
pub(super) fn link_paths(
    nodes: &mut Vec<Node>,
    cells: &[Value],
    notes: &mut Notes,
) -> Option<&'static str> {
    let text = || cells.iter().filter_map(Value::as_str);
    let split_on = if text().any(|s| s.contains(';')) {
        ";"
    } else {
        "/"
    };
    let paths: Vec<Vec<String>> = cells
        .iter()
        .map(|cell| match cell {
            Value::Array(items) => items
                .iter()
                .filter(|v| !types::is_empty(v))
                .map(label)
                .collect(),
            Value::String(s) => s
                .split(split_on)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            Value::Null => Vec::new(),
            other => vec![label(other)],
        })
        .collect();
    let shown = |parts: &[String]| parts.join(split_on);
    let key = |parts: &[String]| parts.join("\u{1f}");

    let mut rows_of: HashMap<String, Vec<usize>> = HashMap::new();
    for (r, parts) in paths.iter().enumerate() {
        let Some(last) = parts.last() else {
            nodes[r].whole = false;
            continue;
        };
        if nodes[r].name.is_empty() {
            nodes[r].name = last.clone();
        }
        rows_of.entry(key(parts)).or_default().push(r);
    }
    for (r, parts) in paths.iter().enumerate() {
        if !parts.is_empty() && rows_of[&key(parts)].len() > 1 && rows_of[&key(parts)][0] == r {
            notes.duplicates.add(&shown(parts));
        }
    }
    for (r, parts) in paths.iter().enumerate() {
        if parts.len() < 2 {
            continue;
        }
        let prefix = &parts[..parts.len() - 1];
        // The longest part of the path with a row, and spans added below it.
        let mut have = prefix.len();
        while have > 0 && !rows_of.contains_key(&key(&prefix[..have])) {
            have -= 1;
        }
        let mut parent = (have > 0).then(|| pick(&rows_of[&key(&prefix[..have])], r, nodes));
        for len in have + 1..=prefix.len() {
            notes.added.add(&shown(&prefix[..len]));
            nodes.push(Node {
                name: prefix[len - 1].clone(),
                start: None,
                end: None,
                value: None,
                parent,
                whole: true,
                added: true,
            });
            rows_of.insert(key(&prefix[..len]), vec![nodes.len() - 1]);
            parent = Some(nodes.len() - 1);
        }
        nodes[r].parent = parent;
    }
    text().next().map(|_| split_on)
}

/// Of the rows with a parent's id or path, the one the child is under: the
/// last to start by the child's start, else the first. A row is never its
/// own parent unless it's the only one, which makes a loop.
fn pick(rows: &[usize], child: usize, nodes: &[Node]) -> usize {
    let others = || rows.iter().copied().filter(|&r| r != child);
    let started = nodes[child].start.and_then(|at| {
        others()
            .filter_map(|r| nodes[r].start.filter(|&s| s <= at).map(|s| (s, r)))
            .min_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)))
            .map(|(_, r)| r)
    });
    started.or_else(|| others().next()).unwrap_or(child)
}

/// Makes the first row of each loop of parents a root, so every span has
/// a root above it.
pub(super) fn break_loops(nodes: &mut [Node], notes: &mut Notes) {
    let (new, walking, done) = (0u8, 1u8, 2u8);
    let mut state = vec![new; nodes.len()];
    for from in 0..nodes.len() {
        let mut path: Vec<usize> = Vec::new();
        let mut at = Some(from);
        while let Some(v) = at {
            if state[v] == done {
                break;
            }
            if state[v] == walking {
                let start = path
                    .iter()
                    .rposition(|&p| p == v)
                    .expect("v is on the path");
                let first = *path[start..].iter().min().expect("a loop has a row");
                nodes[first].parent = None;
                notes.loops.add(&nodes[first].name);
                break;
            }
            state[v] = walking;
            path.push(v);
            at = nodes[v].parent;
        }
        for v in path {
            state[v] = done;
        }
    }
}

/// The spans to draw, and each one's parent among them.
pub(super) struct Kept {
    /// Parents before children.
    pub(super) order: Vec<usize>,
    pub(super) parent: Vec<Option<usize>>,
    pub(super) kids: Vec<Vec<usize>>,
    pub(super) roots: Vec<usize>,
}

/// Leaves out rows without the times or path they need, moving what's under
/// them up to the nearest span that's drawn, and gives added spans the times
/// of what's under them, leaving them out if there's nothing.
pub(super) fn keep(nodes: &mut [Node], notes: &mut Notes) -> Kept {
    let n = nodes.len();
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut roots = Vec::new();
    for (v, node) in nodes.iter().enumerate() {
        match node.parent {
            Some(p) => kids[p].push(v),
            None => roots.push(v),
        }
    }
    let mut order = roots.clone();
    let mut i = 0;
    while i < order.len() {
        order.extend(&kids[order[i]]);
        i += 1;
    }
    let mut extent: Vec<Option<(f64, f64)>> = vec![None; n];
    for &v in order.iter().rev() {
        let own = nodes[v]
            .start
            .filter(|_| nodes[v].whole && !nodes[v].added)
            .map(|s| (s, nodes[v].end.unwrap_or(s)));
        extent[v] = kids[v]
            .iter()
            .filter_map(|&k| extent[k])
            .chain(own)
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        if nodes[v].added {
            nodes[v].whole = extent[v].is_some();
            nodes[v].start = extent[v].map(|e| e.0);
            nodes[v].end = extent[v].map(|e| e.1);
        }
    }
    let mut nearest: Vec<Option<usize>> = vec![None; n];
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut kept_kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut kept_roots = Vec::new();
    let mut kept_order = Vec::new();
    for &v in &order {
        let above = nodes[v]
            .parent
            .and_then(|p| if nodes[p].whole { Some(p) } else { nearest[p] });
        nearest[v] = above;
        if !nodes[v].whole {
            continue;
        }
        if nodes[v].parent.is_some_and(|p| !nodes[p].whole) {
            notes.moved_up.add(&nodes[v].name);
        }
        parent[v] = above;
        match above {
            Some(p) => kept_kids[p].push(v),
            None => kept_roots.push(v),
        }
        kept_order.push(v);
    }
    // Moved spans come after their new siblings in breadth-first order:
    // put each parent's children back in order.
    for list in &mut kept_kids {
        list.sort_unstable();
    }
    Kept {
        order: kept_order,
        parent,
        kids: kept_kids,
        roots: kept_roots,
    }
}
