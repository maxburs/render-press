// plotters line chart with a chrono time axis, one series per pipeline.
// usage: plotters-render <line.json> <output.png>
use chrono::{DateTime, Utc};
use plotters::prelude::*;
use serde_json::Value;
use std::collections::BTreeMap;

// 2x of a 600x300 chart; plotters has no DPI scale, so sizes are doubled by hand.
const W: u32 = 1200;
const H: u32 = 600;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let rows: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&args[1])?)?;

    let mut series: BTreeMap<&str, Vec<(DateTime<Utc>, f64)>> = BTreeMap::new();
    for r in &rows {
        let t = DateTime::parse_from_rfc3339(r["time"].as_str().unwrap())?.with_timezone(&Utc);
        let y = r["success_rate"].as_f64().unwrap();
        series.entry(r["pipeline"].as_str().unwrap()).or_default().push((t, y));
    }
    // plotters has no automatic domain: compute the x and y extents ourselves
    let pts = || series.values().flatten();
    let (x0, x1) = (pts().map(|p| p.0).min().unwrap(), pts().map(|p| p.0).max().unwrap());
    let (y0, y1) = pts().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let pad = (y1 - y0) * 0.05;

    let root = BitMapBackend::new(&args[2], (W, H)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .margin(24)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(x0..x1, (y0 - pad)..(y1 + pad))?;
    chart
        .configure_mesh()
        .x_desc("time")
        .y_desc("success_rate")
        .x_label_formatter(&|d| d.format("%b %d").to_string())
        .label_style(("sans-serif", 22))
        .axis_desc_style(("sans-serif", 24))
        .draw()?;
    for (i, (name, pts)) in series.iter().enumerate() {
        let color = Palette99::pick(i).to_rgba();
        chart
            .draw_series(LineSeries::new(pts.iter().copied(), color.stroke_width(3)))?
            .label(*name)
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 30, y)], color.stroke_width(3)));
    }
    chart
        .configure_series_labels()
        .position(SeriesLabelPosition::LowerLeft)
        .label_font(("sans-serif", 22))
        .background_style(WHITE.mix(0.85))
        .border_style(BLACK.mix(0.3))
        .draw()?;
    root.present()?;
    Ok(())
}
