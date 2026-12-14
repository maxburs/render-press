// charts-rs renderer: table-shaped JSON in, PNG out.
// usage: chartsrs-render <line|gantt|sunburst> <input.json> <output.png>
use serde_json::{Value, json};
use std::collections::BTreeMap;

const W: u32 = 600;
const H: u32 = 300;
const SCALE: u32 = 2;

fn line(rows: &[Value]) -> Value {
    // long format -> one series per pipeline, each with its own x values
    let mut series: BTreeMap<&str, (Vec<Value>, Vec<Value>)> = BTreeMap::new();
    for r in rows {
        let s = series.entry(r["pipeline"].as_str().unwrap()).or_default();
        s.0.push(r["time"].clone());
        s.1.push(r["success_rate"].clone());
    }
    let list: Vec<Value> = series
        .into_iter()
        .map(|(name, (xs, ys))| json!({"name": name, "x_values": xs, "data": ys}))
        .collect();
    json!({"width": W, "height": H, "series_list": list})
}

fn gantt(rows: &[Value]) -> Value {
    let tasks: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({"name": r["state"], "row": r["device"], "category": r["state"],
                   "start": r["start"], "end": r["end"]})
        })
        .collect();
    json!({"width": W, "height": H, "tasks": tasks})
}

fn sunburst(rows: &[Value]) -> Value {
    // folded paths -> nested {name, value, children}
    #[derive(Default)]
    struct Node(BTreeMap<String, Node>, f64);
    let mut root = Node::default();
    for r in rows {
        let mut n = &mut root;
        for p in r["path"].as_array().unwrap() {
            n = n.0.entry(p.as_str().unwrap().to_string()).or_default();
        }
        n.1 += r["seconds"].as_f64().unwrap();
    }
    fn to_json(name: &str, n: &Node) -> Value {
        if n.0.is_empty() {
            json!({"name": name, "value": n.1})
        } else {
            let kids: Vec<Value> = n.0.iter().map(|(k, v)| to_json(k, v)).collect();
            json!({"name": name, "children": kids})
        }
    }
    let roots: Vec<Value> = root.0.iter().map(|(k, v)| to_json(k, v)).collect();
    json!({"width": W, "height": H, "series_data": roots})
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (kind, input, output) = (&args[1], &args[2], &args[3]);
    let rows: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
    let opts = match kind.as_str() {
        "line" => line(&rows),
        "gantt" => gantt(&rows),
        "sunburst" => sunburst(&rows),
        k => panic!("unknown chart kind {k}"),
    };
    let svg = charts_rs::render_chart_from_value(kind, &opts).expect("render");
    if std::env::var_os("SAVE_SVG").is_some() {
        std::fs::write(format!("{output}.svg"), &svg).unwrap();
    }
    let png = charts_rs::svg_to_png_with_size(&svg, Some(W * SCALE), Some(H * SCALE)).expect("png");
    std::fs::write(output, png).unwrap();
}
