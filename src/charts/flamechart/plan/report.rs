//! What a flame chart's plan says about itself: `--explain`, its summary,
//! info and warnings.

use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::plan::report::{self, Names};
use crate::plan::spans::{End, explain_colors};

use super::{FlamePlan, Listed, MAX_ROWS, Nest};

impl FlamePlan {
    /// The levels of spans drawn.
    fn levels(&self) -> usize {
        let mut depth = vec![0; self.spans.len()];
        for (i, span) in self.spans.iter().enumerate() {
            depth[i] = span.parent.map_or(1, |p| depth[p] + 1);
        }
        depth.into_iter().max().unwrap_or(0)
    }
}

impl Report for FlamePlan {
    fn options(&self) -> &ChartOptions {
        &self.options
    }

    fn columns(&self) -> Value {
        report::explain_columns(&self.columns)
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn time_zone(&self) -> Option<String> {
        let times = self.spans.iter().flat_map(|s| [s.start, s.end]);
        self.times.zone_name(times)
    }

    fn left_out(&self) -> Names {
        self.notes.left_out.clone()
    }

    fn explain(&self, out: &mut Map<String, Value>) {
        out.insert("spans".into(), json!(self.spans.len()));
        out.insert("levels".into(), json!(self.levels()));
        if let Nest::Path { split_on, .. } = &self.nest {
            let split_on = split_on.as_deref().unwrap_or("lists");
            out.insert("split_on".into(), json!(split_on));
        }
        let added = || self.spans.iter().filter(|s| s.added);
        Names::new(added().count(), added().map(|s| s.name.as_str())).explain("added", out);
        explain_colors(&self.keys, self.spans.iter().map(|s| s.key), out);
    }

    fn summary(&self) -> String {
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

    fn info(&self) -> Vec<String> {
        let l = &self.notes.added;
        let added = || {
            format!(
                "added {} for paths with no row: {}",
                l.count("span"),
                l.names()
            )
        };
        (!l.is_empty()).then(added).into_iter().collect()
    }

    fn ignored(&self) -> Option<String> {
        report::ignored_info(&self.columns, &[])
    }

    fn warnings(&self) -> Vec<String> {
        let mut warnings =
            report::column_warnings(&self.input_warnings, self.times.calendar(), &self.columns);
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
        let first = n.first_ending_before_start.as_deref();
        let place = self.end.early_place(l.count, first, self.times.calendar());
        warn(l, format!("left out {} that {ends}{place}", spans(l)));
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
