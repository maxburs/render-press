//! Drawn line charts: a few SVGs in full, and for every fixture a check that
//! each line the plan keeps is actually drawn.

use render_press::draw::{self, Style, Theme};
use render_press::input;
use render_press::plan::{self, Options, Plan, Request};
use serde_json::Value;

fn plan_bytes(bytes: &[u8]) -> Plan {
    let table = input::read(bytes).unwrap();
    let request = Request::Linechart {
        x: None,
        y: Vec::new(),
        by: Vec::new(),
    };
    plan::plan(&table, &request, Options::default()).unwrap()
}

fn fixture(path: &str) -> Plan {
    let path = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    plan_bytes(&std::fs::read(path).unwrap())
}

fn dark(max_height: u32) -> Style {
    Style {
        theme: Theme::Dark,
        width: 800,
        max_height: Some(max_height),
    }
}

fn svg_height(svg: &str) -> u32 {
    let rest = svg.split_once(" height=\"").unwrap().1;
    rest.split_once('"').unwrap().0.parse().unwrap()
}

/// Checks that each line the plan keeps is drawn: one polyline per segment
/// of two or more points, and one circle per lone point or repeated x.
fn assert_every_line_drawn(plan: &Plan, style: &Style) {
    let svg = draw::svg(plan, style);
    let full = serde_json::to_value(plan).unwrap();
    let lines = full["lines"].as_array().unwrap();
    assert!(!lines.is_empty());
    let (mut paths, mut circles) = (0, 0);
    for line in lines {
        for segment in line["segments"].as_array().unwrap() {
            match segment.as_array().unwrap().len() {
                1 => circles += 1,
                _ => paths += 1,
            }
        }
        circles += line["dots"].as_array().unwrap().len();
        if lines.len() > 1
            && let Some(series) = line["series"].as_str()
        {
            assert!(svg.contains(series), "no legend entry for {series}");
        }
    }
    // Lines are 1.5 CSS pixels wide, drawn at twice the size; legend
    // swatches are wider.
    assert_eq!(svg.matches(r#"stroke-width="3" points="#).count(), paths);
    assert_eq!(svg.matches("<circle").count(), circles);
    if let Some(max) = style.max_height {
        assert!(svg_height(&svg) <= max, "taller than {max}");
    }
}

#[test]
fn every_fixture_draws_every_line() {
    for path in [
        "synthetic/daily-users.csv",
        "synthetic/daily-users-wide.json",
        "derived/ci-daily.json",
        "derived/ci-daily-median.json",
        "synthetic/ci-runs.json",
        "seattle/fremont-bridge.csv",
        "derived/ha-sensors.json",
    ] {
        let plan = fixture(path);
        assert_every_line_drawn(&plan, &Style::saved());
        assert_every_line_drawn(&plan, &dark(26 * 16));
    }
}

#[test]
fn gaps_lone_points_and_repeated_times() {
    let plan = plan_bytes(
        b"date,visits
2026-01-01,10
2026-01-02,12
2026-01-04,9
2026-01-05,11
2026-01-06,
2026-01-07,13
2026-01-08,
2026-01-09,8
2026-01-09,11
2026-01-10,10
",
    );
    insta::assert_snapshot!(draw::svg(&plan, &Style::saved()));
}

#[test]
fn series_with_two_measures_on_one_axis() {
    let plan = plan_bytes(
        b"day,team,open,closed
2026-03-02,red,5,3
2026-03-02,blue,7,2
2026-03-03,red,6,4
2026-03-03,blue,8,5
2026-03-04,red,4,6
2026-03-04,blue,9,3
",
    );
    let svg = draw::svg(&plan, &dark(240));
    assert_eq!(svg_height(&svg), 240);
    insta::assert_snapshot!(svg);
}

#[test]
fn durations_and_file_sizes_in_stacked_panels() {
    let plan = plan_bytes(
        br#"{"render-press": "table",
  "columns": [
    {"name": "run", "type": "int"},
    {"name": "took", "type": "duration"},
    {"name": "size", "type": "filesize"}
  ],
  "rows": [
    {"run": 1, "took": 1200000000, "size": 1200000},
    {"run": 2, "took": 2500000000, "size": 2400000},
    {"run": 3, "took": 1800000000, "size": 2100000},
    {"run": 4, "took": 3100000000, "size": 3900000},
    {"run": 5, "took": 2200000000, "size": 3500000}
  ]}"#,
    );
    let svg = draw::svg(&plan, &Style::saved());
    insta::assert_snapshot!(svg);
}

#[test]
fn png_is_twice_the_size() {
    let png = draw::png(&fixture("synthetic/daily-users-wide.json"), &Style::saved());
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    assert_eq!(width, 1600);
}

#[test]
fn plans_draw_the_same_after_a_round_trip() {
    let plan = fixture("derived/ha-sensors.json");
    let json: Value = serde_json::to_value(&plan).unwrap();
    let back: Plan = serde_json::from_value(json).unwrap();
    assert_eq!(
        draw::svg(&plan, &Style::saved()),
        draw::svg(&back, &Style::saved())
    );
}
