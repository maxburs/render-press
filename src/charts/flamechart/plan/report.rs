//! What a flame chart's plan says about itself: `--explain`, its summary,
//! info and warnings.

use serde_json::{Map, Value, json};

use crate::charts::Report;
use crate::charts::common::ChartOptions;
use crate::plan::report;
use crate::plan::spans::{End, LISTED_COLORS, first_place};
use crate::plan::times::zone_name;

use super::{FlamePlan, LISTED, Listed, MAX_ROWS, Nest};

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

    /// The plan without its spans, in plain strings and numbers.
    fn explain(&self) -> Value {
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
        report::explain_columns(&mut out, &self.columns);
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
            json!(n.misfits + left_out.iter().map(|l| l.count).sum::<usize>()),
        );
        Value::Object(out)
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
        let mut info: Vec<String> = report::ignored_info(&self.columns, &[])
            .into_iter()
            .collect();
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

    fn warnings(&self) -> Vec<String> {
        let mut warnings =
            report::column_warnings(&self.input_warnings, self.zone.as_ref(), &self.columns);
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
        let place = first_place(l.count, n.first_ending_before_start.as_deref());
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
