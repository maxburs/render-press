//! Flame charts: spans that nest, such as a pipeline's run, stages, jobs and
//! tasks, or a trace's calls. Each span is on the row below its parent.
//! Siblings that overlap in time, such as parallel jobs, each get a band of
//! rows of their own, so nothing under them collides either.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::kit::table::Table;
use crate::plan::names;
use crate::plan::spans::{
    self, End, Ends, GivenTimes, Key, LISTED_COLORS, Meaning, PALETTE, almost_warning, natural_cmp,
    why_ignored,
};
use crate::plan::times::{local_warning, time_format, zone_name, zone_warning};
use crate::plan::typed::{self, Caveats, Kind, Typed, label};
use crate::plan::{Error, Options, Zone};

/// The most rows drawn. A flame chart grows taller, rather than leaving
/// levels out, up to this; past it, deeper levels are left out to fit, then
/// roots that overlap others.
const MAX_ROWS: usize = 64;
/// The most names a warning lists.
const NAMED: usize = 5;
/// The most spans `--explain` lists as having parallel children.
const LISTED: usize = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlamePlan {
    pub(crate) rows: usize,
    pub(crate) start: String,
    pub(crate) end: End,
    /// The column of names, or `None` when spans are named by their path or
    /// id.
    pub(crate) name: Option<String>,
    pub(crate) nest: Nest,
    /// The column of states, or `None` to color spans by name.
    pub(crate) color: Option<String>,
    pub(crate) columns: Vec<ColumnUse>,
    /// The zone times are shown in, or `None` to show them as written.
    /// Times are milliseconds since 1970 in UTC, or with no zone, as
    /// written.
    pub(crate) zone: Option<Zone>,
    /// The strftime format of every tick label.
    pub(crate) format: String,
    /// The first start and the end of the data: the last start or end.
    pub(crate) domain: [f64; 2],
    /// Each parent before its children, and siblings by start.
    pub(crate) spans: Vec<Span>,
    /// The rows the spans are on.
    pub(crate) chart_rows: usize,
    /// The bands of rows under each span whose children overlap in time,
    /// and under no span for roots that overlap.
    pub(crate) bands: Vec<Band>,
    /// The values of the color column, longest in total first, or the
    /// names.
    pub(crate) keys: Vec<Key>,
    pub(crate) notes: Box<Notes>,
    /// What reading the input left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) input_warnings: Vec<String>,
}

/// What says which span is inside which.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "lowercase")]
pub(crate) enum Nest {
    Ids {
        id: String,
        parent: String,
    },
    Path {
        path: String,
        /// What text paths are split on; `None` when every path is a list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        split_on: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Span {
    pub(crate) name: String,
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) row: usize,
    /// Index into `spans`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parent: Option<usize>,
    /// Index into `keys`; `None` for a span with no state, such as one
    /// added for a path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) key: Option<usize>,
    /// Still going at the end of the data, where `end` is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) open: bool,
    /// Added for a path with no row of its own, covering what's under it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) added: bool,
}

/// Rows under a span, or at the top, holding children that don't overlap
/// in time with each other, and everything under them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Band {
    /// Index into `spans`; `None` for a band of roots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parent: Option<usize>,
    pub(crate) row: usize,
    pub(crate) rows: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ColumnUse {
    pub(crate) column: String,
    pub(crate) kind: Kind,
    /// Read from text by type detection.
    pub(crate) converted: bool,
    #[serde(rename = "use")]
    pub(crate) role: Role,
    #[serde(default, skip_serializing_if = "Caveats::is_empty")]
    pub(crate) caveats: Caveats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Role {
    Start,
    End,
    Duration,
    Name,
    Id,
    Parent,
    Path,
    Color,
    Ignored(String),
}

/// How many spans something happened to, and the first few names.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Listed {
    pub(crate) count: usize,
    pub(crate) names: Vec<String>,
}

impl Listed {
    fn add(&mut self, name: &str) {
        self.count += 1;
        if self.names.len() < NAMED {
            self.names.push(name.to_owned());
        }
    }

    fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// `3 spans`.
    fn count(&self, what: &str) -> String {
        let s = if self.count == 1 { "" } else { "s" };
        format!("{} {what}{s}", self.count)
    }

    /// `Docs, build, publish`, and `…` after the first few.
    fn names(&self) -> String {
        let more = if self.count > self.names.len() {
            ", …"
        } else {
            ""
        };
        format!("{}{more}", self.names.join(", "))
    }
}

/// What the data needed fixing for, for the warnings and info.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Notes {
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) without_start: Listed,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) ending_before_start: Listed,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) without_path: Listed,
    /// Drawn as roots: their parent id isn't anyone's id.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) unknown_parent: Listed,
    /// Drawn as roots to break a loop of parents.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) loops: Listed,
    /// Ids or paths on more than one row.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) duplicates: Listed,
    /// Drawn under their nearest ancestor that's drawn, as their parent
    /// isn't.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) moved_up: Listed,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) outside_parent: Listed,
    /// Paths with no row of their own.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) added: Listed,
    /// Left out to fit the rows: spans below the levels drawn, and roots
    /// past the rows.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) deeper: Listed,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) roots_left_out: Listed,
    /// The levels there are, when fewer were drawn to fit.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) levels: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// The columns the user gave for each role.
pub(crate) struct Flags<'a> {
    pub(crate) start: Option<&'a str>,
    pub(crate) end: Option<&'a str>,
    pub(crate) duration: Option<&'a str>,
    pub(crate) name: Option<&'a str>,
    pub(crate) color: Option<&'a str>,
    pub(crate) id: Option<&'a str>,
    pub(crate) parent: Option<&'a str>,
    pub(crate) path: Option<&'a str>,
}

struct Roles {
    start: usize,
    end: Ends,
    name: Option<usize>,
    nest: Nesting,
    color: Option<usize>,
}

#[derive(Clone, Copy)]
enum Nesting {
    Ids { id: usize, parent: usize },
    Path(usize),
}

/// A span before it's laid out: a row of the table, or a path added for
/// rows under it. Times are in milliseconds.
struct Node {
    name: String,
    start: Option<f64>,
    end: Option<f64>,
    /// Index into the color values seen.
    value: Option<usize>,
    parent: Option<usize>,
    /// Has the times and path it needs to be drawn.
    whole: bool,
    added: bool,
}

pub(crate) fn plan(table: &Table, flags: &Flags, options: &Options) -> Result<FlamePlan, Error> {
    let mut cols: Vec<Typed> = table
        .columns
        .iter()
        .map(|c| typed::detect(c, options))
        .collect();
    let roles = choose(&cols, flags)?;
    roles
        .end
        .match_offsets(&mut cols, roles.start, &options.zone);
    let zone = roles.end.zone(&cols, roles.start, &options.zone);
    let calendar = zone.clone().unwrap_or_default();
    let text = |i: usize, r: usize| {
        let cell = &table.columns[i].cells[r];
        (!typed::is_empty(cell)).then(|| label(cell))
    };
    let mut notes = Notes::default();

    let mut values: Vec<String> = Vec::new();
    let mut value_index: HashMap<String, usize> = HashMap::new();
    let mut nodes: Vec<Node> = (0..table.rows)
        .map(|r| {
            let start = cols[roles.start].values[r].map(|v| v / 1000.0);
            let end = start.and_then(|start| roles.end.at(&cols, r, start));
            let value = roles.color.map(|i| {
                let value = label(&table.columns[i].cells[r]);
                let next = values.len();
                *value_index.entry(value).or_insert_with_key(|value| {
                    values.push(value.clone());
                    next
                })
            });
            let name = roles.name.and_then(|i| text(i, r));
            Node {
                name: name.unwrap_or_default(),
                start,
                end,
                value,
                parent: None,
                whole: true,
                added: false,
            }
        })
        .collect();

    let split_on = match roles.nest {
        Nesting::Ids { id, parent } => {
            let ids: Vec<Option<String>> = (0..table.rows).map(|r| text(id, r)).collect();
            let parents: Vec<Option<String>> = (0..table.rows).map(|r| text(parent, r)).collect();
            link_ids(&mut nodes, &ids, &parents, &mut notes);
            None
        }
        Nesting::Path(i) => link_paths(&mut nodes, &table.columns[i].cells, &mut notes),
    };
    for node in &mut nodes {
        if node.name.is_empty() {
            node.name = typed::NO_VALUE.to_owned();
        }
    }
    for node in nodes.iter_mut().take(table.rows) {
        if node.start.is_none() {
            notes.without_start.add(&node.name);
            node.whole = false;
        } else if node.end.is_some_and(|end| Some(end) < node.start) {
            notes.ending_before_start.add(&node.name);
            node.whole = false;
        } else if !node.whole {
            notes.without_path.add(&node.name);
        }
    }
    break_loops(&mut nodes, &mut notes);

    let (first, last) = nodes
        .iter()
        .filter(|n| n.whole && !n.added)
        .flat_map(|n| [n.start, n.end])
        .flatten()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
            (lo.min(t), hi.max(t))
        });
    let (first, last) = if first <= last {
        (first, last)
    } else {
        (0.0, 0.0)
    };
    // A span with a start and no end is still going: it runs to the end of
    // the data.
    let mut open = vec![false; nodes.len()];
    for (node, open) in nodes.iter_mut().zip(&mut open) {
        if node.whole && !node.added && node.end.is_none() {
            node.end = Some(last);
            *open = true;
        }
    }
    let kept = keep(&mut nodes, &mut notes);
    let times: Vec<(f64, f64)> = nodes
        .iter()
        .map(|n| (n.start.unwrap_or(0.0), n.end.unwrap_or(0.0)))
        .collect();
    // A span still going hasn't ended, so it can't end after its parent.
    for &v in &kept.order {
        if let Some(p) = kept.parent[v]
            && (times[v].0 < times[p].0 || (!open[v] && times[v].1 > times[p].1))
        {
            notes.outside_parent.add(&nodes[v].name);
        }
    }

    let depth = depths(&kept);
    let all_levels = kept.order.iter().map(|&v| depth[v] + 1).max().unwrap_or(0);
    let mut levels = all_levels;
    let mut layout = lay_out(&kept, &times, &depth, levels);
    if layout.rows > MAX_ROWS {
        let (mut fits, mut too_many) = (0, all_levels);
        while too_many - fits > 1 {
            let mid = (fits + too_many) / 2;
            if lay_out(&kept, &times, &depth, mid).rows <= MAX_ROWS {
                fits = mid;
            } else {
                too_many = mid;
            }
        }
        levels = fits.max(1);
        if levels < all_levels {
            layout = lay_out(&kept, &times, &depth, levels);
            notes.levels = all_levels;
        }
    }
    // Roots alone may need more rows than there are: keep the first bands.
    let cut = layout.rows > MAX_ROWS;
    for &v in &kept.order {
        if depth[v] >= levels {
            notes.deeper.add(&nodes[v].name);
        } else if cut && layout.row[v] >= MAX_ROWS {
            notes.roots_left_out.add(&nodes[v].name);
        }
    }
    let drawn = |v: usize| depth[v] < levels && layout.row[v] < MAX_ROWS;

    // Each parent before its children, as laid out.
    let mut order = Vec::new();
    let mut stack: Vec<usize> = layout.roots.iter().rev().copied().collect();
    while let Some(v) = stack.pop() {
        if !drawn(v) {
            continue;
        }
        order.push(v);
        stack.extend(layout.kids[v].iter().rev());
    }
    let mut index = vec![usize::MAX; nodes.len()];
    for (i, &v) in order.iter().enumerate() {
        index[v] = i;
    }
    let keys_of = color_keys(&order, &nodes, &times, &values, roles.color.is_some());
    let spans: Vec<Span> = order
        .iter()
        .map(|&v| Span {
            name: nodes[v].name.clone(),
            start: times[v].0,
            end: times[v].1,
            row: layout.row[v],
            parent: kept.parent[v].map(|p| index[p]),
            key: keys_of.1[v],
            open: open[v],
            added: nodes[v].added,
        })
        .collect();
    let chart_rows = spans.iter().map(|s| s.row + 1).max().unwrap_or(0);
    let bands = layout
        .bands
        .into_iter()
        .filter(|(parent, band)| parent.is_none_or(drawn) && band.row < MAX_ROWS)
        .map(|(parent, band)| Band {
            parent: parent.map(|p| index[p]),
            ..band
        })
        .collect();

    let dates_only = spans
        .iter()
        .all(|s| calendar.starts_day(s.start) && calendar.starts_day(s.end));
    let (nest, nest_roles) = match roles.nest {
        Nesting::Ids { id, parent } => (
            Nest::Ids {
                id: cols[id].name.clone(),
                parent: cols[parent].name.clone(),
            },
            vec![(id, Role::Id), (parent, Role::Parent)],
        ),
        Nesting::Path(i) => (
            Nest::Path {
                path: cols[i].name.clone(),
                split_on: split_on.map(String::from),
            },
            vec![(i, Role::Path)],
        ),
    };
    let end_col = roles.end.column();
    let columns = cols
        .iter()
        .enumerate()
        .map(|(i, c)| ColumnUse {
            column: c.name.clone(),
            kind: c.kind,
            converted: c.converted,
            role: if i == roles.start {
                Role::Start
            } else if Some(i) == end_col {
                match roles.end {
                    Ends::Duration(..) => Role::Duration,
                    _ => Role::End,
                }
            } else if let Some((_, role)) = nest_roles.iter().find(|(n, _)| *n == i) {
                role.clone()
            } else if roles.name == Some(i) {
                Role::Name
            } else if roles.color == Some(i) {
                Role::Color
            } else {
                Role::Ignored(why_ignored(c).to_owned())
            },
            caveats: c.caveats.clone(),
        })
        .collect();
    Ok(FlamePlan {
        rows: table.rows,
        start: cols[roles.start].name.clone(),
        end: roles.end.end(&cols),
        name: roles.name.map(|i| cols[i].name.clone()),
        nest,
        color: roles.color.map(|i| cols[i].name.clone()),
        columns,
        zone,
        format: time_format(last - first, dates_only).to_owned(),
        domain: [first, last],
        spans,
        chart_rows,
        bands,
        keys: keys_of.0,
        notes: Box::new(notes),
        input_warnings: table.warnings.clone(),
    })
}

/// Points each row at its parent's row by id. A parent id on several rows
/// means the one that last started by the child's start; a parent id on no
/// row makes the child a root.
fn link_ids(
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
fn link_paths(nodes: &mut Vec<Node>, cells: &[Value], notes: &mut Notes) -> Option<&'static str> {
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
                .filter(|v| !typed::is_empty(v))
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
fn break_loops(nodes: &mut [Node], notes: &mut Notes) {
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
struct Kept {
    /// Parents before children.
    order: Vec<usize>,
    parent: Vec<Option<usize>>,
    kids: Vec<Vec<usize>>,
    roots: Vec<usize>,
}

/// Leaves out rows without the times or path they need, moving what's under
/// them up to the nearest span that's drawn, and gives added spans the times
/// of what's under them, leaving them out if there's nothing.
fn keep(nodes: &mut [Node], notes: &mut Notes) -> Kept {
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

fn depths(kept: &Kept) -> Vec<usize> {
    let mut depth = vec![0; kept.parent.len()];
    for &v in &kept.order {
        depth[v] = kept.parent[v].map_or(0, |p| depth[p] + 1);
    }
    depth
}

/// Where each span goes when `levels` levels are drawn.
struct Layout {
    /// The rows needed.
    rows: usize,
    row: Vec<usize>,
    /// Each span's children, in the order they're packed.
    kids: Vec<Vec<usize>>,
    roots: Vec<usize>,
    /// Bands of parents with more than one, and of roots, if more than one.
    bands: Vec<(Option<usize>, Band)>,
}

fn lay_out(kept: &Kept, times: &[(f64, f64)], depth: &[usize], levels: usize) -> Layout {
    let n = times.len();
    let shown = |v: usize| depth[v] < levels;
    let mut extent = times.to_vec();
    let mut height = vec![1; n];
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    // Each child's band, and each parent's bands' rows below its own.
    let mut band = vec![0; n];
    let mut offsets: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    let sort = |list: &mut Vec<usize>, extent: &[(f64, f64)]| {
        list.sort_by(|&a, &b| extent[a].0.total_cmp(&extent[b].0).then(a.cmp(&b)));
    };
    for &v in kept.order.iter().rev() {
        if !shown(v) {
            continue;
        }
        let mut list: Vec<usize> = kept.kids[v].iter().copied().filter(|&k| shown(k)).collect();
        for &k in &list {
            extent[v] = (extent[v].0.min(extent[k].0), extent[v].1.max(extent[k].1));
        }
        sort(&mut list, &extent);
        let (bands, sizes) = pack(&list, &extent, &height);
        let mut below = 0;
        for size in sizes {
            offsets[v].push((below, size));
            below += size;
        }
        height[v] = 1 + below;
        for (&k, b) in list.iter().zip(bands) {
            band[k] = b;
        }
        kids[v] = list;
    }
    let mut roots: Vec<usize> = kept.roots.iter().copied().filter(|&v| shown(v)).collect();
    sort(&mut roots, &extent);
    let (root_bands, sizes) = pack(&roots, &extent, &height);
    let mut tops = Vec::new();
    let mut rows = 0;
    for size in sizes {
        tops.push((rows, size));
        rows += size;
    }

    let mut row = vec![usize::MAX; n];
    let mut bands = Vec::new();
    if tops.len() > 1 {
        bands.extend(tops.iter().map(|&(row, rows)| {
            (
                None,
                Band {
                    parent: None,
                    row,
                    rows,
                },
            )
        }));
    }
    for (&v, &b) in roots.iter().zip(&root_bands) {
        row[v] = tops[b].0;
    }
    for &v in &kept.order {
        if !shown(v) {
            continue;
        }
        for &k in &kids[v] {
            row[k] = row[v] + 1 + offsets[v][band[k]].0;
        }
        if offsets[v].len() > 1 {
            bands.extend(offsets[v].iter().map(|&(below, rows)| {
                let band = Band {
                    parent: None,
                    row: row[v] + 1 + below,
                    rows,
                };
                (Some(v), band)
            }));
        }
    }
    Layout {
        rows,
        row,
        kids,
        roots,
        bands,
    }
}

/// Puts spans, sorted by start, into bands where none overlap in time,
/// each in the first band free by its start. Returns each span's band and
/// each band's rows: the most any span in it needs.
fn pack(list: &[usize], extent: &[(f64, f64)], height: &[usize]) -> (Vec<usize>, Vec<usize>) {
    struct Time(f64);
    impl PartialEq for Time {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }
    impl Eq for Time {}
    impl PartialOrd for Time {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Time {
        fn cmp(&self, other: &Self) -> Ordering {
            self.0.total_cmp(&other.0)
        }
    }
    let mut busy: BinaryHeap<Reverse<(Time, usize)>> = BinaryHeap::new();
    let mut free: BTreeSet<usize> = BTreeSet::new();
    let mut sizes: Vec<usize> = Vec::new();
    let mut bands = Vec::with_capacity(list.len());
    for &v in list {
        let (start, end) = extent[v];
        while let Some(Reverse((Time(until), b))) = busy.peek()
            && *until <= start
        {
            free.insert(*b);
            busy.pop();
        }
        let b = free.pop_first().unwrap_or_else(|| {
            sizes.push(0);
            sizes.len() - 1
        });
        sizes[b] = sizes[b].max(height[v]);
        busy.push(Reverse((Time(end), b)));
        bands.push(b);
    }
    (bands, sizes)
}

/// The colors' keys, and each span's key: by state, ordered as timelines
/// order them, or by name, so every span with a name has its color. Names
/// take the palette's colors in turn by their total time, so the longest
/// seven differ.
fn color_keys(
    order: &[usize],
    nodes: &[Node],
    times: &[(f64, f64)],
    values: &[String],
    by_state: bool,
) -> (Vec<Key>, Vec<Option<usize>>) {
    let mut key = vec![None; nodes.len()];
    if by_state {
        let mut totals: HashMap<usize, f64> = HashMap::new();
        for &v in order {
            if let Some(value) = nodes[v].value {
                *totals.entry(value).or_default() += times[v].1 - times[v].0;
            }
        }
        let (keys, index) = spans::order_keys(&totals, values);
        for &v in order {
            key[v] = nodes[v].value.map(|value| index[&value]);
        }
        return (keys, key);
    }
    let mut totals: HashMap<&str, f64> = HashMap::new();
    for &v in order {
        *totals.entry(&nodes[v].name).or_default() += times[v].1 - times[v].0;
    }
    let mut names: Vec<&str> = totals.keys().copied().collect();
    names.sort_by(|a, b| {
        totals[b]
            .total_cmp(&totals[a])
            .then_with(|| natural_cmp(a, b))
    });
    let index: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();
    for &v in order {
        key[v] = Some(index[nodes[v].name.as_str()]);
    }
    let keys = names
        .iter()
        .enumerate()
        .map(|(i, &name)| Key {
            value: name.to_owned(),
            meaning: Meaning::Palette(i % PALETTE),
        })
        .collect();
    (keys, key)
}

fn choose(cols: &[Typed], flags: &Flags) -> Result<Roles, Error> {
    let fail = |message: String| Error {
        chart: "flamechart",
        message,
        help: Some(typed::columns_help(cols)),
    };
    let find = |name: &str| {
        cols.iter()
            .position(|c| c.name == name)
            .ok_or_else(|| fail(format!("no column named '{name}'")))
    };
    let start_given = flags.start.map(find).transpose()?;
    let end_given = flags.end.map(find).transpose()?;
    let duration_given = flags.duration.map(find).transpose()?;
    let name_given = flags.name.map(find).transpose()?;
    let color_given = flags.color.map(find).transpose()?;
    let id_given = flags.id.map(find).transpose()?;
    let parent_given = flags.parent.map(find).transpose()?;
    let path_given = flags.path.map(find).transpose()?;
    if end_given.is_some() && duration_given.is_some() {
        return Err(fail("give --end or --duration, not both".to_owned()));
    }
    if path_given.is_some() && (id_given.is_some() || parent_given.is_some()) {
        return Err(fail(
            "give --path, or --id and --parent, not both".to_owned(),
        ));
    }
    // Colors can come from any column, such as the name's.
    let mut given: Vec<usize> = [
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
    given.sort_unstable();
    if let Some(w) = given.windows(2).find(|w| w[0] == w[1]) {
        return Err(fail(format!("'{}' is given twice", cols[w[0]].name)));
    }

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
            .find(|&i| names::is_parent_of(name_of(parent), name_of(i)))
            .or_else(|| ids().find(|&i| names::words(name_of(i)) == ["id"]))
    };
    let parents = |id: Option<usize>| {
        all().filter(move |&i| {
            Some(i) != id && open(i) && id_like(i) && names::is_parent(name_of(i))
        })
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
            .find(|&i| names::is_parent_of(name_of(i), name_of(id)))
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
            open(i) && matches!(kind(i), Kind::String | Kind::Nested) && names::is_path(name_of(i))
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
            .filter(|&i| names::is_name(name_of(i)))
            .max_by_key(|&i| {
                (
                    names::words(name_of(i)).len() == 1,
                    cols[i].distinct,
                    Reverse(i),
                )
            })
            .or_else(|| {
                labels()
                    .filter(|&i| !names::is_category(name_of(i)) && !names::is_path(name_of(i)))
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
    cols: &[Typed],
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

impl FlamePlan {
    fn ignored(&self) -> Vec<(&str, &str)> {
        self.columns
            .iter()
            .filter_map(|c| match &c.role {
                Role::Ignored(why) => Some((c.column.as_str(), why.as_str())),
                _ => None,
            })
            .collect()
    }

    /// The plan without its spans, in plain strings and numbers.
    pub(crate) fn explain(&self) -> Value {
        let join = |items: Vec<String>| items.join(", ");
        let mut out = Map::new();
        out.insert("chart".into(), json!("flamechart"));
        out.insert("rows".into(), json!(self.rows));
        out.insert("start".into(), json!(self.start));
        let end = match &self.end {
            End::Column { column } => column.clone(),
            End::Duration { column } => format!("{} + {column}", self.start),
            End::Changes => String::new(),
        };
        out.insert("end".into(), json!(end));
        let name = match (&self.name, &self.nest) {
            (Some(name), _) => name.clone(),
            (None, Nest::Ids { id, .. }) => format!("the {id}"),
            (None, Nest::Path { path, .. }) => format!("the last part of the {path}"),
        };
        out.insert("name".into(), json!(name));
        match &self.nest {
            Nest::Ids { id, parent } => {
                out.insert("id".into(), json!(id));
                out.insert("parent".into(), json!(parent));
            }
            Nest::Path { path, split_on } => {
                out.insert("path".into(), json!(path));
                let split = split_on.clone().unwrap_or_else(|| "lists".to_owned());
                out.insert("split_on".into(), json!(split));
            }
        }
        let color = self.color.as_deref().unwrap_or("the span's name");
        out.insert("color".into(), json!(color));
        out.insert("time_zone".into(), json!(zone_name(self.zone.as_ref())));
        out.insert("time_labels".into(), json!(self.format));
        let types = self
            .columns
            .iter()
            .map(|c| format!("{}: {}", c.column, c.kind.name()));
        out.insert("types".into(), json!(join(types.collect())));
        let converted = self.columns.iter().filter(|c| c.converted);
        out.insert(
            "converted".into(),
            json!(join(converted.map(|c| c.column.clone()).collect())),
        );
        let ignored = self.ignored().into_iter();
        out.insert(
            "ignored".into(),
            json!(join(
                ignored.map(|(c, why)| format!("{c} ({why})")).collect()
            )),
        );
        out.insert("spans".into(), json!(self.spans.len()));
        let added = self.spans.iter().filter(|s| s.added).count();
        out.insert("added".into(), json!(added));
        let roots = self.spans.iter().filter(|s| s.parent.is_none()).count();
        out.insert("roots".into(), json!(roots));
        let levels = self.levels();
        out.insert("levels".into(), json!(levels));
        out.insert("chart_rows".into(), json!(self.chart_rows));
        let mut parallel: Vec<(Option<usize>, usize)> = Vec::new();
        for band in &self.bands {
            match parallel.last_mut() {
                Some((parent, count)) if *parent == band.parent => *count += 1,
                _ => parallel.push((band.parent, 1)),
            }
        }
        let listed: Vec<Value> = parallel
            .iter()
            .take(LISTED)
            .map(|&(parent, bands)| {
                let span = parent.map_or("(roots)", |p| self.spans[p].name.as_str());
                json!({"span": span, "bands": bands})
            })
            .collect();
        out.insert("parallel".into(), Value::Array(listed));
        out.insert(
            "parallel_not_listed".into(),
            json!(parallel.len().saturating_sub(LISTED)),
        );
        let mut counts = vec![0; self.keys.len()];
        for k in self.spans.iter().filter_map(|s| s.key) {
            counts[k] += 1;
        }
        let colors: Vec<Value> = self
            .keys
            .iter()
            .zip(counts)
            .take(LISTED_COLORS)
            .map(|(key, spans)| {
                json!({"value": key.value, "meaning": key.meaning.name(), "spans": spans})
            })
            .collect();
        out.insert("colors".into(), Value::Array(colors));
        out.insert(
            "colors_not_listed".into(),
            json!(self.keys.len().saturating_sub(LISTED_COLORS)),
        );
        out.insert(
            "open".into(),
            json!(self.spans.iter().filter(|s| s.open).count()),
        );
        let n = &self.notes;
        let left_out = [
            &n.without_start,
            &n.ending_before_start,
            &n.without_path,
            &n.deeper,
            &n.roots_left_out,
        ];
        out.insert(
            "left_out".into(),
            json!(left_out.iter().map(|l| l.count).sum::<usize>()),
        );
        Value::Object(out)
    }

    /// The levels of spans drawn.
    fn levels(&self) -> usize {
        let mut depth = vec![0; self.spans.len()];
        for (i, span) in self.spans.iter().enumerate() {
            depth[i] = span.parent.map_or(1, |p| depth[p] + 1);
        }
        depth.into_iter().max().unwrap_or(0)
    }

    pub(crate) fn summary(&self) -> String {
        let mut parts = vec![format!("start={}", self.start)];
        match &self.end {
            End::Column { column } => parts.push(format!("end={column}")),
            End::Duration { column } => parts.push(format!("duration={column}")),
            End::Changes => {}
        }
        if let Some(name) = &self.name {
            parts.push(format!("name={name}"));
        }
        match &self.nest {
            Nest::Ids { id, parent } => {
                parts.push(format!("id={id}"));
                parts.push(format!("parent={parent}"));
            }
            Nest::Path { path, .. } => parts.push(format!("path={path}")),
        }
        if let Some(color) = &self.color {
            parts.push(format!("color={color}"));
        }
        let s = if self.rows == 1 { "" } else { "s" };
        parts.push(format!("{} row{s}", self.rows));
        parts.join(", ")
    }

    pub(crate) fn info(&self) -> Vec<String> {
        let mut info = Vec::new();
        let ignored = self.ignored();
        if !ignored.is_empty() {
            let names: Vec<&str> = ignored.iter().map(|(c, _)| *c).collect();
            info.push(format!("ignored: {}", names.join(", ")));
        }
        let l = &self.notes.added;
        if !l.is_empty() {
            info.push(format!(
                "added {} for paths with no row: {}",
                l.count("span"),
                l.names()
            ));
        }
        info
    }

    pub(crate) fn warnings(&self) -> Vec<String> {
        let mut warnings = self.input_warnings.clone();
        warnings.extend(zone_warning(self.zone.as_ref()));
        for c in &self.columns {
            if matches!(c.role, Role::Start | Role::End) {
                warnings.extend(local_warning(
                    &c.column,
                    c.caveats.local,
                    self.zone.as_ref(),
                ));
            }
            warnings.extend(almost_warning(&c.column, &c.caveats));
        }
        let n = &self.notes;
        let (id, parent, path) = match &self.nest {
            Nest::Ids { id, parent } => (id.as_str(), parent.as_str(), ""),
            Nest::Path { path, .. } => ("", "", path.as_str()),
        };
        let spans = |l: &Listed| l.count("span");
        // The words that change for one span: `it ends`, `they end`.
        let one = |l: &Listed, one: &'static str, many: &'static str| {
            if l.count == 1 { one } else { many }
        };
        let mut warn = |listed: &Listed, text: String| {
            if !listed.is_empty() {
                warnings.push(format!("{text}: {}", listed.names()));
            }
        };
        let l = &n.without_start;
        warn(l, format!("left out {} with no {}", spans(l), self.start));
        let l = &n.ending_before_start;
        let ends = one(l, "ends before it starts", "end before they start");
        warn(l, format!("left out {} that {ends}", spans(l)));
        let l = &n.without_path;
        warn(l, format!("left out {} with no {path}", spans(l)));
        let l = &n.unknown_parent;
        let (roots, their) = (one(l, "a root", "roots"), one(l, "its", "their"));
        warn(
            l,
            format!(
                "drew {} as {roots}, as no {id} matches {their} {parent}",
                spans(l)
            ),
        );
        let l = &n.loops;
        let roots = one(l, "a root", "roots");
        warn(
            l,
            format!("drew {} as {roots} to break loops in {parent}", spans(l)),
        );
        let l = &n.moved_up;
        let parents = one(l, "a parent that was", "parents that were");
        warn(l, format!("moved {} up past {parents} left out", spans(l)));
        let l = &n.outside_parent;
        let start = one(
            l,
            "starts before or ends after its",
            "start before or end after their",
        );
        warn(l, format!("{} {start} parent", spans(l)));
        let l = &n.roots_left_out;
        warn(
            l,
            format!(
                "left out {} that overlap others, to fit {MAX_ROWS} rows",
                l.count("root")
            ),
        );
        if !n.duplicates.is_empty() {
            let what = if path.is_empty() { id } else { path };
            let are = if n.duplicates.count == 1 { "is" } else { "are" };
            warnings.push(format!(
                "{} {are} on more than one row: {}; each child goes under the last of them to start by its start",
                n.duplicates.count(what),
                n.duplicates.names()
            ));
        }
        if n.levels > 0 {
            warnings.push(format!(
                "drew {} of {} levels to fit {MAX_ROWS} rows, leaving out {}",
                self.levels(),
                n.levels,
                n.deeper.count("deeper span")
            ));
        }
        warnings
    }
}
