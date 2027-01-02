//! Flame charts: spans that nest, such as a pipeline's run, stages, jobs and
//! tasks, or a trace's calls. Each span is on the row below its parent.
//! Siblings that overlap in time, such as parallel jobs, each get a band of
//! rows of their own, so nothing under them collides either.

mod columns;
mod layout;
mod nesting;
mod report;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::charts::common::ChartOptions;

use crate::plan::Error;
use crate::plan::pick::Picked;
use crate::plan::report::{ColumnUse, Names};
use crate::plan::spans::{
    End, Ends, Key, LeftOut, SpanRole, Times, dates_warning, nothing_to_draw, time,
};
use crate::plan::types::{self, LeavesOut, TypedTable, label};

use columns::choose;
use layout::{color_keys, depths, lay_out};
use nesting::{break_loops, keep, link_ids, link_paths};

/// The most rows drawn. A flame chart grows taller, rather than leaving
/// levels out, up to this; past it, deeper levels are left out to fit, then
/// roots that overlap others.
const MAX_ROWS: usize = 64;
/// The most names a warning lists.
const NAMED: usize = 5;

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
    pub(crate) columns: Vec<ColumnUse<Role>>,
    #[serde(flatten)]
    pub(crate) times: Times,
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
    /// What reading the input left out, and dates the starts lack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) input_warnings: Vec<String>,
    /// The options every chart takes, as given.
    #[serde(default, skip_serializing_if = "ChartOptions::is_default")]
    pub(crate) options: ChartOptions,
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

impl crate::plan::report::Role for Role {
    fn ignoring(why: String) -> Self {
        Role::Ignored(why)
    }

    fn ignored(&self) -> Option<&str> {
        match self {
            Role::Ignored(why) => Some(why),
            _ => None,
        }
    }

    fn flag(&self) -> Option<&'static str> {
        match self {
            Role::Start => Some("start"),
            Role::End => Some("end"),
            Role::Duration => Some("duration"),
            Role::Name => Some("name"),
            Role::Id => Some("id"),
            Role::Parent => Some("parent"),
            Role::Path => Some("path"),
            Role::Color => Some("color"),
            Role::Ignored(_) => None,
        }
    }

    fn is_time(&self) -> bool {
        matches!(self, Role::Start | Role::End)
    }

    fn leaves_out(&self) -> LeavesOut {
        match self {
            Role::Start | Role::End | Role::Duration => LeavesOut::Row,
            Role::Name | Role::Id | Role::Parent | Role::Path | Role::Color | Role::Ignored(_) => {
                LeavesOut::Nothing
            }
        }
    }
}

impl SpanRole for Role {
    const START: Self = Role::Start;
    const END: Self = Role::End;
    const DURATION: Self = Role::Duration;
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
    /// Left out as their start, end or duration doesn't fit its column's
    /// type, which the column's own warning says.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) misfits: usize,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) ending_before_start: Listed,
    /// Where the first of those is: `on line 4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) first_ending_before_start: Option<String>,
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
    /// Spans drawn for paths with no row of their own.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) added: Listed,
    /// Left out to fit the rows: spans below the levels drawn, and roots
    /// past the rows.
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) deeper: Listed,
    #[serde(default, skip_serializing_if = "Listed::is_empty")]
    pub(crate) roots_left_out: Listed,
    /// All the spans left out, whatever the reason.
    #[serde(default, skip_serializing_if = "Names::is_empty")]
    pub(crate) left_out: Names,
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
    picked: Picked<Role>,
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
    /// Its whole path, if it was added for one.
    added: Option<String>,
}

pub(crate) fn plan(table: TypedTable, flags: &Flags) -> Result<FlamePlan, Error> {
    let mut cols = table.columns;
    let roles = choose(&mut cols, flags, &table.zone, &table.places)?;
    let calendar = roles.end.calendar(&mut cols, roles.start, &table.zone);
    let calendar = calendar.map_err(|message| Error::about(&cols, "flamechart", message))?;
    let text = |i: usize, r: usize| {
        let cell = &cols[i].cells[r];
        (!types::is_empty(cell)).then(|| label(cell))
    };
    let mut notes = Notes::default();

    let mut values: Vec<String> = Vec::new();
    let mut value_index: HashMap<String, usize> = HashMap::new();
    let mut nodes: Vec<Node> = (0..table.rows)
        .map(|r| {
            let start = time(&cols[roles.start], r);
            let end = roles
                .end
                .at(&cols, r, roles.start)
                .filter(|_| start.is_some());
            let value = roles.color.map(|i| {
                let value = label(&cols[i].cells[r]);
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
                added: None,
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
        Nesting::Path(i) => link_paths(&mut nodes, &cols[i].cells, &mut notes),
    };
    for node in &mut nodes {
        if node.name.is_empty() {
            node.name = types::NO_VALUE.to_owned();
        }
    }
    for (r, node) in nodes.iter_mut().take(table.rows).enumerate() {
        if cols[roles.start].misfit(r) || roles.end.misfit(&cols, r) {
            notes.misfits += 1;
            node.whole = false;
        } else if node.start.is_none() {
            notes.without_start.add(&node.name);
            node.whole = false;
        } else if roles.end.early(&cols, r, roles.start) {
            notes.ending_before_start.add(&node.name);
            (notes.first_ending_before_start).get_or_insert_with(|| table.places.of(r));
            node.whole = false;
        } else if !node.whole {
            notes.without_path.add(&node.name);
        }
    }
    if !nodes.iter().take(table.rows).any(|n| n.whole) {
        let start = (!notes.without_start.is_empty()).then_some(roles.start);
        let path = match roles.nest {
            Nesting::Path(path) if !notes.without_path.is_empty() => Some(path),
            _ => None,
        };
        return Err(nothing_to_draw(
            "flamechart",
            &cols,
            roles.start,
            &roles.end.end(&cols),
            &calendar,
            &LeftOut {
                misfits: notes.misfits > 0,
                early: !notes.ending_before_start.is_empty(),
                without: (start.into_iter().chain(path))
                    .map(|i| cols[i].name.as_str())
                    .collect(),
            },
        ));
    }
    break_loops(&mut nodes, &mut notes);

    let (first, last) = nodes
        .iter()
        .filter(|n| n.whole && n.added.is_none())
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
        if node.whole && node.added.is_none() && node.end.is_none() {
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
    let unreadable = (0..table.rows).filter(|&r| !nodes[r].whole);
    let no_room = kept.order.iter().copied().filter(|&v| !drawn(v));
    let left_out: Vec<usize> = unreadable.chain(no_room).collect();
    notes.left_out = Names::new(
        left_out.len(),
        left_out.iter().map(|&v| nodes[v].name.as_str()),
    );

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
    for (node, _) in nodes.iter().zip(&index).filter(|(_, i)| **i != usize::MAX) {
        if let Some(path) = &node.added {
            notes.added.add(path);
        }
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
            added: nodes[v].added.is_some(),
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

    let columns = roles.picked.report(&cols);
    let mut input_warnings = table.warnings;
    input_warnings.extend(dates_warning(&cols, roles.start, &columns));
    let dates_only = spans
        .iter()
        .all(|s| calendar.starts_day(s.start) && calendar.starts_day(s.end));
    let nest = match roles.nest {
        Nesting::Ids { id, parent } => Nest::Ids {
            id: cols[id].name.clone(),
            parent: cols[parent].name.clone(),
        },
        Nesting::Path(i) => Nest::Path {
            path: cols[i].name.clone(),
            split_on: split_on.map(String::from),
        },
    };
    Ok(FlamePlan {
        rows: table.rows,
        start: cols[roles.start].name.clone(),
        end: roles.end.end(&cols),
        name: roles.name.map(|i| cols[i].name.clone()),
        nest,
        color: roles.color.map(|i| cols[i].name.clone()),
        columns,
        times: Times::new(
            &cols,
            (roles.start, roles.end),
            calendar,
            (first, last),
            dates_only,
        ),
        domain: [first, last],
        spans,
        chart_rows,
        bands,
        keys: keys_of.0,
        notes: Box::new(notes),
        input_warnings,
        options: ChartOptions::default(),
    })
}
