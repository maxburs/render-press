//! Drawn charts: checks of particular looks, pictures of some that the
//! fixtures' pictures, in `unchanged.rs`, don't show, and for every fixture a
//! check that each line or span the plan keeps is actually drawn.
//! `pictures/mod.rs` says how to view the pictures and accept changed ones.

mod pictures;

use std::time::{Duration, Instant};

use render_press::charts::linechart::Quantity;
use render_press::charts::{
    self, ChartOptions, LegendPlace, Plan, Request, barchart, flamechart, linechart, timeline,
};
use render_press::draw::{Height, Style, TerminalColors, Theme};
use render_press::input;
use render_press::kit::scene::{Compression, Shape};
use render_press::plan::{Options, Zone};
use serde_json::Value;

fn plan_bytes(bytes: &[u8]) -> Plan {
    let request = Request::Linechart(linechart::Flags {
        x: None,
        y: Vec::new(),
        by: Vec::new(),
        ..Default::default()
    });
    plan_request(bytes, &request)
}

fn timeline_bytes(bytes: &[u8]) -> Plan {
    let request = Request::Timeline(timeline::Flags {
        start: None,
        end: None,
        duration: None,
        by: Vec::new(),
        color: None,
        ..Default::default()
    });
    plan_request(bytes, &request)
}

fn flamechart_bytes(bytes: &[u8], color: Option<&str>) -> Plan {
    let request = Request::Flamechart(flamechart::Flags {
        start: None,
        end: None,
        duration: None,
        name: None,
        color: color.map(str::to_owned),
        id: None,
        parent: None,
        path: None,
        ..Default::default()
    });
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
    charts::plan(table, request, Options::default()).unwrap()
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

/// Checks a chart against its picture, named after its kind of chart and
/// `name`. Charts drawn for a terminal leave out the background, so this puts
/// the terminal's behind them, or VS Code's dark one if the style has none.
fn assert_picture(name: &str, plan: &Plan, style: &Style) {
    let mut scene = plan.scene(style);
    let background = match style.theme {
        Theme::Light => None,
        Theme::Dark => Some(rgb("181818")),
        Theme::Terminal(colors) => Some(colors.background),
    };
    if let Some(color) = background {
        let size = (scene.width, scene.height);
        let covers =
            |s: &Shape| matches!(s, Shape::Rect { from: (0.0, 0.0), to, .. } if *to == size);
        assert!(!scene.shapes.iter().any(covers), "{name} has a background");
        let behind = Shape::Rect {
            from: (0.0, 0.0),
            to: size,
            color,
            opacity: 1.0,
        };
        scene.shapes.insert(0, behind);
    }
    let name = format!("{}__{name}", plan.chart());
    pictures::assert_picture(&name, scene.png(Compression::Balanced));
}

fn svg_height(svg: &str) -> u32 {
    let rest = svg.split_once(" height=\"").unwrap().1;
    rest.split_once('"').unwrap().0.parse().unwrap()
}

fn legend_color(plan: &Plan, style: &Style, name: &str) -> [u8; 3] {
    let scene = plan.scene(style);
    let at = scene
        .shapes
        .iter()
        .find_map(|shape| match shape {
            Shape::Text { text, at, .. } if text == name => Some(*at),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no legend entry for {name}"));
    scene
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Rect {
                from, to, color, ..
            } if (to.1 - from.1 - 8.0).abs() < 0.01
                && ((from.1 + to.1) / 2.0 - at.1).abs() < 0.01
                && to.0 <= at.0 =>
            {
                Some((from.0, *color))
            }
            _ => None,
        })
        .max_by(|(x, _), (other_x, _)| x.total_cmp(other_x))
        .map(|(_, color)| color)
        .unwrap_or_else(|| panic!("no swatch for {name}"))
}

fn assert_unique_legend_colors(plan: &Plan, style: &Style, names: &[&str]) {
    let colors: Vec<_> = names
        .iter()
        .map(|name| legend_color(plan, style, name))
        .collect();
    for (i, color) in colors.iter().enumerate() {
        assert!(
            !colors[..i].contains(color),
            "duplicate color for legend entry {}: {color:?}",
            names[i]
        );
    }
}

fn assert_color_drawn_in_bars(plan: &Plan, style: &Style, color: [u8; 3]) {
    let fill = format!("fill=\"#{:02X}{:02X}{:02X}\"", color[0], color[1], color[2]);
    let count = plan.svg(style).matches(&fill).count();
    assert!(count > 1, "color {color:?} appears only in the legend");
}

#[test]
fn side_by_side_bars_with_a_negative_value_and_a_gap() {
    let plan = plan_request(
        b"pipeline,result,runs\nbuild,succeeded,24\nbuild,failed,3\ntest,succeeded,18\ntest,failed,-2\npublish,succeeded,9",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    assert_picture(
        "side_by_side_bars_with_a_negative_value_and_a_gap",
        &plan,
        &Style::saved(),
    );
    assert_picture(
        "side_by_side_bars_in_a_dark_terminal",
        &plan,
        &terminal("1e1e1e", "d4d4d4", DARK_MODERN),
    );
}

#[test]
fn log_duration_bar_values_use_the_axis_unit() {
    let plan = plan_request(
        b"stage,took_ms\nbuild,2\ntest,8",
        &Request::Barchart(barchart::BarFlags {
            fields: barchart::Flags {
                y_log: true,
                ..Default::default()
            },
        }),
    );
    let svg = plan.svg(&Style::saved());
    assert!(svg.matches("2ms").count() >= 2, "{svg}");
    assert_picture("log_duration_value_labels", &plan, &Style::saved());
}

#[test]
fn percentages_use_a_percent_axis_and_range() {
    let data = b"service,load\napi,45%\ndatabase,70%";
    let bar = plan_request(
        data,
        &Request::Barchart(barchart::BarFlags {
            fields: barchart::Flags {
                y_max: vec![Quantity::parse("100%").unwrap()],
                ..Default::default()
            },
        }),
    );
    let plan = plan_request(
        data,
        &Request::Columnchart(barchart::ColumnFlags {
            fields: barchart::Flags {
                y_max: vec![Quantity::parse("100%").unwrap()],
                ..Default::default()
            },
        }),
    );
    for chart in [&bar, &plan] {
        assert_eq!(chart.explain()["units"], "load: %");
        let scene = chart.scene(&Style::saved());
        assert!(
            scene
                .shapes
                .iter()
                .any(|shape| matches!(shape, Shape::Text { text, .. } if text == "100")),
            "the percent axis does not reach 100"
        );
    }
    let log = plan_request(
        data,
        &Request::Barchart(barchart::BarFlags {
            fields: barchart::Flags {
                y_log: true,
                ..Default::default()
            },
        }),
    );
    assert!(
        log.scene(&Style::saved())
            .shapes
            .iter()
            .any(|shape| matches!(shape, Shape::Text { text, .. } if text == "load (%)"))
    );
    assert_picture("percent_column_values", &plan, &Style::saved());
}

#[test]
fn text_quantities_can_be_categories_as_written() {
    let plan = plan_request(
        b"plan,users\n4G,12\n5G,15\n6G,18",
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    assert_eq!(
        plan.explain()["categories"],
        serde_json::json!(["4G", "5G", "6G"])
    );
    let (_, warnings) = plan.scene_with_warnings(&Style::saved());
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_picture("text_quantities_as_categories", &plan, &Style::saved());
}

#[test]
fn repeated_text_quantities_split_categories_into_series() {
    let plan = plan_request(
        b"region,plan,users\neast,4G,12\neast,5G,15\nwest,4G,18\nwest,5G,21",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    assert_eq!(plan.explain()["by"], "plan");
    assert_eq!(plan.explain()["series"], serde_json::json!(["4G", "5G"]));
    assert_picture("text_quantities_as_series", &plan, &Style::saved());
}

#[test]
fn colors_stay_distinct_across_measure_panels() {
    let plan = plan_request(
        b"service,platform,users,sessions,took_ms\n\
          edge,ios,100,80,2\n\
          edge,android,90,70,4\n\
          cloud,ios,120,85,3\n\
          cloud,android,95,75,5",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let scene = plan.scene(&Style::saved());
    let legend_color = |name: &str| {
        let at = scene
            .shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::Text { text, at, .. } if text == name => Some(*at),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no legend entry for {name}"));
        scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect {
                    from, to, color, ..
                } if (to.1 - from.1 - 8.0).abs() < 0.01
                    && ((from.1 + to.1) / 2.0 - at.1).abs() < 0.01
                    && to.0 <= at.0 =>
                {
                    Some((from.0, *color))
                }
                _ => None,
            })
            .max_by(|(x, _), (other_x, _)| x.total_cmp(other_x))
            .map(|(_, color)| color)
            .unwrap_or_else(|| panic!("no swatch for {name}"))
    };
    assert_ne!(
        legend_color("ios · sessions"),
        legend_color("android"),
        "the sessions and duration panels reuse a color"
    );
    assert_ne!(
        legend_color("ios · users"),
        legend_color("ios"),
        "the users and duration panels reuse a color"
    );
    assert_picture("colors_across_measure_panels", &plan, &Style::saved());
}

#[test]
fn measures_without_series_have_their_own_colors_across_panels() {
    let csv = b"service,requests,cpu,memory\nweb,1200,58%,71%\napi,800,40%,64%\n";
    for request in [
        Request::Barchart(barchart::BarFlags::default()),
        Request::Columnchart(barchart::ColumnFlags::default()),
    ] {
        let plan = plan_request(csv, &request);
        assert_unique_legend_colors(&plan, &Style::saved(), &["requests", "cpu", "memory"]);
    }
}

#[test]
fn state_series_keep_their_colors_and_have_unique_legends() {
    let failed_first = b"service,status,users,sessions,took_ms\n\
edge,failed,12,9,40\n\
edge,passed,95,72,31\n\
cloud,failed,9,8,44\n\
cloud,passed,97,60,30";
    let passed_first = b"service,status,users,sessions,took_ms\n\
edge,passed,95,72,31\n\
edge,failed,12,9,40\n\
cloud,passed,97,60,30\n\
cloud,failed,9,8,44";
    let names = [
        "failed · users",
        "failed · sessions",
        "failed",
        "passed · users",
        "passed · sessions",
        "passed",
    ];
    let styles = [
        (Style::saved(), Some((rgb("E15759"), rgb("59A14F")))),
        (
            terminal("181818", "cccccc", DARK_MODERN),
            Some((rgb("CD3131"), rgb("0DBC79"))),
        ),
        (terminal("767676", "cccccc", DARK_MODERN), None),
    ];
    let mut pictured = None;
    for csv in [failed_first, passed_first] {
        let plan = plan_request(csv, &Request::Barchart(barchart::BarFlags::default()));
        for (style, expected) in &styles {
            assert_unique_legend_colors(&plan, style, &names);
            let red = legend_color(&plan, style, "failed");
            let green = legend_color(&plan, style, "passed");
            if let Some((expected_red, expected_green)) = expected {
                assert_eq!(red, *expected_red);
                assert_eq!(green, *expected_green);
            }
            assert!(red[0] > red[1] && red[0] > red[2], "failed isn't red");
            assert!(
                green[1] > green[0] && green[1] > green[2],
                "passed isn't green"
            );
            assert_color_drawn_in_bars(&plan, style, red);
            assert_color_drawn_in_bars(&plan, style, green);
        }
        if pictured.is_none() {
            pictured = Some(plan);
        }
    }
    assert_picture(
        "state_series_colors_across_measure_panels",
        pictured.as_ref().unwrap(),
        &Style::saved(),
    );
}

#[test]
fn off_state_colors_stay_shared_and_out_of_measure_series() {
    let plan = plan_request(
        b"service,status,users,sessions,took_ms\n\
edge,failed,12,9,40\n\
edge,skipped,2,3,20\n\
edge,cancelled,3,2,18\n\
cloud,failed,9,8,44\n\
cloud,skipped,1,2,17\n\
cloud,cancelled,2,1,16",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let names = [
        "failed · users",
        "failed · sessions",
        "skipped · users",
        "skipped · sessions",
        "cancelled · users",
        "cancelled · sessions",
    ];
    for style in [Style::saved(), terminal("767676", "cccccc", DARK_MODERN)] {
        assert_unique_legend_colors(&plan, &style, &names);
        let off = legend_color(&plan, &style, "skipped");
        assert_eq!(legend_color(&plan, &style, "cancelled"), off);
        assert_eq!(off[0], off[1]);
        assert_eq!(off[1], off[2]);
        assert_color_drawn_in_bars(&plan, &style, off);
        for name in names {
            let color = legend_color(&plan, &style, name);
            assert_ne!(color, off, "{name} reuses the Off-state color");
            assert_color_drawn_in_bars(&plan, &style, color);
        }
    }
}

#[test]
fn unrecognized_status_series_get_distinct_colors() {
    let plan = plan_request(
        b"service,status,runs\n\
edge,alpha,1\n\
edge,bravo,2\n\
edge,charlie,3\n\
edge,delta,4\n\
edge,echo,5\n\
edge,foxtrot,6\n\
edge,golf,7\n\
edge,hotel,8\n\
cloud,alpha,2\n\
cloud,bravo,3\n\
cloud,charlie,4\n\
cloud,delta,5\n\
cloud,echo,6\n\
cloud,foxtrot,7\n\
cloud,golf,8\n\
cloud,hotel,9",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let names = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
    ];
    for style in [Style::saved(), terminal("767676", "cccccc", DARK_MODERN)] {
        assert_unique_legend_colors(&plan, &style, &names);
        for name in names {
            assert_color_drawn_in_bars(&plan, &style, legend_color(&plan, &style, name));
        }
    }
}

#[test]
fn bar_colors_repeat_evenly_on_a_background_that_makes_some_alike() {
    let plan = plan_request(
        b"service,a,b,c,d,e,f,g,h,i,j\n\
edge,1,2,3,4,5,6,7,8,9,10\n\
cloud,2,3,4,5,6,7,8,9,10,11",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let style = terminal("7370a4", "ffffff", DARK_MODERN);
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let colors = names.map(|name| legend_color(&plan, &style, name));
    // The background leaves nine of the ten colors apart, so only one repeats.
    let distinct = std::collections::HashSet::from(colors);
    assert_eq!(distinct.len(), 9, "{colors:?}");
    assert_eq!(colors[9], colors[0], "{colors:?}");
}

#[test]
fn bars_use_the_whole_palette_before_a_color_repeats() {
    let plan = plan_request(
        b"service,status,users,sessions,took_ms\n\
edge,alpha,12,9,40\nedge,failed,95,72,31\nedge,passed,9,8,44\n\
cloud,alpha,97,60,30\ncloud,failed,12,9,40\ncloud,passed,95,72,31",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let style = Style {
        theme: Theme::Terminal(TerminalColors {
            foreground: rgb("ffffff"),
            background: rgb("7370a4"),
            ansi: [None; 16],
        }),
        ..Style::saved()
    };
    let names = [
        "alpha",
        "failed",
        "passed",
        "alpha · users",
        "alpha · sessions",
        "failed · users",
        "failed · sessions",
        "passed · users",
        "passed · sessions",
    ];
    let colors = names.map(|name| legend_color(&plan, &style, name));
    let distinct = std::collections::HashSet::from(colors);
    assert_eq!(distinct.len(), names.len(), "{colors:?}");
}

#[test]
fn series_colors_and_legend_entries_are_shared_across_measure_panels() {
    let plan = plan_request(
        &read("synthetic/daily-users.csv"),
        &Request::Barchart(barchart::BarFlags {
            fields: barchart::Flags {
                y: vec!["active_users".to_owned(), "release".to_owned()],
                ..Default::default()
            },
        }),
    );
    let scene = plan.scene(&Style::saved());
    let legend_color = |name: &str| {
        let at = scene
            .shapes
            .iter()
            .find_map(|shape| match shape {
                Shape::Text { text, at, .. } if text == name => Some(*at),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no legend entry for {name}"));
        scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect {
                    from, to, color, ..
                } if (to.1 - from.1 - 8.0).abs() < 0.01
                    && ((from.1 + to.1) / 2.0 - at.1).abs() < 0.01
                    && to.0 <= at.0 =>
                {
                    Some((from.0, *color))
                }
                _ => None,
            })
            .max_by(|(x, _), (other_x, _)| x.total_cmp(other_x))
            .map(|(_, color)| color)
            .unwrap_or_else(|| panic!("no swatch for {name}"))
    };
    let series = ["desktop", "mobile", "tablet", "web"];
    let mut colors = Vec::new();
    for name in series {
        assert_eq!(
            scene
                .shapes
                .iter()
                .filter(|shape| matches!(shape, Shape::Text { text, .. } if text == name))
                .count(),
            1,
            "expected one legend entry for {name}"
        );
        let color = legend_color(name);
        assert!(
            !colors.contains(&color),
            "series colors should be distinct: {colors:?} and {color:?}"
        );
        colors.push(color);
    }
}

#[test]
fn columns_leave_a_missing_day_on_the_time_axis() {
    let plan = plan_request(
        b"day,count\n2026-03-01,3\n2026-03-02,4\n2026-03-04,8\n2026-03-05,5",
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    assert_picture(
        "columns_leave_a_missing_day_on_the_time_axis",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn column_time_labels_align_to_the_grid_and_keep_missing_places() {
    let mut csv = String::from("time,count\n");
    for hour in 8..=16 {
        if hour != 10 {
            csv.push_str(&format!("2026-01-02T{hour:02}:00:00Z,{}\n", hour - 7));
        }
    }
    let plan = plan_request(
        csv.as_bytes(),
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    let style = Style {
        width: 1200,
        ..Style::saved()
    };
    let scene = plan.scene(&style);
    let times: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Text { text, .. } if text.len() == 5 && text.as_bytes()[2] == b':' => {
                Some(text.as_str())
            }
            _ => None,
        })
        .collect();
    assert!(times.iter().all(|time| time.ends_with(":00")), "{times:?}");
    assert!(times.contains(&"10:00"), "{times:?}");
    assert_picture("hourly_columns_grid_ticks", &plan, &style);

    let telemetry = plan_request(
        &read("synthetic/build-telemetry.csv"),
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    let times: Vec<_> = telemetry
        .scene(&Style::saved())
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Text { text, .. } if text.len() == 5 && text.as_bytes()[2] == b':' => {
                Some(text.clone())
            }
            _ => None,
        })
        .collect();
    assert!(
        times.iter().all(|time| {
            time[3..5]
                .parse::<u32>()
                .is_ok_and(|minute| minute % 15 == 0)
        }),
        "{times:?}"
    );
}

#[test]
fn column_time_labels_name_the_columns_times_in_the_charts_zone() {
    let start: jiff::Timestamp = "2026-03-02T00:00:00Z".parse().unwrap();
    let rows: String = (0..16)
        .map(|i| format!("{},{}\n", start + jiff::Span::new().hours(3 * i), i + 1))
        .collect();
    let plan = charts::plan(
        input::read(format!("time,count\n{rows}").as_bytes()).unwrap(),
        &Request::Columnchart(barchart::ColumnFlags::default()),
        Options {
            zone: Zone::named("America/Los_Angeles").unwrap(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_picture("three_hour_columns_la_grid_ticks", &plan, &Style::saved());
}

#[test]
fn column_names_slant_to_fit_and_a_sequence_leaves_some_out() {
    let services = [
        "alpha-service",
        "billing-api",
        "checkout-web",
        "device-registry",
        "email-sender",
        "feature-flags",
        "gateway",
        "history-store",
        "identity-provider",
        "job-scheduler",
        "kafka-bridge",
        "ledger-writer",
        "metrics-collector",
        "notification-hub",
    ];
    let shards: Vec<_> = (0..30)
        .map(|i| format!("integration-tests-shard-{i}"))
        .collect();
    for (picture, names) in [
        ("names_slanted_to_fit", services.map(str::to_owned).to_vec()),
        ("sequence_names_left_out", shards),
    ] {
        let rows = names.iter().enumerate();
        let rows: String = rows
            .map(|(i, name)| format!("{name},{}\n", 40 + i * 37 % 60))
            .collect();
        let plan = plan_request(
            format!("name,runs\n{rows}").as_bytes(),
            &Request::Columnchart(barchart::ColumnFlags::default()),
        );
        let (_, warnings) = plan.scene_with_warnings(&Style::saved());
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_picture(picture, &plan, &Style::saved());
    }
}

/// Names that need less height once the plots are shorter give it back.
#[test]
fn a_set_height_is_used_in_full_whatever_the_names_need() {
    let rows = |row: &dyn Fn(usize) -> String| (0..10).map(row).collect::<String>();
    let letters = rows(&|i| format!("integration-{},2.6\n", char::from(b'a' + i as u8)));
    let nine = letters.lines().take(9).collect::<Vec<_>>().join("\n");
    let squares = rows(&|i| format!("integration-tests-shard-{},{i}\n", i * i));
    let panels = rows(&|i| format!("payments-{},1,12,128,80%\n", char::from(b'a' + i as u8)));
    for (table, y_log, height) in [
        (format!("name,runs\n{nine}"), false, 240),
        (format!("name,runs\n{squares}"), true, 240),
        (format!("name,a,b_ms,c_mb,rate\n{panels}"), false, 480),
    ] {
        let request = Request::Columnchart(barchart::ColumnFlags {
            fields: barchart::Flags {
                y_log,
                ..Default::default()
            },
        });
        let scene = plan_request(table.as_bytes(), &request).scene(&Style {
            height: Height::Fill(height),
            ..Style::saved()
        });
        assert_eq!(scene.height, f64::from(height), "{table}");
    }
}

#[test]
fn small_values_keep_zero_on_the_value_axis() {
    use render_press::kit::scene::{Anchor, Shape};

    let plan = plan_request(
        b"service,value\na,0.00052\nb,0.00123",
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let scene = plan.scene(&Style::saved());
    let ticks: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Text {
                text,
                at,
                anchor: Anchor::Top,
                ..
            } if at.0 < scene.width / 2.0 => text.parse::<f64>().ok(),
            _ => None,
        })
        .collect();
    assert!(ticks.contains(&0.0), "{ticks:?}");
    assert_picture("small_values_keep_zero_tick", &plan, &Style::saved());
}

#[test]
fn bar_value_ticks_in_a_panel_keep_a_regular_step() {
    use render_press::kit::scene::{Anchor, Shape};

    let plan = plan_request(
        &read("synthetic/daily-users.csv"),
        &Request::Barchart(barchart::BarFlags::default()),
    );
    let scene = plan.scene(&Style::saved());
    let ticks: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Text {
                text,
                at,
                anchor: Anchor::Top,
                ..
            } if at.0 < scene.width / 2.0 => text.replace(',', "").parse::<u32>().ok(),
            _ => None,
        })
        .collect();
    assert!(ticks.len() >= 3, "{ticks:?}");
    let step = ticks[1] - ticks[0];
    assert!(
        ticks.windows(2).all(|pair| pair[1] - pair[0] == step),
        "{ticks:?}"
    );
    assert!(
        ticks.last().is_some_and(|&last| last >= 13_604),
        "{ticks:?}"
    );

    // A label at --y-min that overflows the pane leaves out only that tick.
    let plan = plan_request(
        b"name,v\na,1200000\nb,1800000",
        &Request::Barchart(barchart::BarFlags {
            fields: barchart::Flags {
                y_min: vec![Quantity::parse("1000000").unwrap()],
                y_max: vec![Quantity::parse("2000000").unwrap()],
                ..Default::default()
            },
        }),
    );
    let scene = plan.scene(&Style::saved());
    let labels = scene
        .shapes
        .iter()
        .filter(
            |s| matches!(s, Shape::Text { text, anchor: Anchor::Top, .. } if text.contains(',')),
        )
        .count();
    assert!(labels >= 3, "{labels}");
}

#[test]
fn a_lone_bar_has_room_for_a_value_in_the_millions() {
    let request = Request::Barchart(barchart::BarFlags::default());
    let svg = plan_request(b"step,runs\nbuild,8000000", &request).svg(&Style::saved());
    let row = text_y(&svg, "build");
    let on_row: Vec<_> = texts(&svg).into_iter().filter(|t| t.1 == row).collect();
    assert!(on_row.iter().any(|t| t.2 == "8,000,000"), "{on_row:?}");
}

#[test]
fn narrow_columns_keep_first_categories_and_are_at_least_two_pixels_wide() {
    use render_press::kit::scene::Shape;

    let mut input = "group,status,runs,retries\n".to_owned();
    for i in 0..50 {
        for state in 0..5 {
            input.push_str(&format!("group-{i},state-{state},100000000,120000000\n"));
        }
    }
    let plan = plan_request(
        input.as_bytes(),
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    let style = Style {
        width: 240,
        ..Style::saved()
    };
    let (scene, warnings) = plan.scene_with_warnings(&style);
    assert!(warnings[0].contains("left out"), "{warnings:?}");
    assert!(
        plan.warnings()
            .iter()
            .any(|w| w.contains("left out 40 categories")),
        "{:?}",
        plan.warnings()
    );
    let warning_text = |scene: &render_press::kit::scene::Scene| {
        scene
            .shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let warnings_on_chart = warning_text(&scene);
    assert_eq!(warnings_on_chart.matches("left out").count(), 1);
    assert!(
        warnings_on_chart.contains("left out 43 categories"),
        "{warnings_on_chart}"
    );
    assert!(!warnings_on_chart.contains("left out 40 categories"));
    assert!(!warnings_on_chart.contains("left out 3 categories"));
    let bars: Vec<_> = scene
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Rect { from, to, .. } if to.1 - from.1 > 10.0 && *from != (0.0, 0.0) => {
                Some(to.0 - from.0)
            }
            _ => None,
        })
        .collect();
    assert!(bars.len() >= 70 && bars.len() < 100, "{bars:?}");
    assert!(bars.iter().all(|w| *w >= 2.0), "{bars:?}");
    assert_picture("columns_capped_to_fit", &plan, &style);
    let (wide, wide_warnings) = plan.scene_with_warnings(&Style::saved());
    assert!(wide_warnings.is_empty(), "{wide_warnings:?}");
    let wide_warning = warning_text(&wide);
    assert!(
        wide_warning.contains("left out 40 categories"),
        "{wide_warning}"
    );
    assert!(!wide_warning.contains("left out 43 categories"));
}

#[test]
fn months_stay_in_input_order_and_log_bars_skip_nonpositive_values() {
    let plan = plan_request(
        b"month,runs\n2026-03,10\n2026-01,100\n2026-02,0",
        &Request::Columnchart(barchart::ColumnFlags {
            fields: barchart::Flags {
                y_log: true,
                ..Default::default()
            },
        }),
    );
    assert_eq!(
        plan.explain()["categories"],
        serde_json::json!(["2026-03", "2026-01", "2026-02"])
    );
    assert!(
        plan.warnings()
            .iter()
            .any(|w| w.contains("--y-log left out 1"))
    );
    let svg = plan.svg(&Style::saved());
    assert!(svg.find("\n2026-03\n").unwrap() < svg.find("\n2026-01\n").unwrap());
}

#[test]
fn subsecond_date_labels_keep_their_time_and_no_title_when_hidden() {
    let plan = plan_request(
        b"at,count\n2026-03-01T00:00:00.100Z,3\n2026-03-01T00:00:00.200Z,5\n2026-03-01T00:00:00.300Z,6\n2026-03-01T00:00:00.400Z,7",
        &Request::Columnchart(barchart::ColumnFlags {
            fields: barchart::Flags {
                x: Some("at".into()),
                options: ChartOptions { x_title: Some(String::new()), ..Default::default() },
                ..Default::default()
            },
        }),
    );
    let svg = plan.svg(&Style::saved());
    assert!(svg.contains("00:00:00.1"), "{svg}");
    assert!(!svg.contains("(UTC)"), "{svg}");
}

#[test]
fn width_is_shared_by_the_panels_and_requested_height_includes_warnings() {
    let mut csv = "group,status,runs,took_ms\n".to_owned();
    for i in 0..10 {
        for state in 0..5 {
            csv.push_str(&format!("group-{i},state-{state},100000000,120000000\n"));
        }
    }
    let plan = plan_request(
        csv.as_bytes(),
        &Request::Columnchart(barchart::ColumnFlags::default()),
    );
    let style = Style {
        width: 240,
        height: Height::Fill(320),
        ..Style::saved()
    };
    let (scene, warnings) = plan.scene_with_warnings(&style);
    assert!(
        warnings.iter().all(|w| !w.contains("left out")),
        "{warnings:?}"
    );
    assert_eq!(scene.height, 320.0);
}

#[test]
fn horizontal_chart_height_includes_title_and_warnings() {
    let mut csv = "category,runs\n".to_owned();
    for i in 0..20 {
        let runs = if i == 0 { "unavailable" } else { "100000000" };
        csv.push_str(&format!("service-{i},{runs}\n"));
    }
    let plan = plan_request(
        csv.as_bytes(),
        &Request::Barchart(barchart::BarFlags::default()),
    );
    assert!(!plan.warnings().is_empty());
    let scene = plan.scene(&Style {
        height: Height::Fill(480),
        ..Style::saved()
    });
    assert_eq!(scene.height, 480.0);
}

#[test]
fn submillisecond_categories_keep_distinct_labels() {
    let plan = plan_request(
        b"at,count\n\
          2026-03-01T00:00:00.000100Z,3\n\
          2026-03-01T00:00:00.000900Z,5\n\
          2026-03-01T00:00:00.001700Z,6\n\
          2026-03-01T00:00:00.002500Z,7",
        &Request::Columnchart(barchart::ColumnFlags {
            fields: barchart::Flags {
                x: Some("at".into()),
                ..Default::default()
            },
        }),
    );
    assert_eq!(
        plan.explain()["categories"],
        serde_json::json!([
            "2026-03-01 00:00:00.0001",
            "2026-03-01 00:00:00.0009",
            "2026-03-01 00:00:00.0017",
            "2026-03-01 00:00:00.0025"
        ])
    );
    assert_picture(
        "submillisecond_categories_keep_distinct_labels",
        &plan,
        &Style::saved(),
    );
}

/// Checks that each line the plan keeps is drawn: one polyline per segment
/// of two or more points, and one circle per lone point or repeated x.
fn assert_every_line_drawn(plan: &Plan, style: &Style) {
    let svg = plan.svg(style);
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
    // Lines are 1.5 CSS pixels wide; legend swatches are wider.
    assert_eq!(svg.matches(r#"stroke-width="1.5" points="#).count(), paths);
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
    assert_picture(
        "gaps_lone_points_and_repeated_times",
        &plan,
        &Style::saved(),
    );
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
    assert_eq!(svg_height(&plan.svg(&dark(240))), 240);
    assert_picture("series_with_two_measures_on_one_axis", &plan, &dark(240));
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
    assert_picture(
        "durations_and_file_sizes_in_stacked_panels",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn png_is_twice_the_size() {
    let png =
        fixture("synthetic/daily-users-wide.json").png(&Style::saved(), Compression::Balanced);
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    assert_eq!(width, 1600);
}

#[test]
fn plans_draw_the_same_after_a_round_trip() {
    for path in ["derived/ha-sensors.json", "synthetic/build-telemetry.csv"] {
        let plan = fixture(path);
        let json: Value = serde_json::to_value(&plan).unwrap();
        let back: Plan = serde_json::from_value(json).unwrap();
        assert_eq!(
            plan.svg(&Style::saved()),
            back.svg(&Style::saved()),
            "{path}"
        );
    }
}

#[test]
fn plans_saved_before_the_options_still_draw() {
    for chart in ["linechart", "timeline", "flamechart"] {
        let saved: Value = serde_json::from_slice(&read(&format!("plans/{chart}.json"))).unwrap();
        let plan: Plan = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(serde_json::to_value(&plan).unwrap(), saved, "{chart}");
        assert!(plan.svg(&Style::saved()).starts_with("<svg"));
    }
}

#[test]
fn plans_saved_with_no_other_type_for_clocks_still_draw() {
    let plan = plan_bytes(b"at,cpu\n10:30:00,1\n10:31:00,2\n10:32:00,3\n");
    let mut saved = serde_json::to_value(&plan).unwrap();
    let doubt = &mut saved["columns"][0]["caveats"]["doubt"];
    assert_eq!(doubt["other"], "datetime");
    doubt["other"] = Value::Null;
    let plan: Plan = serde_json::from_value(saved).unwrap();
    assert!(plan.warnings().join("\n").contains("--type at=datetime"));
}

/// Checks that each span the plan keeps is drawn as a solid bar, that open
/// ones fade out, and that every lane and legend entry is named. Flame
/// charts label bars only where the name fits, so only the root's is sure.
fn assert_every_span_drawn(plan: &Plan, style: &Style) {
    let svg = plan.svg(style);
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
    assert_picture("jobs_colored_by_type", &plans[6], &dark(26 * 16));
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
    assert!(svg_height(&plan.svg(&dark(240))) <= 240);
    assert_picture(
        "state_changes_with_a_gap_and_an_open_end",
        &plan,
        &dark(240),
    );
}

#[test]
fn numbered_devices_that_change_at_the_same_time() {
    let plan = timeline_bytes(
        b"time,device,state
2026-03-02T10:00:00,1,on
2026-03-02T10:00:00,2,off
2026-03-02T10:05:00,1,off
2026-03-02T10:05:00,2,on
2026-03-02T10:10:00,1,on
2026-03-02T10:10:00,2,off
",
    );
    assert_picture(
        "numbered_devices_that_change_at_the_same_time",
        &plan,
        &Style::saved(),
    );
}

/// A minute is about 0.08 pixels here, so each `opening` is a sliver over the
/// start of the next state, except that a 15 minute failure covers it.
#[test]
fn states_shorter_than_a_pixel() {
    let plan = timeline_bytes(
        b"time,door,state
2026-03-02T00:00,then a long state,closed
2026-03-04T00:00,then a long state,opening
2026-03-04T00:01,then a long state,open
2026-03-06T00:00,then a long state,closed
2026-03-02T00:00,then a failure,closed
2026-03-04T00:00,then a failure,opening
2026-03-04T00:01,then a failure,error
2026-03-04T00:16,then a failure,closed
2026-03-02T00:00,in a failure,error
2026-03-04T00:00,in a failure,opening
2026-03-04T00:01,in a failure,error
2026-03-02T00:00,at the end,closed
2026-03-07T23:59,at the end,opening
2026-03-08T00:00,at the end,open
",
    );
    assert_picture("states_shorter_than_a_pixel", &plan, &Style::saved());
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
    assert_picture(
        "overlapping_runs_and_one_still_running",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn a_state_under_a_later_bar_isnt_written() {
    let states = ["first", "a", "a", "a", "a", "a", "last"];
    let rows = states.iter().enumerate().map(|(i, state)| {
        format!(
            "build,2026-01-01T00:00:{:02}Z,2026-01-01T01:00:00Z,{state}\n",
            i * 5
        )
    });
    let csv = format!("job,start,end,status\n{}", rows.collect::<String>());
    let svg = timeline_bytes(csv.as_bytes()).svg(&Style::saved());
    let written = |state| texts(&svg).iter().filter(|t| t.2 == state).count();
    // The seventh bar goes on the first one's row. The legend names both.
    assert_eq!((written("first"), written("last")), (1, 2));
}

#[test]
fn a_timeline_of_offsets_from_the_start_of_a_run() {
    let plan = timeline_bytes(
        b"task,start_ms,end_ms,status
compile,0,2140,succeeded
compile,2300,2950,succeeded
unit tests,2140,4480,succeeded
lint,180,1320,failed
integration tests,2980,,running
package,4480,5260,succeeded
",
    );
    assert_picture(
        "a_timeline_of_offsets_from_the_start_of_a_run",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn a_timeline_of_clocks_from_the_start_of_a_recording() {
    let plan = timeline_bytes(
        b"start,end,speaker,topic
00:00:00,00:01:35,Host,intro
00:01:35,00:09:20,Guest,background
00:08:50,00:12:10,Host,background
00:12:10,00:31:45,Guest,demo
00:31:45,00:38:00,Host,questions
00:33:10,00:41:30,Guest,questions
",
    );
    assert_picture(
        "a_timeline_of_clocks_from_the_start_of_a_recording",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn a_flame_chart_far_from_0_counts_from_its_first_start() {
    let plan = flamechart_bytes(
        b"id,parent_id,name,ts_us,dur_us
1,,frame,8134299000,16400
2,1,script,8134299300,7100
3,2,update,8134299900,4200
4,1,layout,8134306600,3900
5,1,paint,8134310700,4300
",
        None,
    );
    assert_picture(
        "a_flame_chart_far_from_0_counts_from_its_first_start",
        &plan,
        &Style::saved(),
    );
}

#[test]
fn times_less_than_a_second_apart() {
    let plan = timeline_bytes(
        b"service,started_at,finished_at,status
gateway,2026-01-05T10:30:02.980Z,2026-01-05T10:30:03.210Z,200
auth,2026-01-05T10:30:02.991Z,2026-01-05T10:30:03.034Z,200
orders,2026-01-05T10:30:03.041Z,2026-01-05T10:30:03.198Z,500
database,2026-01-05T10:30:03.052Z,2026-01-05T10:30:03.187Z,200
auth,2026-01-05T10:30:03.199Z,2026-01-05T10:30:03.207Z,200
",
    );
    assert_picture("times_less_than_a_second_apart", &plan, &Style::saved());
}

#[test]
fn folded_stacks_colored_by_name() {
    let plan = flamechart_bytes(FOLDED, None);
    assert_picture("folded_stacks_colored_by_name", &plan, &dark(26 * 16));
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
            let svg = plan.svg(&style);
            assert!(svg.contains(&format!("\n{warning}")), "{warning}");
            assert_eq!(svg.matches("\n⚠\n").count(), 1);
        }
    }
    assert_picture("more_lanes_than_fit", &charts[1].0, &dark(26 * 16));
}

#[test]
fn long_warnings_wrap_onto_two_lines_and_end_in_an_ellipsis() {
    let plan = fixture("synthetic/ci-runs.json");
    let narrow = Style {
        width: 420,
        ..Style::saved()
    };
    let svg = plan.svg(&narrow);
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
    assert_picture("a_long_warning_in_a_narrow_chart", &plan, &narrow);
}

/// These took 25 s or more when a long warning was measured again for each
/// letter cut from it.
#[test]
fn a_very_long_warning_is_quick_to_draw() {
    let mut users = String::from("team,user,count\n");
    for user in 0..1600 {
        users += &format!("team-{},user-{user},5\n", user % 4);
    }
    let by_user = Request::Barchart(barchart::BarFlags {
        fields: barchart::Flags {
            x: Some("team".to_owned()),
            by: vec!["user".to_owned()],
            ..Default::default()
        },
    });
    let mut names = String::from("day,name,count\n");
    for name in 0..30 {
        let long = "x".repeat(5000);
        names += &format!("2026-01-01,{long}-{name},5\n2026-01-02,{long}-{name},6\n");
    }
    for (csv, request) in [
        (users, by_user),
        (names, Request::Linechart(linechart::Flags::default())),
    ] {
        let start = Instant::now();
        let plan = plan_request(csv.as_bytes(), &request);
        let svg = plan.svg(&Style::saved());
        let took = start.elapsed();
        assert!(svg.contains("left out"), "{}", plan.chart());
        assert!(took < Duration::from_secs(5), "took {took:?}");
    }
}

#[test]
fn deep_flame_charts_get_thin_unlabeled_rows_to_fit_the_terminal() {
    let levels = |count: i32| {
        let mut csv = String::from("id,parent_id,name,start,end\n");
        for i in 1..=count {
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
        flamechart_bytes(csv.as_bytes(), None)
    };
    // Rows a little shorter than usual still have names.
    let inline = levels(30).svg(&dark(30 * 16));
    assert!(inline.contains("\nstep 30\n</text>"));

    let plan = levels(64);
    let inline = plan.svg(&dark(30 * 16));
    assert!(svg_height(&inline) <= 30 * 16);
    assert!(!inline.contains("\nstep 64\n</text>"));
    let file = plan.svg(&Style::saved());
    assert!(file.contains("\nstep 64\n</text>"));
    assert_picture("64_levels_deep_in_a_terminal", &plan, &dark(30 * 16));
}

#[test]
fn a_height_to_fill_sets_line_charts_and_caps_bars_at_full_height() {
    let fill = |height| Style {
        height: Height::Fill(height),
        ..dark(0)
    };
    let line = fixture("synthetic/daily-users.csv");
    for height in [300, 901] {
        assert_eq!(svg_height(&line.svg(&fill(height))), height);
    }
    let lanes = timeline_bytes(&read("synthetic/ci-runs.json"));
    let natural = svg_height(&lanes.svg(&Style::saved()));
    let tall = svg_height(&lanes.svg(&fill(2000)));
    assert!(natural < tall && tall < 2000, "{natural} {tall}");
}

#[test]
fn time_axes_name_the_zone_they_show() {
    let rows =
        "2026-10-31T00:00:00-07:00,1\n2026-11-01T00:00:00-07:00,2\n2026-11-02T00:00:00-08:00,3\n";
    let options = Options {
        zone: Zone::named("America/Los_Angeles").unwrap(),
        ..Options::default()
    };
    let svg = |header: &str, x_title: Option<&str>| {
        let request = Request::Linechart(linechart::Flags {
            options: ChartOptions {
                x_title: x_title.map(str::to_owned),
                ..Default::default()
            },
            ..Default::default()
        });
        let table = input::read(format!("{header}\n{rows}").as_bytes()).unwrap();
        let plan = charts::plan(table, &request, options.clone()).unwrap();
        plan.svg(&Style::saved())
    };
    assert!(svg("day,v", None).contains("\nday (PDT/PST)\n</text>"));
    assert!(svg("day,v", Some("Day")).contains("\nDay (PDT/PST)\n</text>"));
    assert!(!svg("day,v", Some("")).contains("PDT"));
    // A column with no name is no `--x-title ""`.
    assert!(svg(",v", None).contains("\n (PDT/PST)\n</text>"));
}

#[test]
fn every_time_axis_that_crosses_midnight_dates_its_days() {
    let line = b"at,load\n2026-12-20T21:00:00Z,1\n2026-12-21T06:00:00Z,2\n";
    let bars = b"stack,start,end\nload;read,2026-12-20T21:00:00Z,2026-12-21T06:00:00Z\n";
    for plan in [
        plan_bytes(line),
        timeline_bytes(bars),
        flamechart_bytes(bars, None),
    ] {
        let svg = plan.svg(&Style::saved());
        assert!(texts(&svg).iter().any(|(_, _, text)| *text == "Dec 21"));
    }
}

/// Each text an SVG draws, with where: its x, its y and the text.
fn texts(svg: &str) -> Vec<(f64, f64, &str)> {
    svg.split("<text")
        .skip(1)
        .map(|t| {
            let attr = |name: &str| {
                let rest = t.split_once(&format!(" {name}=\"")).unwrap().1;
                rest.split('"').next().unwrap().parse().unwrap()
            };
            (attr("x"), attr("y"), t.split('\n').nth(1).unwrap())
        })
        .collect()
}

fn text_y(svg: &str, text: &str) -> f64 {
    let found = texts(svg).into_iter().find(|t| t.2 == text);
    found.unwrap_or_else(|| panic!("no {text:?}")).1
}

fn titled(title: &str) -> ChartOptions {
    ChartOptions {
        title: Some(title.to_owned()),
        ..Default::default()
    }
}

fn no_legend() -> ChartOptions {
    ChartOptions {
        legend: Some(LegendPlace::None),
        ..Default::default()
    }
}

fn line_options(bytes: &[u8], options: ChartOptions) -> Plan {
    let request = Request::Linechart(linechart::Flags {
        options,
        ..Default::default()
    });
    plan_request(bytes, &request)
}

fn timeline_options(bytes: &[u8], options: ChartOptions) -> Plan {
    let request = Request::Timeline(timeline::Flags {
        options,
        ..Default::default()
    });
    plan_request(bytes, &request)
}

fn flamechart_options(bytes: &[u8], options: ChartOptions) -> Plan {
    let request = Request::Flamechart(flamechart::Flags {
        options,
        ..Default::default()
    });
    plan_request(bytes, &request)
}

#[test]
fn a_title_goes_first_at_the_top_and_moves_the_rest_down() {
    let wide = read("synthetic/daily-users-wide.json");
    let runs = read("synthetic/ci-runs.json");
    let charts = [
        (
            plan_bytes(&wide),
            line_options(&wide, titled("Users")),
            "web",
        ),
        (
            timeline_bytes(&runs),
            timeline_options(&runs, titled("Users")),
            "succeeded",
        ),
    ];
    for (plain, titled, legend) in &charts {
        let (plain, titled) = (plain.svg(&Style::saved()), titled.svg(&Style::saved()));
        assert_eq!(texts(&titled)[0], (8.0, 14.0, "Users"));
        assert!(titled.contains("font-size=\"15\" fill=\"#333333\">\nUsers\n</text>"));
        assert_eq!(text_y(&titled, legend), text_y(&plain, legend) + 20.0);
    }
    assert_picture("a_title_above_a_legend", &charts[0].1, &Style::saved());
}

#[test]
fn an_empty_title_is_no_title() {
    let wide = read("synthetic/daily-users-wide.json");
    let plain = plan_bytes(&wide).svg(&Style::saved());
    assert_eq!(line_options(&wide, titled("")).svg(&Style::saved()), plain);
}

#[test]
fn legend_none_names_shared_panels_measures_in_their_title() {
    let wide = read("synthetic/daily-users-wide.json");
    let svg = line_options(&wide, no_legend()).svg(&Style::saved());
    let shown: Vec<&str> = texts(&svg).into_iter().map(|t| t.2).collect();
    assert!(shown.contains(&"web, mobile, desktop, tablet"));
    assert!(!shown.contains(&"web"));

    let users = read("synthetic/daily-users.csv");
    let svg = line_options(&users, no_legend()).svg(&Style::saved());
    let shown: Vec<&str> = texts(&svg).into_iter().map(|t| t.2).collect();
    for name in ["platform", "desktop", "mobile", "tablet"] {
        assert!(!shown.contains(&name), "{name} is in the legend");
    }
}

#[test]
fn legend_none_leaves_out_the_states_legend() {
    let steps = read("synthetic/run-steps.json");
    let charts = [
        (
            timeline_bytes(&steps),
            timeline_options(&steps, no_legend()),
        ),
        (
            flamechart_bytes(&steps, None),
            flamechart_options(&steps, no_legend()),
        ),
    ];
    for (plain, none) in &charts {
        let in_legend = |svg: &str| {
            let legend: Vec<_> = texts(svg).into_iter().filter(|t| t.1 == 13.0).collect();
            legend
                .into_iter()
                .map(|t| t.2.to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            in_legend(&plain.svg(&Style::saved())),
            ["result", "succeeded", "failed"]
        );
        assert!(in_legend(&none.svg(&Style::saved())).is_empty());
    }
}

#[test]
fn an_empty_x_title_leaves_it_out_with_its_unit_and_the_space_it_took() {
    let took = br#"{"render-press": "table",
  "columns": [{"name": "took", "type": "duration"}, {"name": "v", "type": "int"}],
  "rows": [{"took": 1000000000, "v": 1}, {"took": 2000000000, "v": 3}, {"took": 3000000000, "v": 2}]}"#;
    let x_title = |title: Option<&str>| {
        let request = Request::Linechart(linechart::Flags {
            x: Some("took".to_owned()),
            options: ChartOptions {
                x_title: title.map(str::to_owned),
                ..Default::default()
            },
            ..Default::default()
        });
        plan_request(took, &request).svg(&Style::saved())
    };
    assert!(x_title(None).contains("\ntook (s)\n</text>"));
    assert!(x_title(Some("Elapsed")).contains("\nElapsed (s)\n</text>"));
    assert!(!x_title(Some("")).contains("(s)"));

    let runs = read("synthetic/ci-runs.json");
    let no_title = ChartOptions {
        x_title: Some(String::new()),
        ..Default::default()
    };
    let plain = timeline_bytes(&runs).svg(&Style::saved());
    let untitled = timeline_options(&runs, no_title).svg(&Style::saved());
    assert!(!untitled.contains("finished_at"));
    let under_ticks = |svg: &str| f64::from(svg_height(svg)) - text_y(svg, "Oct 05");
    assert_eq!(under_ticks(&untitled) + 18.0, under_ticks(&plain));
}

/// The texts a line chart of a CSV table draws besides its tick labels.
fn line_names(csv: &str, flags: linechart::Flags, types: &[&str]) -> Vec<String> {
    let table = input::read(csv.as_bytes()).unwrap();
    let options = Options {
        types: types.iter().map(|t| t.to_string()).collect(),
        ..Options::default()
    };
    let plan = charts::plan(table, &Request::Linechart(flags), options).unwrap();
    let svg = plan.svg(&Style::saved());
    let names = texts(&svg).into_iter().map(|t| t.2.trim().to_owned());
    names
        .filter(|t| !t.starts_with(|c: char| c.is_ascii_digit()))
        .collect()
}

#[test]
fn a_unit_read_from_a_name_gives_way_to_the_axis_unit_in_titles() {
    let names = |csv: &str| line_names(csv, linechart::Flags::default(), &[]);
    let one = |name: &str| names(&format!("run,{name}\n1,1200\n2,3100\n"));
    assert_eq!(one("took_ms"), ["took (s)", "run"]);
    assert_eq!(one("Duration (ms)"), ["Duration (s)", "run"]);
    // A name that's only a unit is kept whole.
    assert_eq!(one("ms"), ["ms (s)", "run"]);

    let two = |a: &str, b: &str| names(&format!("run,{a},{b}\n1,1200,3\n2,3100,2\n"));
    assert_eq!(two("took_ms", "wait_s"), ["took", "wait", "(s)", "run"]);
    // So are names that would be the same without their units.
    let both = two("latency_ms", "latency_s");
    assert_eq!(both, ["latency_ms", "latency_s", "(s)", "run"]);
    let both = two("took_ms", "took");
    assert_eq!(both, ["took_ms (s)", "took", "run"]);
    // With no x, the x axis is titled `row`.
    assert_eq!(names("row_ms\n120\n310\n"), ["row_ms (ms)", "row"]);

    assert_eq!(names("elapsed_s,v\n0,1\n600,2\n"), ["v", "elapsed (min)"]);
}

#[test]
fn flags_decide_what_a_title_says_of_a_unit_in_a_name() {
    let csv = "run,took_min\n1,20\n2,50\n";
    let typed = |unit: &str| {
        let types = [format!("took_min={unit}")];
        line_names(csv, linechart::Flags::default(), &[&types[0]]).swap_remove(0)
    };
    // The unit the name has, which a warning suggests to settle it.
    assert_eq!(typed("min"), "took (min)");
    // With another, `min` isn't a unit, but a minimum, say.
    assert_eq!(typed("s"), "took_min (s)");
    // A name that keeps its unit still clashes with one that would lose it.
    let waits = "run,wait_ms,wait (ms)\n1,1200,3\n2,3100,2\n";
    let both = line_names(waits, linechart::Flags::default(), &["wait (ms)=number"]);
    assert_eq!(both, ["wait_ms (s)", "wait (ms)", "run"]);

    let title = |flags: linechart::Flags| line_names(csv, flags, &[]).swap_remove(0);
    let named = linechart::Flags {
        y_title: Some("Build time".to_owned()),
        ..Default::default()
    };
    assert_eq!(title(named), "Build time (min)");
    // A log axis's labels have their own units.
    let log = linechart::Flags {
        y_log: true,
        ..Default::default()
    };
    assert_eq!(title(log), "took");
}

#[test]
fn a_timeline_with_a_title_its_own_x_title_and_no_legend() {
    let plan = timeline_options(
        br#"[
{"pipeline": "build", "started_at": "2026-03-02T10:00:00Z", "finished_at": "2026-03-02T10:20:00Z", "result": "succeeded"},
{"pipeline": "build", "started_at": "2026-03-02T10:25:00Z", "finished_at": "2026-03-02T10:40:00Z", "result": "failed"},
{"pipeline": "deploy", "started_at": "2026-03-02T10:30:00Z", "finished_at": null, "result": null}
]"#,
        ChartOptions {
            title: Some("Builds and deploys on March 2".to_owned()),
            x_title: Some("Run time".to_owned()),
            legend: Some(LegendPlace::None),
        },
    );
    assert_picture(
        "a_title_its_own_x_title_and_no_legend",
        &plan,
        &Style::saved(),
    );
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
        .filter(|p| p.contains(r#"stroke-width="1.5" points="#))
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
    let style = terminal("181818", "cccccc", DARK_MODERN);
    let svg = series(3).svg(&style);
    let mut lines = line_colors(&svg);
    lines.sort();
    // Blue, yellow and red, in VS Code's Dark Modern
    assert_eq!(lines, ["2472c8", "cd3131", "e5e510"]);
    assert!(svg.contains(r##"fill="#CCCCCC""##));
    assert_picture("a_dark_terminals_colors", &series(3), &style);
}

#[test]
fn faint_lines_are_darkened_on_a_light_background() {
    let style = terminal("f8f8f8", "3b3b3b", LIGHT_MODERN);
    let svg = series(6).svg(&style);
    let lines = line_colors(&svg);
    assert_eq!(lines.len(), 6);
    assert!(lines.contains(&"0451a5".to_owned()), "{lines:?}");
    // Light Modern's yellow, and its bright yellow, are too faint
    assert!(!lines.iter().any(|c| c == "949800" || c == "b5ba00"));
    for line in &lines {
        assert!(contrast(rgb(line), rgb("f8f8f8")) >= 3.0, "{line}");
    }
    assert_picture("a_light_terminals_colors", &series(6), &style);
}

#[test]
fn lines_fall_back_to_tableau_when_the_palette_wont_do() {
    let tableau_blue = "4e79a7".to_owned();
    let dark = terminal("181818", "cccccc", DARK_MODERN);
    assert!(line_colors(&series(7).svg(&dark)).contains(&tableau_blue));

    // Cyan as blue as blue: fine until a chart needs both
    let mut alike = DARK_MODERN;
    alike[6] = "2472c9";
    let alike = terminal("181818", "cccccc", alike);
    assert!(!line_colors(&series(3).svg(&alike)).contains(&tableau_blue));
    assert!(line_colors(&series(4).svg(&alike)).contains(&tableau_blue));
}

#[test]
fn lines_show_even_on_a_mid_gray_background() {
    let pure = [
        "000000", "ff0000", "00ff00", "ffff00", "0000ff", "ff00ff", "00ffff", "ffffff", "000000",
        "ff0000", "00ff00", "ffff00", "0000ff", "ff00ff", "00ffff", "ffffff",
    ];
    for count in [6, 7] {
        let svg = series(count).svg(&terminal("757575", "ffffff", pure));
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
    let style = terminal("181818", "cccccc", DARK_MODERN);
    assert_picture("a_dark_terminals_colors", &plan, &style);
    let svg = plan.svg(&style);
    assert!(svg.contains(r##"fill="#0DBC79""##) && svg.contains(r##"fill="#CD3131""##));

    let mut five = String::from("entity,state,last_changed\n");
    for (i, state) in ["v1", "v2", "v3", "v4", "v5"].iter().enumerate() {
        five.push_str(&format!(
            "a,{state},2026-01-01T0{i}:00:00Z\nb,{state},2026-01-01T0{i}:00:00Z\n"
        ));
    }
    let svg = timeline_bytes(five.as_bytes()).svg(&terminal("181818", "cccccc", DARK_MODERN));
    assert!(
        svg.contains(r##"fill="#4E79A7""##),
        "more than four others use Tableau"
    );
}

fn line_range(bytes: &[u8], y_title: Option<&str>, y_min: &[Quantity], y_max: &[Quantity]) -> Plan {
    let request = Request::Linechart(linechart::Flags {
        y_title: y_title.map(str::to_owned),
        y_min: y_min.to_vec(),
        y_max: y_max.to_vec(),
        ..Default::default()
    });
    plan_request(bytes, &request)
}

/// The points of each line an SVG draws.
fn polylines(svg: &str) -> Vec<Vec<(f64, f64)>> {
    svg.split(r#"stroke-width="1.5" points=""#)
        .skip(1)
        .map(|rest| {
            let points = rest.split('"').next().unwrap();
            points
                .split(' ')
                .map(|p| {
                    let (x, y) = p.split_once(',').unwrap();
                    (x.parse().unwrap(), y.parse().unwrap())
                })
                .collect()
        })
        .collect()
}

const TOOK: &[u8] = br#"{"render-press": "table",
  "columns": [{"name": "run", "type": "int"}, {"name": "took", "type": "duration"}],
  "rows": [
    {"run": 1, "took": 1200000000}, {"run": 2, "took": 2500000000},
    {"run": 3, "took": 1800000000}, {"run": 4, "took": 3100000000}
  ]}"#;

#[test]
fn y_title_names_a_single_panel_and_keeps_its_unit() {
    let shown = |plan: Plan| -> Vec<String> {
        let svg = plan.svg(&Style::saved());
        texts(&svg).into_iter().map(|t| t.2.to_owned()).collect()
    };
    let titled = shown(line_range(TOOK, Some("Latency"), &[], &[]));
    assert!(titled.contains(&"Latency (s)".to_owned()));
    assert!(!titled.contains(&"took (s)".to_owned()));
    let untitled = shown(line_range(TOOK, Some(""), &[], &[]));
    assert!(!untitled.iter().any(|t| t.contains("(s)")));
    // With more than one panel, the panels keep their titles.
    let users = read("synthetic/daily-users.csv");
    let panels = shown(line_range(&users, Some("Users"), &[], &[]));
    assert!(panels.contains(&"release".to_owned()));
    assert!(panels.contains(&"active_users".to_owned()));
}

#[test]
fn given_ends_are_the_axis_ends_with_ticks_between() {
    let csv = b"x,v\n0,0\n1,5\n2,10\n3,15\n4,20\n";
    let svg = line_range(
        csv,
        None,
        &[Quantity::Number(2.5)],
        &[Quantity::Number(12.5)],
    )
    .svg(&Style::saved());
    // The y axis's labels line up on their right.
    let right = texts(&svg).into_iter().find(|t| t.2 == "12").unwrap().0;
    let labels: Vec<&str> = texts(&svg)
        .into_iter()
        .filter(|t| t.0 == right)
        .map(|t| t.2)
        .collect();
    assert_eq!(labels, ["4", "6", "8", "10", "12"]);
    // The line is cut at the plot's bottom and top, which are the ends
    // given: its points at 5 and 10 give the scale.
    let line = &polylines(&svg)[0];
    assert_eq!(line.len(), 4);
    let per_unit = (line[1].1 - line[2].1) / 5.0;
    let value = |y: f64| 5.0 + (line[1].1 - y) / per_unit;
    assert!((value(line[0].1) - 2.5).abs() < 0.01);
    assert!((value(line[3].1) - 12.5).abs() < 0.01);
}

#[test]
fn a_line_that_leaves_the_range_and_comes_back_isnt_joined_across() {
    let csv = b"x,v\n0,5\n1,20\n2,5\n3,-10\n4,5\n";
    let plan = line_range(
        csv,
        None,
        &[Quantity::Number(0.0)],
        &[Quantity::Number(10.0)],
    );
    assert_picture("a_line_that_leaves_the_range", &plan, &Style::saved());
    let lines = polylines(&plan.svg(&Style::saved()));
    let tops: Vec<f64> = lines.iter().flatten().map(|p| p.1).collect();
    assert_eq!(lines.len(), 3);
    let (high, low) = (
        tops.iter().copied().fold(f64::INFINITY, f64::min),
        tops.iter().copied().fold(0.0, f64::max),
    );
    // Each run ends where it leaves: at the top of the plot or its bottom.
    assert_eq!(lines[0].last().unwrap().1, high);
    assert_eq!(lines[1][0].1, high);
    assert_eq!(lines[1].last().unwrap().1, low);
    assert_eq!(lines[2][0].1, low);
}

#[test]
fn dots_and_steps_at_the_edge_are_drawn_and_past_it_left_out() {
    // Lone points: one past the top, and one on it.
    let csv = b"x,v\n0,5\n1,\n2,20\n3,\n4,10\n";
    let plan = line_range(csv, None, &[], &[Quantity::Number(10.0)]);
    assert_eq!(plan.svg(&Style::saved()).matches("<circle").count(), 2);

    // Irregular times are drawn as steps; the one holding at the top stays.
    let csv = b"t,v
2026-01-01T00:00:00Z,5
2026-01-01T00:01:00Z,10
2026-01-01T00:05:00Z,5
2026-01-01T00:06:00Z,20
2026-01-01T00:20:00Z,5
";
    let plan = line_range(csv, None, &[], &[Quantity::Number(10.0)]);
    assert_eq!(plan.explain()["drawn_as"], "steps");
    let lines = polylines(&plan.svg(&Style::saved()));
    assert_eq!(lines.iter().map(Vec::len).collect::<Vec<_>>(), [7, 2]);
    assert_eq!(lines[0][2].1, lines[0][3].1);
}

#[test]
fn points_far_past_the_range_or_just_past_it_are_left_out() {
    // Series in a panel with two measures are dashed: the line to 1e20
    // stops at the top of the range.
    let csv = b"x,s,a,b\n0,p,1,2\n1,p,1e20,3\n2,p,5,4\n0,q,2,1\n1,q,3,2\n2,q,4,3\n";
    let plan = line_range(csv, None, &[], &[Quantity::Number(10.0)]);
    let svg = plan.svg(&Style::saved());
    let height: f64 = svg
        .split(r#"height=""#)
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let points = polylines(&svg).concat();
    assert!(points.len() > 20);
    for (_, y) in points {
        assert!((0.0..=height).contains(&y), "{y}");
    }

    let csv = b"x,v\n0,1000001\n";
    let plan = line_range(csv, None, &[], &[Quantity::Number(1_000_000.0)]);
    assert_eq!(plan.svg(&Style::saved()).matches("<circle").count(), 0);
    let csv = b"x,v\n0,1000000\n";
    let plan = line_range(csv, None, &[], &[Quantity::Number(1_000_000.0)]);
    assert_eq!(plan.svg(&Style::saved()).matches("<circle").count(), 1);
}

fn line_log(bytes: &[u8], x: Option<&str>, y_log: bool, x_log: bool, y_max: &[Quantity]) -> Plan {
    let request = Request::Linechart(linechart::Flags {
        x: x.map(str::to_owned),
        y_max: y_max.to_vec(),
        y_log,
        x_log,
        ..Default::default()
    });
    plan_request(bytes, &request)
}

/// The labels in line with `label`: on its right if `right`, else on its
/// baseline, in order.
fn in_line_with<'a>(svg: &'a str, label: &str, right: bool) -> Vec<&'a str> {
    let all = texts(svg);
    let at = all.iter().find(|t| t.2 == label).unwrap();
    all.iter()
        .filter(|t| if right { t.0 == at.0 } else { t.1 == at.1 })
        .map(|t| t.2)
        .collect()
}

#[test]
fn a_log_axis_has_powers_of_10_around_its_values() {
    let svg = line_log(b"x,v\n0,100\n1,100\n", None, true, false, &[]).svg(&Style::saved());
    assert_eq!(in_line_with(&svg, "100", true), ["10", "100", "1,000"]);
    // Values within one power get 1, 2 and 5 between.
    let csv = b"x,v\n0,1.2\n1,2.5\n2,3.1\n";
    let svg = line_log(csv, None, true, false, &[]).svg(&Style::saved());
    assert_eq!(in_line_with(&svg, "2", true), ["1", "2", "5", "10"]);
    // Within a narrower range than that, the ticks are even.
    let csv = b"x,v\n0,1.1\n1,1.5\n";
    let request = Request::Linechart(linechart::Flags {
        y_min: vec![Quantity::Number(1.1)],
        y_max: vec![Quantity::Number(1.5)],
        y_log: true,
        ..Default::default()
    });
    let svg = plan_request(csv, &request).svg(&Style::saved());
    assert_eq!(
        in_line_with(&svg, "1.3", true),
        ["1.1", "1.2", "1.3", "1.4", "1.5"]
    );
}

/// The first ranges have ticks as close as they get, such as 1 and 1.5, for
/// which the plot's least height leaves room. Only the smallest floats can be
/// closer, and then a label is left out.
#[test]
fn a_log_axis_in_a_short_terminal_has_room_for_its_labels() {
    for (low, high, shown) in [
        ("0.51", "1.99", &["1.0", "1.5"][..]),
        ("1.01", "3.99", &["2", "3"]),
        ("2.01", "7.99", &["4", "6"]),
        ("5e-324", "6.9e-323", &["5e−324"]),
    ] {
        let request = Request::Linechart(linechart::Flags {
            y_min: vec![Quantity::parse(low).unwrap()],
            y_max: vec![Quantity::parse(high).unwrap()],
            y_log: true,
            ..Default::default()
        });
        let csv = format!("x,v\n1,{low}\n2,{high}\n");
        let svg = plan_request(csv.as_bytes(), &request).svg(&dark(16));
        assert_eq!(in_line_with(&svg, shown[0], true), shown);
    }
}

#[test]
fn a_log_flag_leaves_a_chart_of_only_bools_as_it_was() {
    let height = |y_log| {
        let request = Request::Linechart(linechart::Flags {
            y: vec!["up".to_owned()],
            y_log,
            ..Default::default()
        });
        let svg = plan_request(b"x,up\n1,false\n2,true\n", &request).svg(&dark(16));
        text_y(&svg, "false") - text_y(&svg, "true")
    };
    assert_eq!(height(true), height(false));
}

#[test]
fn a_log_axis_gives_each_tick_its_own_unit() {
    let plan = line_log(TOOK, None, true, false, &[]);
    assert_picture("durations_on_a_log_axis", &plan, &Style::saved());
    let svg = plan.svg(&Style::saved());
    assert_eq!(in_line_with(&svg, "2s", true), ["1s", "2s", "5s", "10s"]);
    let shown: Vec<&str> = texts(&svg).into_iter().map(|t| t.2).collect();
    assert!(shown.contains(&"took"));
    assert!(!shown.iter().any(|t| t.contains("(s)")));

    // A panel with no points above 0 still gets an axis, below the
    // numbers'"'"' one.
    let zero = br#"{"render-press": "table",
      "columns": [{"name": "run", "type": "int"}, {"name": "took", "type": "duration"}, {"name": "n", "type": "int"}],
      "rows": [{"run": 1, "took": 0, "n": 5}, {"run": 2, "took": 0, "n": 50}]}"#;
    let svg = line_log(zero, None, true, false, &[]).svg(&Style::saved());
    assert_eq!(
        in_line_with(&svg, "1ns", true),
        ["1", "10", "100", "1ns", "2ns", "5ns", "10ns"]
    );
}

#[test]
fn a_log_axis_with_given_ends_cuts_lines_at_them() {
    let csv = b"x,v\n0,1\n1,10000\n2,10\n3,100\n";
    let svg = line_log(csv, None, true, false, &[Quantity::Number(1000.0)]).svg(&Style::saved());
    assert_eq!(in_line_with(&svg, "1", true), ["1", "10", "100", "1,000"]);
    let lines = polylines(&svg);
    assert_eq!(lines.iter().map(Vec::len).collect::<Vec<_>>(), [2, 3]);
    // The points at 10 and 100 give the scale, and the line to 10,000
    // stops a power above 100, at 1,000.
    let (ten, hundred) = (lines[1][1].1, lines[1][2].1);
    assert!((lines[0][1].1 - (hundred - (ten - hundred))).abs() < 0.01);
    assert_eq!(lines[1][0].1, lines[0][1].1);

    // Points just past an end, too close to it for their logarithms to
    // differ, are still past it.
    let csv = b"x,v\n0,1000000.0000000001\n1,1000000.0000000001\n2,5\n";
    let svg = line_log(csv, None, true, false, &[Quantity::Number(1e6)]).svg(&Style::saved());
    assert_eq!(
        polylines(&svg).iter().map(Vec::len).collect::<Vec<_>>(),
        [2]
    );
}

#[test]
fn an_x_log_axis_spaces_powers_of_10_evenly() {
    let csv = b"x,v\n1,1\n10,2\n100,3\n1000,4\n";
    let svg = line_log(csv, Some("x"), false, true, &[]).svg(&Style::saved());
    assert_eq!(in_line_with(&svg, "10", false), ["1", "10", "100", "1,000"]);
    let line = &polylines(&svg)[0];
    let steps: Vec<f64> = line.windows(2).map(|p| p[1].0 - p[0].0).collect();
    assert!(
        steps.iter().all(|s| (s - steps[0]).abs() < 0.01),
        "{steps:?}"
    );
}

#[test]
fn a_line_chart_with_every_option() {
    let latency = br#"{"render-press": "table",
      "columns": [{"name": "size", "type": "int"}, {"name": "p50", "type": "duration"}, {"name": "p99", "type": "duration"}],
      "rows": [
        {"size": 100, "p50": 2000000, "p99": 5000000},
        {"size": 1000, "p50": 3000000, "p99": 9000000},
        {"size": 10000, "p50": 8000000, "p99": 30000000},
        {"size": 100000, "p50": 40000000, "p99": 150000000},
        {"size": 1000000, "p50": 200000000, "p99": 700000000},
        {"size": 10000000, "p50": 900000000, "p99": 3000000000}
      ]}"#;
    let request = Request::Linechart(linechart::Flags {
        x: Some("size".to_owned()),
        options: ChartOptions {
            title: Some("Request latency by payload size".to_owned()),
            x_title: Some("Payload (bytes)".to_owned()),
            legend: Some(LegendPlace::None),
        },
        y_title: Some("Latency".to_owned()),
        y_min: vec![Quantity::Duration(1_000_000.0)],
        y_max: vec![Quantity::Duration(1_000_000_000.0)],
        y_log: true,
        x_log: true,
        ..Default::default()
    });
    let plan = plan_request(latency, &request);
    assert_picture("every_option", &plan, &Style::saved());
}

#[test]
fn times_of_day_never_show_a_date() {
    let line = b"start_time,load\n10:00Z,1\n14:00Z,5\n18:00Z,3\n22:00Z,2\n02:00Z,4\n";
    let timeline = b"job,start_time,took\nBackup,23:50,20min\nSync,23:40,5min\n";
    let mut columns = "time,count\n".to_owned();
    for (hour, count) in [3, 2, 1, 0, 1, 4, 9, 20, 31, 28, 24, 26].iter().enumerate() {
        columns += &format!("{hour:02}:00,{count}\n");
    }
    let lanes = Request::Timeline(timeline::Flags {
        by: vec!["job".to_owned()],
        ..Default::default()
    });
    let vertical = Request::Columnchart(barchart::ColumnFlags::default());
    for (name, plan) in [
        ("times_of_day_in_utc", plan_bytes(line)),
        (
            "a_job_that_runs_past_midnight",
            plan_request(timeline, &lanes),
        ),
        (
            "hours_of_the_day",
            plan_request(columns.as_bytes(), &vertical),
        ),
        // Days long, so its labels would be dates.
        (
            "",
            timeline_bytes(b"start_time,took\n09:00:00,50h\n10:00:00,70h\n"),
        ),
    ] {
        let svg = plan.svg(&Style::saved());
        for (_, _, text) in texts(&svg) {
            assert!(!text.contains("Jan") && !text.contains("1970"), "{text}");
        }
        let json = serde_json::to_string(&plan).unwrap();
        let back: Plan = serde_json::from_str(&json).unwrap();
        assert_eq!(back.svg(&Style::saved()), svg);
        if !name.is_empty() {
            assert_picture(name, &plan, &Style::saved());
        }
    }
}
