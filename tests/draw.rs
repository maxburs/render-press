//! Drawn charts: a few SVGs in full, and for every fixture a check that each
//! line or span the plan keeps is actually drawn.

use render_press::draw::{self, Height, Style, TerminalColors, Theme};
use render_press::kit::table as input;
use render_press::plan::{self, Options, Plan, Request, Zone};
use serde_json::Value;

fn plan_bytes(bytes: &[u8]) -> Plan {
    let request = Request::Linechart {
        x: None,
        y: Vec::new(),
        by: Vec::new(),
    };
    plan_request(bytes, &request)
}

fn timeline_bytes(bytes: &[u8]) -> Plan {
    let request = Request::Timeline {
        start: None,
        end: None,
        duration: None,
        by: Vec::new(),
        color: None,
    };
    plan_request(bytes, &request)
}

fn flamechart_bytes(bytes: &[u8], color: Option<&str>) -> Plan {
    let request = Request::Flamechart {
        start: None,
        end: None,
        duration: None,
        name: None,
        color: color.map(str::to_owned),
        id: None,
        parent: None,
        path: None,
    };
    plan_request(bytes, &request)
}

/// Folded stacks with times, colored by name, with spans added for the
/// paths that have no row and one call still running.
const FOLDED: &[u8] = b"stack,start,end
main;load;read,2026-01-01T00:00:00Z,2026-01-01T00:00:02Z
main;load;parse_config_file,2026-01-01T00:00:02Z,2026-01-01T00:00:07Z
main;run;step,2026-01-01T00:00:07Z,2026-01-01T00:00:15Z
main;run;step,2026-01-01T00:00:15Z,2026-01-01T00:00:21Z
main;run;flush,2026-01-01T00:00:21Z,2026-01-01T00:00:24Z
main;watch,2026-01-01T00:00:03Z,
main;watch;poll,2026-01-01T00:00:04Z,
";

fn plan_request(bytes: &[u8], request: &Request) -> Plan {
    let table = input::read(bytes).unwrap();
    plan::plan(&table, request, Options::default()).unwrap()
}

fn read(path: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).unwrap()
}

fn fixture(path: &str) -> Plan {
    plan_bytes(&read(path))
}

fn dark(max_height: u32) -> Style {
    Style {
        theme: Theme::Dark,
        width: 800,
        height: Height::AtMost(max_height),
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
    if let Height::AtMost(max) = style.height {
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

/// Checks that each span the plan keeps is drawn as a solid bar, that open
/// ones fade out, and that every lane and legend entry is named. Flame
/// charts label bars only where the name fits, so only the root's is sure.
fn assert_every_span_drawn(plan: &Plan, style: &Style) {
    let svg = draw::svg(plan, style);
    let full = serde_json::to_value(plan).unwrap();
    let mut spans = 0;
    let mut open = 0;
    let mut count = |span: &Value| {
        spans += 1;
        open += usize::from(span["open"] == true);
    };
    let mut names = Vec::new();
    if full["chart"] == "flamechart" {
        full["spans"]
            .as_array()
            .unwrap()
            .iter()
            .for_each(&mut count);
        names.push(&full["spans"][0]["name"]);
    } else {
        for lane in full["lanes"].as_array().unwrap() {
            names.push(&lane["name"]);
            for span in lane["rows"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|r| r.as_array().unwrap())
            {
                count(span);
            }
        }
    }
    for name in names.iter().filter_map(|n| n.as_str()) {
        assert!(
            svg.contains(&format!("\n{name}\n</text>")),
            "no label for {name}"
        );
    }
    assert!(spans > 0);
    let keys = full["keys"].as_array().unwrap();
    let others = keys.iter().filter(|k| k["meaning"] == "other").count();
    let swatches = if full["chart"] == "flamechart" && full["color"].is_null() {
        0
    } else {
        keys.len() - others + usize::from(others > 0)
    };
    for key in keys.iter().filter(|_| swatches > 0) {
        if key["meaning"] == "other" {
            continue;
        }
        let value = key["value"].as_str().unwrap();
        assert!(
            svg.contains(&format!("\n{value}\n</text>")),
            "no legend entry for {value}"
        );
    }
    let background = usize::from(style.theme == Theme::Light);
    let rects = |opacity: &str| {
        let opacity = format!(r#"opacity="{opacity}" fill"#);
        svg.split("<rect")
            .skip(1)
            .filter(|r| r.split("/>").next().unwrap().contains(&opacity))
            .count()
    };
    assert_eq!(rects("1"), spans + swatches + background);
    assert_eq!(rects("0.7"), open);
    if let Height::AtMost(max) = style.height {
        assert!(svg_height(&svg) <= max, "taller than {max}");
    }
}

#[test]
fn every_fixture_draws_every_span() {
    let mut many = String::from("host,at,state\n");
    for host in 0..30 {
        many += &format!("h{host},2026-01-01,on\nh{host},2026-01-02,off\n");
    }
    let mut plans: Vec<Plan> = [
        "synthetic/ci-runs.json",
        "synthetic/run-steps.json",
        "derived/ha-states.json",
        "derived/ha-sensors.json",
    ]
    .iter()
    .map(|path| timeline_bytes(&read(path)))
    .collect();
    plans.push(timeline_bytes(many.as_bytes()));
    plans.push(flamechart_bytes(&read("synthetic/run-steps.json"), None));
    plans.push(flamechart_bytes(
        &read("synthetic/run-steps.json"),
        Some("type"),
    ));
    plans.push(flamechart_bytes(FOLDED, None));
    for plan in &plans {
        assert_every_span_drawn(plan, &Style::saved());
        assert_every_span_drawn(plan, &dark(26 * 16));
    }
}

#[test]
fn state_changes_with_a_gap_and_an_open_end() {
    let plan = timeline_bytes(
        b"entity_id,state,last_changed
switch.porch,off,2026-01-05T00:00:00Z
switch.porch,on,2026-01-05T06:00:00Z
switch.porch,unavailable,2026-01-05T09:00:00Z
switch.porch,on,2026-01-05T09:20:00Z
switch.porch,off,2026-01-05T18:00:00Z
light.kitchen_with_a_very_long_name_that_will_not_fit,on,2026-01-05T03:00:00Z
light.kitchen_with_a_very_long_name_that_will_not_fit,off,2026-01-05T04:00:00Z
",
    );
    let svg = draw::svg(&plan, &dark(240));
    assert!(svg_height(&svg) <= 240);
    insta::assert_snapshot!(svg);
}

#[test]
fn overlapping_runs_and_one_still_running() {
    let plan = timeline_bytes(
        br#"[
{"pipeline": "build", "started_at": "2026-03-02T10:00:00Z", "finished_at": "2026-03-02T10:20:00Z", "result": "succeeded"},
{"pipeline": "build", "started_at": "2026-03-02T10:10:00Z", "finished_at": "2026-03-02T10:25:00Z", "result": "failed"},
{"pipeline": "build", "started_at": "2026-03-02T10:25:00Z", "finished_at": "2026-03-02T10:40:00Z", "result": "succeeded"},
{"pipeline": "deploy", "started_at": "2026-03-02T10:30:00Z", "finished_at": null, "result": null}
]"#,
    );
    insta::assert_snapshot!(draw::svg(&plan, &Style::saved()));
}

#[test]
fn parallel_jobs_in_shaded_bands() {
    let plan = flamechart_bytes(&read("synthetic/run-steps.json"), None);
    insta::assert_snapshot!(draw::svg(&plan, &Style::saved()));
}

#[test]
fn folded_stacks_colored_by_name() {
    let plan = flamechart_bytes(FOLDED, None);
    insta::assert_snapshot!(draw::svg(&plan, &dark(26 * 16)));
}

#[test]
fn warnings_are_drawn_under_every_kind_of_chart() {
    let mut lanes = String::from("host,at,state\n");
    for host in 0..30 {
        lanes += &format!("h{host},2026-01-01,on\nh{host},2026-01-02,off\n");
    }
    let charts = [
        (fixture("synthetic/ci-runs.json"), "left out 23 lines:"),
        (
            timeline_bytes(lanes.as_bytes()),
            "left out 6 lanes: h24, h25, h26, h27, h28, …",
        ),
        (
            flamechart_bytes(&read("synthetic/run-steps.json"), None),
            "left out 3 spans with no started_at: Docs, build, publish",
        ),
    ];
    for (plan, warning) in &charts {
        for style in [Style::saved(), dark(26 * 16)] {
            let svg = draw::svg(plan, &style);
            assert!(svg.contains(&format!("\n{warning}")), "{warning}");
            assert_eq!(svg.matches("\n⚠\n").count(), 1);
        }
    }
}

#[test]
fn long_warnings_wrap_onto_two_lines_and_end_in_an_ellipsis() {
    let plan = fixture("synthetic/ci-runs.json");
    let svg = draw::svg(
        &plan,
        &Style {
            width: 420,
            ..Style::saved()
        },
    );
    let text: Vec<&str> = svg
        .split("</text>")
        .filter_map(|t| t.rsplit_once('>').map(|(_, text)| text.trim()))
        .filter(|t| !t.is_empty())
        .collect();
    let at = text.iter().position(|t| *t == "⚠").unwrap();
    assert!(text[at + 1].starts_with("left out 23 lines: build"));
    assert!(!text[at + 1].ends_with('…'));
    assert!(text[at + 2].ends_with('…'), "{}", text[at + 2]);
    assert_eq!(text.len(), at + 3);
}

#[test]
fn deep_flame_charts_get_thin_unlabeled_rows_to_fit_the_terminal() {
    let mut csv = String::from("id,parent_id,name,start,end\n");
    for i in 1..=64 {
        let parent = if i == 1 {
            String::new()
        } else {
            (i - 1).to_string()
        };
        csv += &format!(
            "{i},{parent},step {i},2026-01-01T00:{:02}:00Z,2026-01-01T02:00:00Z\n",
            i / 2
        );
    }
    let plan = flamechart_bytes(csv.as_bytes(), None);
    let inline = draw::svg(&plan, &dark(30 * 16));
    assert!(svg_height(&inline) <= 30 * 16);
    assert!(!inline.contains("\nstep 64\n</text>"));
    let file = draw::svg(&plan, &Style::saved());
    assert!(file.contains("\nstep 64\n</text>"));
}

#[test]
fn a_height_to_fill_sets_line_charts_and_caps_bars_at_full_height() {
    let fill = |height| Style {
        height: Height::Fill(height),
        ..dark(0)
    };
    let line = fixture("synthetic/daily-users.csv");
    for height in [300, 901] {
        assert_eq!(svg_height(&draw::svg(&line, &fill(height))), height);
    }
    let lanes = timeline_bytes(&read("synthetic/ci-runs.json"));
    let natural = svg_height(&draw::svg(&lanes, &Style::saved()));
    let tall = svg_height(&draw::svg(&lanes, &fill(2000)));
    assert!(natural < tall && tall < 2000, "{natural} {tall}");
}

#[test]
fn time_axes_name_the_zone_they_show() {
    let table = input::read(
        b"day,v\n2026-10-31T00:00:00-07:00,1\n2026-11-01T00:00:00-07:00,2\n2026-11-02T00:00:00-08:00,3\n",
    )
    .unwrap();
    let request = Request::Linechart {
        x: None,
        y: Vec::new(),
        by: Vec::new(),
    };
    let options = Options {
        zone: Zone::named("America/Los_Angeles").unwrap(),
        ..Options::default()
    };
    let plan = plan::plan(&table, &request, options).unwrap();
    assert!(draw::svg(&plan, &Style::saved()).contains("\nday (PDT/PST)\n</text>"));
}

const DARK_MODERN: [&str; 16] = [
    "000000", "cd3131", "0dbc79", "e5e510", "2472c8", "bc3fbc", "11a8cd", "e5e5e5", "666666",
    "f14c4c", "23d18b", "f5f543", "3b8eea", "d670d6", "29b8db", "e5e5e5",
];
const LIGHT_MODERN: [&str; 16] = [
    "000000", "cd3131", "107c10", "949800", "0451a5", "bc05bc", "0598bc", "555555", "666666",
    "f14c4c", "14ce14", "b5ba00", "3b8eea", "d670d6", "29b8db", "a5a5a5",
];

fn rgb(hex: &str) -> [u8; 3] {
    let n = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}

/// VS Code's terminal colors, as it answers them.
fn terminal(background: &str, foreground: &str, ansi: [&str; 16]) -> Style {
    Style {
        theme: Theme::Terminal(TerminalColors {
            foreground: rgb(foreground),
            background: rgb(background),
            ansi: ansi.map(|c| Some(rgb(c))),
        }),
        width: 800,
        height: Height::Auto,
    }
}

/// A line chart with a line for each of `n` series.
fn series(n: usize) -> Plan {
    let mut csv = String::from("time,users,platform\n");
    for i in 0..n {
        for day in ["2026-01-01", "2026-01-02"] {
            csv.push_str(&format!("{day},{},p{i}\n", i + 1));
        }
    }
    plan_bytes(csv.as_bytes())
}

/// The colors of the lines drawn, leaving out the legend's swatches.
fn line_colors(svg: &str) -> Vec<String> {
    svg.split("<polyline")
        .filter(|p| p.contains(r#"stroke-width="3" points="#))
        .map(|p| p.split_once("stroke=\"#").unwrap().1[..6].to_lowercase())
        .collect()
}

/// WCAG contrast between two colors.
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let linear = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = |c: [u8; 3]| 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]);
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn inline_charts_take_the_terminals_colors() {
    let svg = draw::svg(&series(3), &terminal("181818", "cccccc", DARK_MODERN));
    let mut lines = line_colors(&svg);
    lines.sort();
    // Blue, yellow and red, in VS Code's Dark Modern
    assert_eq!(lines, ["2472c8", "cd3131", "e5e510"]);
    assert!(svg.contains(r##"fill="#CCCCCC""##));
}

#[test]
fn faint_lines_are_darkened_on_a_light_background() {
    let svg = draw::svg(&series(6), &terminal("f8f8f8", "3b3b3b", LIGHT_MODERN));
    let lines = line_colors(&svg);
    assert_eq!(lines.len(), 6);
    assert!(lines.contains(&"0451a5".to_owned()), "{lines:?}");
    // Light Modern's yellow, and its bright yellow, are too faint
    assert!(!lines.iter().any(|c| c == "949800" || c == "b5ba00"));
    for line in &lines {
        assert!(contrast(rgb(line), rgb("f8f8f8")) >= 3.0, "{line}");
    }
}

#[test]
fn lines_fall_back_to_tableau_when_the_palette_wont_do() {
    let tableau_blue = "4e79a7".to_owned();
    let dark = terminal("181818", "cccccc", DARK_MODERN);
    assert!(line_colors(&draw::svg(&series(7), &dark)).contains(&tableau_blue));

    // Cyan as blue as blue: fine until a chart needs both
    let mut alike = DARK_MODERN;
    alike[6] = "2472c9";
    let alike = terminal("181818", "cccccc", alike);
    assert!(!line_colors(&draw::svg(&series(3), &alike)).contains(&tableau_blue));
    assert!(line_colors(&draw::svg(&series(4), &alike)).contains(&tableau_blue));
}

#[test]
fn lines_show_even_on_a_mid_gray_background() {
    let pure = [
        "000000", "ff0000", "00ff00", "ffff00", "0000ff", "ff00ff", "00ffff", "ffffff", "000000",
        "ff0000", "00ff00", "ffff00", "0000ff", "ff00ff", "00ffff", "ffffff",
    ];
    for count in [6, 7] {
        let svg = draw::svg(&series(count), &terminal("757575", "ffffff", pure));
        for line in line_colors(&svg) {
            assert!(
                contrast(rgb(&line), rgb("757575")) >= 3.0,
                "{count} lines: {line}"
            );
        }
    }
}

#[test]
fn states_take_the_palettes_green_and_red() {
    let plan = timeline_bytes(
        b"entity,state,last_changed
a,on,2026-01-01T00:00:00Z
a,unavailable,2026-01-01T01:00:00Z
a,on,2026-01-01T02:00:00Z
b,on,2026-01-01T00:00:00Z
",
    );
    let svg = draw::svg(&plan, &terminal("181818", "cccccc", DARK_MODERN));
    assert!(svg.contains(r##"fill="#0DBC79""##) && svg.contains(r##"fill="#CD3131""##));

    let mut five = String::from("entity,state,last_changed\n");
    for (i, state) in ["v1", "v2", "v3", "v4", "v5"].iter().enumerate() {
        five.push_str(&format!(
            "a,{state},2026-01-01T0{i}:00:00Z\nb,{state},2026-01-01T0{i}:00:00Z\n"
        ));
    }
    let svg = draw::svg(
        &timeline_bytes(five.as_bytes()),
        &terminal("181818", "cccccc", DARK_MODERN),
    );
    assert!(
        svg.contains(r##"fill="#4E79A7""##),
        "more than four others use Tableau"
    );
}
