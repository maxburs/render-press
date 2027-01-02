//! What `--explain` prints for a plan, and its parts as short text.

// Each test file uses some of these.
#![allow(dead_code)]

use render_press::charts::Plan;
use render_press::draw::Style;
use serde_json::Value;

pub fn explain(plan: &Plan) -> Value {
    plan.explain(&plan.draw(&Style::saved()).warnings, &[])
}

fn list(value: &Value) -> Vec<Value> {
    value.as_array().unwrap().clone()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// The columns used for a flag, in the table's order, as in `cpu, mem`.
pub fn used(plan: &Plan, flag: &str) -> String {
    let columns = list(&explain(plan)["columns"]);
    let used = columns.iter().filter(|c| c["use"].get(flag).is_some());
    used.map(|c| text(&c["name"]))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Each column's type, as in `date: datetime, v: number`.
pub fn types(plan: &Plan) -> String {
    let columns = list(&explain(plan)["columns"]);
    let typed = (columns.iter()).map(|c| format!("{}: {}", text(&c["name"]), text(&c["type"])));
    typed.collect::<Vec<_>>().join(", ")
}

/// The columns that aren't used, and why not, as in `b (not needed)`.
pub fn unused(plan: &Plan) -> String {
    let columns = list(&explain(plan)["columns"]);
    let unused = (columns.iter()).filter_map(|c| {
        Some(format!(
            "{} ({})",
            text(&c["name"]),
            c.get("unused")?.as_str()?
        ))
    });
    unused.collect::<Vec<_>>().join(", ")
}

/// Each panel's measures and their unit, as in `cpu, mem: % | up`.
pub fn panels(plan: &Plan) -> String {
    let panel = |p: &Value| {
        let y: Vec<Value> = list(&p["y"]);
        let y = y.iter().map(text).collect::<Vec<_>>().join(", ");
        match p.get("unit") {
            Some(unit) => format!("{y}: {}", text(unit)),
            None => y,
        }
    };
    let panels = list(&explain(plan)["panels"]);
    panels.iter().map(panel).collect::<Vec<_>>().join(" | ")
}
