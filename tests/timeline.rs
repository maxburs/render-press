//! Timeline plans: what `render timeline` picks for each fixture, and the
//! rules behind it on tiny tables.

use render_press::charts::{self, Plan, Request, timeline};
use render_press::input;
use render_press::plan::{Error, Options, Zone};
use serde_json::{Value, json};

fn read(path: &str) -> input::Table {
    let bytes = std::fs::read(format!(
        "{}/tests/fixtures/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    input::read(&bytes).unwrap()
}

fn fixture(path: &str) -> Plan {
    charts::plan(read(path), &timeline(""), Options::default()).unwrap()
}

/// A timeline request from flags as typed: `--by host --color state`.
fn timeline(flags: &str) -> Request {
    let words: Vec<&str> = flags.split_whitespace().collect();
    let flag = |name: &str| {
        words
            .iter()
            .position(|w| *w == format!("--{name}"))
            .map(|i| words[i + 1].to_owned())
    };
    Request::Timeline(timeline::Flags {
        start: flag("start"),
        end: flag("end"),
        duration: flag("duration"),
        by: flag("by")
            .map(|by| by.split(',').map(str::to_owned).collect())
            .unwrap_or_default(),
        color: flag("color"),
        ..Default::default()
    })
}

/// The plan of a table with these flags, `--type` last if it's among them.
fn plan_text(text: &str, flags: &str) -> Result<Plan, Error> {
    let table = input::read(text.as_bytes()).unwrap();
    let types = flags
        .split_once("--type ")
        .map(|(_, types)| types.to_owned());
    let options = Options {
        types: types.into_iter().collect(),
        ..Default::default()
    };
    charts::plan(table, &timeline(flags), options)
}

/// The plan of a CSV or JSON table with every column picked automatically.
fn auto(text: &str) -> Plan {
    plan_text(text, "").unwrap()
}

fn explain(plan: &Plan) -> Value {
    plan.explain()
}

/// The plan as the Nushell module sees it, spans and all.
fn full(plan: &Plan) -> Value {
    serde_json::to_value(plan).unwrap()
}

/// Each lane's rows of spans as `start-end` in hours after midnight, with
/// `+` after open ones: `["a: 0-2 3-5+", "b: 1-4"]`.
fn spans(plan: &Plan) -> Vec<String> {
    let full = full(plan);
    let first = full["domain"][0].as_f64().unwrap();
    let hours = |v: &Value| (v.as_f64().unwrap() - first) / 3_600_000.0;
    let lanes = full["lanes"].as_array().unwrap().iter();
    lanes
        .flat_map(|lane| {
            let name = lane["name"].as_str().unwrap_or("").to_owned();
            lane["rows"].as_array().unwrap().iter().map(move |row| {
                let spans = row.as_array().unwrap().iter().map(|s| {
                    let open = if s["open"] == true { "+" } else { "" };
                    format!("{}-{}{open}", hours(&s["start"]), hours(&s["end"]))
                });
                format!("{name}: {}", spans.collect::<Vec<_>>().join(" "))
            })
        })
        .collect()
}

fn snapshot(plan: &Plan) -> Value {
    json!({
        "summary": plan.summary(),
        "explain": plan.explain(),
    })
}

#[test]
fn ci_runs() {
    insta::assert_json_snapshot!(snapshot(&fixture("synthetic/ci-runs.json")));
}

#[test]
fn home_assistant_states() {
    insta::assert_json_snapshot!(snapshot(&fixture("derived/ha-states.json")));
}

#[test]
fn pipeline_run_steps() {
    insta::assert_json_snapshot!(snapshot(&fixture("synthetic/run-steps.json")));
}

#[test]
fn plans_round_trip_through_json() {
    for path in ["synthetic/ci-runs.json", "derived/ha-states.json"] {
        let plan = fixture(path);
        let json = serde_json::to_string(&plan).unwrap();
        assert_eq!(serde_json::from_str::<Plan>(&json).unwrap(), plan);
    }
}

#[test]
fn the_last_run_hasnt_finished_and_stays_open() {
    let plan = fixture("synthetic/ci-runs.json");
    let full = full(&plan);
    let open: Vec<&Value> = full["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["rows"].as_array().unwrap())
        .flat_map(|r| r.as_array().unwrap())
        .filter(|s| s["open"] == true)
        .collect();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["end"], full["domain"][1]);
}

#[test]
fn home_assistant_rows_are_state_changes_on_last_changed() {
    let plan = auto(
        r#"[
        {"entity_id": "light.a", "state": "on", "attributes": {"friendly_name": "A"},
         "last_changed": "2026-01-05T00:00:00+00:00", "last_updated": "2026-01-05T00:00:00+00:00"},
        {"entity_id": "light.a", "state": "off", "attributes": {"friendly_name": "A"},
         "last_changed": "2026-01-05T02:00:00+00:00", "last_updated": "2026-01-05T03:00:00+00:00"},
        {"entity_id": "light.b", "state": "unavailable", "attributes": {},
         "last_changed": "2026-01-05T01:00:00+00:00", "last_updated": "2026-01-05T01:00:00+00:00"}
    ]"#,
    );
    assert_eq!(
        plan.summary(),
        "start=last_changed, by=entity_id, color=state, 3 rows"
    );
    assert_eq!(explain(&plan)["drawn_as"], "state changes");
    assert_eq!(
        explain(&plan)["ignored"],
        "attributes (nested), last_updated (another datetime)"
    );
    assert_eq!(spans(&plan), ["light.a: 0-2 2-2+", "light.b: 1-2+"]);
}

#[test]
fn states_last_until_the_next_change_and_repeats_merge() {
    let plan = auto(
        "time,state\n2026-01-01T03:00,off\n2026-01-01T00:00,on\n\
         2026-01-01T01:00,on\n2026-01-01T05:00,on\n",
    );
    assert_eq!(plan.summary(), "start=time, color=state, 4 rows");
    assert_eq!(spans(&plan), [": 0-3 3-5 5-5+"]);
}

#[test]
fn an_end_column_makes_intervals() {
    let plan = auto(
        "host,began,finish,result\n\
         a,2026-01-01T00:00,2026-01-01T01:00,ok\na,2026-01-01T02:00,2026-01-01T03:00,failed\n",
    );
    assert_eq!(
        plan.summary(),
        "start=began, end=finish, by=host, color=result, 2 rows"
    );
    assert_eq!(spans(&plan), ["a: 0-1 2-3"]);
}

#[test]
fn a_number_named_with_a_unit_is_a_duration() {
    let plan = auto("job,started,took_min\nx,2026-01-01T00:00,90\nx,2026-01-01T02:00,30\n");
    assert_eq!(
        plan.summary(),
        "start=started, duration=took_min, by=job, 2 rows"
    );
    assert_eq!(spans(&plan), ["x: 0-1.5 2-2.5"]);
    assert_eq!(
        plan.warnings(),
        [
            "took_min was read as minutes, from its name, but may be a minimum.\n\
          If it's minutes, add --type took_min=min; if not, --type took_min=number."
        ]
    );
    let unitless = plan_text(
        "job,started,took\nx,2026-01-01T00:00,90\n",
        "--duration took",
    )
    .unwrap_err();
    assert_eq!(
        unitless.message,
        "--duration took is a number column, not a duration; give its unit, as in --type took=ms"
    );
    // The unit suggested leaves only the malformed value out.
    let malformed = "job,started,took\nx,2026-01-01T00:00,90\nx,2026-01-01T02:00,30\n\
                     x,2026-01-01T03:00,error\n";
    let error = plan_text(malformed, "--duration took").unwrap_err();
    assert_eq!(error.message, unitless.message);
    assert!(plan_text(malformed, "--duration took --type took=min").is_ok());
    let table = input::read(br#"[{"started": "2026-01-01T00:00Z", "took_ms": 90}]"#.as_slice());
    let options = Options {
        detect_types: false,
        types: vec!["started=datetime".to_owned()],
        ..Default::default()
    };
    let off = charts::plan(table.unwrap(), &timeline("--duration took_ms"), options).unwrap_err();
    assert_eq!(
        off.message,
        "--duration took_ms is a number column, not a duration; give its unit, as in --type took_ms=ms"
    );
}

#[test]
fn numbers_named_as_unix_times_are_starts_and_ends() {
    // 2026-01-01T00:00 in UTC.
    let plan = auto(
        "job,created_at_ms,finished_unix\nx,1767225600000,1767232800\nx,1767236400000,1767240000\n",
    );
    assert_eq!(
        plan.summary(),
        "start=created_at_ms, end=finished_unix, by=job, 2 rows"
    );
    assert_eq!(spans(&plan), ["x: 0-2 3-4"]);
    // Named as a duration, but asked to be a start.
    let error = plan_text("start_ms,took_ms\n1767225600000,5\n", "--start start_ms").unwrap_err();
    assert_eq!(
        error.message,
        "--start start_ms is a duration column, not a datetime; for Unix times, add \
         --type start_ms=unix-ms"
    );
    // No type reads hours since 1970, and `unix` would read seconds.
    let error = plan_text("ts_hour,took_ms\n9,5\n", "--start ts_hour").unwrap_err();
    assert_eq!(
        error.message,
        "--start ts_hour is a number column, not a datetime"
    );
}

#[test]
fn clocks_with_no_date_say_why_they_arent_a_start_or_end() {
    let text = "job,began,finish\na,10:30:00,10:45:00\nb,10:40:00,11:05:00\n";
    let help = plan_text(text, "").unwrap_err().help.unwrap();
    let start = "began was left out: it has times with no date, as in 10:30:00.\n\
                 If they're times of day, add --type began=datetime";
    assert!(help.contains(start), "{help}");
    let end = "finish was left out: it has times with no date, as in 10:45:00.\n\
               If they're times of day, add --type finish=datetime";
    assert!(help.contains(end), "{help}");
    let error = plan_text(text, "--start began").unwrap_err();
    assert_eq!(
        error.message,
        "--start began has times with no date, as in 10:30:00; \
         if they're times of day, add --type began=datetime"
    );
    let plan = plan_text(text, "--type began=datetime,finish=datetime").unwrap();
    assert!(plan.warnings().is_empty());
}

#[test]
fn starts_and_ends_can_be_times_of_day() {
    // A duration can run past midnight.
    let plan = auto("job,start_time,took\nbackup,23:50,20min\nsync,23:40,5min\n");
    assert_eq!(
        explain(&plan)["time_zone"],
        "none, shown as written with no date"
    );
    assert_eq!(full(&plan)["domain"], json!([85_200_000.0, 87_000_000.0]));
    assert!(plan.warnings().is_empty());

    // An end can't, as it may be from the day before.
    let text = "job,start_time,end_time\nbackup,23:50,00:10\nsync,22:55,23:20\n";
    let plan = auto(text);
    assert_eq!(full(&plan)["domain"], json!([82_500_000.0, 84_000_000.0]));
    assert_eq!(
        plan.warnings(),
        ["left out 1 row that ends before it starts, on line 2; add dates if they pass midnight"]
    );
    let error = plan_text(&text[..text.find("sync").unwrap()], "").unwrap_err();
    assert_eq!(
        error.message,
        "nothing to draw: every row ends before it starts; add dates if they pass midnight"
    );

    let plan = auto("shop,opening_time,closing_time\nA,09:00,17:30\nB,08:00,20:00\n");
    assert_eq!(
        plan.summary(),
        "start=opening_time, end=closing_time, 2 rows"
    );

    let plan = auto("task,start,end\nstandup,09:00,09:15\nreview,13:30,14:00\n");
    assert_eq!(plan.summary(), "start=start, end=end, 2 rows");
    assert!(plan.warnings().is_empty());
}

#[test]
fn dates_the_chart_leaves_out_get_a_warning() {
    let text = "room,date,start,end\n\
                A,2026-01-05,09:00,10:00\nB,2026-01-05,11:00,12:00\n\
                A,2026-01-06,09:30,10:30\nB,2026-01-06,13:00,14:00\n";
    assert_eq!(
        auto(text).warnings(),
        [
            "date's 2 dates are drawn over one day, as start has no date: \
          combine the two columns to keep them apart"
        ]
    );
    let by_date = plan_text(text, "--by date").unwrap();
    assert!(by_date.warnings().is_empty());
    let one_day = auto(&text.replace("01-06", "01-05"));
    assert!(one_day.warnings().is_empty());
}

#[test]
fn starts_that_pass_midnight_get_a_warning_wherever_the_end_is() {
    for text in [
        "job,start_time,end_time\na,23:40,23:50\nb,00:10,00:20\n",
        "job,end_time,start_time\na,23:50,23:40\nb,00:20,00:10\n",
    ] {
        assert_eq!(
            auto(text).warnings(),
            [
                "start_time's times may pass midnight on line 3, from 23:40 to 00:10: \
                 add dates if so"
            ]
        );
    }
}

#[test]
fn an_end_with_no_date_isnt_a_start() {
    for text in ["job,end,took\na,10:00,20min\n", "job,end_time\na,10:00\n"] {
        assert_eq!(
            plan_text(text, "").unwrap_err().message,
            "nothing to draw: no datetime column for the start; use --start"
        );
    }
}

#[test]
fn a_start_with_dates_goes_with_an_end_with_dates() {
    let text = "job,start,started_at,ended_at\n\
                a,09:00,2026-01-05T09:00,2026-01-05T09:30\n";
    assert_eq!(
        auto(text).summary(),
        "start=started_at, end=ended_at, 1 row"
    );
}

#[test]
fn a_start_and_end_that_dont_match_are_an_error() {
    for (start, end, expected) in [
        (
            "2026-01-01T10:30",
            "10:45",
            "start_time has dates and end_time doesn't: add dates to end_time",
        ),
        (
            "10:30Z",
            "10:45",
            "start_time and end_time have different offsets from UTC, and no dates to \
             convert them with: add dates to both",
        ),
    ] {
        let text = format!("job,start_time,end_time\na,{start},{end}\n");
        assert_eq!(plan_text(&text, "").unwrap_err().message, expected);
    }
}

#[test]
fn a_duration_named_like_a_start_or_end_isnt_a_length() {
    let offsets = "job,ts_ms,start_ms,end_ms,took_ms\nx,1767225600000,0,7200000,3600000\n";
    let plan = auto(offsets);
    assert_eq!(plan.summary(), "start=ts_ms, duration=took_ms, 1 row");
    let given = plan_text(offsets, "--duration end_ms").unwrap();
    assert_eq!(given.summary(), "start=ts_ms, duration=end_ms, 1 row");
    // A name with an end in it can still say a length.
    let plan = auto("start,time_to_complete\n2026-01-01T10:00:00Z,00:01:10\n");
    assert_eq!(
        plan.summary(),
        "start=start, duration=time_to_complete, 1 row"
    );
    // They may be Unix times, which the help says how to read.
    let error = plan_text("job,end_ms,start_ms\nx,1767232800000,1767225600000\n", "");
    let message = error.unwrap_err().message;
    assert!(
        message.ends_with("as in --type start_ms=unix-ms"),
        "{message}"
    );
}

#[test]
fn a_type_given_says_whether_a_number_is_a_duration() {
    let runs = "job,started,took_ms,wait\nx,2026-01-01T00:00,90,60\nx,2026-01-01T02:00,30,60\n";
    // A type given wins over the unit in the column's name.
    let plan = plan_text(runs, "--type took_ms=min").unwrap();
    assert_eq!(spans(&plan), ["x: 0-1.5 2-2.5"]);
    let plan = plan_text(runs, "--type took_ms=number,wait=min").unwrap();
    assert_eq!(spans(&plan), ["x: 0-1 2-3"]);
    let error = plan_text(runs, "--duration took_ms --type took_ms=number").unwrap_err();
    assert_eq!(
        error.message,
        "--duration took_ms is a number column, not a duration; give its unit, as in --type took_ms=ms"
    );
}

#[test]
fn spans_with_a_time_that_doesnt_fit_are_left_out() {
    let runs = "job,start,end\n\
                a,2026-01-01T00:00,2026-01-01T04:00\n\
                b,2026-01-01T01:00,soon\n\
                c,2026-01-01T02:00,\n\
                d,later,2026-01-01T03:00\n";
    // Not known to be running still, as `c` is.
    let plan = plan_text(runs, "--by job --type start=datetime,end=datetime").unwrap();
    assert_eq!(spans(&plan), ["a: 0-4", "c: 2-4+"]);
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row where start isn't a datetime, on line 5: later",
            "left out 1 row where end isn't a datetime, on line 3: soon",
        ]
    );
    let none = plan_text(
        "start,end\n2026-01-01T00:00,soon\nlater,2026-01-01T00:00\n",
        "--type start=datetime,end=datetime",
    )
    .unwrap_err();
    assert_eq!(
        none.message,
        "nothing to draw: every row has a start or end that can't be read"
    );
    assert_eq!(
        none.help.unwrap(),
        "columns: start (datetime), end (datetime)\n\
         left out 1 value of start that isn't a datetime, on line 3: later\n\
         left out 1 value of end that isn't a datetime, on line 2: soon"
    );
}

#[test]
fn nushell_durations_are_durations() {
    let plan = auto(
        r#"{"render-press": "table", "columns": [
        {"name": "step", "type": "string"},
        {"name": "at", "type": "datetime"},
        {"name": "took", "type": "duration"}
    ], "rows": [
        {"step": "a", "at": "2026-01-01T00:00:00+00:00", "took": 3600000000000},
        {"step": "b", "at": "2026-01-01T00:30:00+00:00", "took": 1800000000000}
    ]}"#,
    );
    assert_eq!(plan.summary(), "start=at, duration=took, 2 rows");
    assert_eq!(spans(&plan), [": 0-1", ": 0.5-1"]);
    let mix = auto(
        r#"{"render-press": "table", "columns": [
        {"name": "at", "type": "datetime"},
        {"name": "state", "type": "string"},
        {"name": "took", "type": "mixed"}
    ], "rows": [
        {"at": "2026-01-01T00:00:00+00:00", "state": "on", "took": 3600000000000},
        {"at": "2026-01-01T00:30:00+00:00", "state": "off", "took": "soon"}
    ]}"#,
    );
    let warnings = mix.warnings().join("\n");
    assert!(
        warnings.contains("took was left out: it has a mix of types in Nushell."),
        "{warnings}"
    );
}

#[test]
fn intervals_without_an_end_run_open_to_the_end_of_the_data() {
    let plan = auto(
        "start,end,task\n2026-01-01T00:00,2026-01-01T04:00,a\n2026-01-01T01:00,,b\n\
         2026-01-01T02:00,2026-01-01T01:00,c\n,2026-01-01T05:00,d\n",
    );
    assert_eq!(spans(&plan), [": 0-4", ": 1-4+"]);
    assert_eq!(plan.info(), ["ignored: task"]);
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row with no start",
            "left out 1 row that ends before it starts, on line 4"
        ]
    );
}

#[test]
fn overlapping_spans_get_rows_of_their_own_in_their_lane() {
    let plan = auto(
        "pipeline,start,end,result\n\
         p,2026-01-01T00:00,2026-01-01T02:00,ok\np,2026-01-01T01:00,2026-01-01T03:00,ok\n\
         p,2026-01-01T02:00,2026-01-01T04:00,ok\np,2026-01-01T03:00,2026-01-01T04:00,ok\n\
         q,2026-01-01T00:00,2026-01-01T01:00,ok\nq,2026-01-01T01:00,2026-01-01T02:00,ok\n",
    );
    assert_eq!(spans(&plan), ["p: 0-2 2-4", "p: 1-3 3-4", "q: 0-1 1-2"]);
}

#[test]
fn lanes_past_six_rows_overlap_and_say_so() {
    let mut csv = String::from("lane,start,end,result\n");
    for i in 0..8 {
        csv += &format!("a,2026-01-01T00:0{i},2026-01-01T01:00,ok\n");
    }
    let plan = auto(&csv);
    assert_eq!(explain(&plan)["lanes"][0]["rows"], 6);
    assert_eq!(
        plan.warnings(),
        ["a has up to 8 spans at once, drawn on 6 rows, so some overlap"]
    );
}

#[test]
fn lanes_sort_by_name_with_numbers_in_order() {
    let plan = auto(
        "entity,at,state\nsw_10,2026-01-01,on\nsw_2,2026-01-01,on\nlight,2026-01-01,on\n\
         sw_10,2026-01-02,off\nsw_2,2026-01-02,off\nlight,2026-01-02,off\n",
    );
    let lanes: Vec<Value> = explain(&plan)["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["lane"].clone())
        .collect();
    assert_eq!(lanes, ["light", "sw_2", "sw_10"]);
}

#[test]
fn at_most_24_rows_of_lanes() {
    let mut csv = String::from("host,at,state\n");
    for host in 0..30 {
        csv += &format!("h{host},2026-01-01,on\nh{host},2026-01-02,off\n");
    }
    let plan = auto(&csv);
    assert_eq!(explain(&plan)["lanes"].as_array().unwrap().len(), 24);
    assert_eq!(
        plan.warnings(),
        ["left out 6 lanes: h24, h25, h26, h27, h28, …"]
    );
}

#[test]
fn common_states_have_fixed_colors() {
    let plan = auto(
        "at,status\n2026-01-01T00:00,Passed\n2026-01-01T01:00,offline\n2026-01-01T02:00,off\n\
         2026-01-01T03:00,unknown\n2026-01-01T04:00,building\n2026-01-01T05:00,home\n",
    );
    let meanings: Vec<String> = explain(&plan)["colors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            format!(
                "{} {}",
                c["value"].as_str().unwrap(),
                c["meaning"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        meanings,
        [
            "Passed good",
            "building palette",
            "off off",
            "offline bad",
            "unknown unknown",
            "home good"
        ]
    );
}

#[test]
fn empty_lanes_and_states_are_labeled_none_in_gray() {
    let plan = auto(
        "host,at,state\na,2026-01-01T00:00,on\n,2026-01-01T01:00,on\n\
         a,2026-01-01T02:00,\na,2026-01-01T03:00,off\n",
    );
    let explained = explain(&plan);
    let lanes: Vec<&Value> = explained["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| &l["lane"])
        .collect();
    assert_eq!(lanes, ["(none)", "a"]);
    let none = explained["colors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["value"] == "(none)")
        .unwrap();
    assert_eq!(none["meaning"], "unknown");
}

#[test]
fn values_past_the_palette_share_a_color() {
    let mut csv = String::from("at,state\n");
    for i in 0..12 {
        csv += &format!("2026-01-01T{i:02}:00,{}.5\n", 20 + i);
    }
    let plan = auto(&csv);
    assert_eq!(
        plan.warnings(),
        ["state has 12 values; the 5 after the 7 longest share one color"]
    );
    assert_eq!(
        plan.info(),
        ["most state values are numbers: try render linechart"]
    );
}

#[test]
fn ids_are_lanes_when_they_repeat_but_unique_labels_are_not() {
    let plan = auto(
        "job_id,run,start,end\n7,r1,2026-01-01T00:00,2026-01-01T01:00\n\
         7,r2,2026-01-01T01:00,2026-01-01T02:00\n8,r3,2026-01-01T00:00,2026-01-01T02:00\n",
    );
    assert_eq!(plan.summary(), "start=start, end=end, 3 rows");
    assert_eq!(
        explain(&plan)["ignored"],
        "job_id (named like an ID), run (unique labels)"
    );
    // Only an ID says which lane a number is, whatever words are among them.
    let plan = auto(
        "zone,job_id,start,end\n1,7,2026-01-01T00:00,2026-01-01T01:00\n\
         1,7,2026-01-01T01:00,2026-01-01T02:00\nwest,A,2026-01-01T00:00,2026-01-01T02:00\n",
    );
    assert_eq!(plan.summary(), "start=start, end=end, by=job_id, 3 rows");
    let plan =
        auto("entity_id,last_changed,state\na,2026-01-01,on\nb,2026-01-01,off\na,2026-01-02,off\n");
    assert_eq!(
        plan.summary(),
        "start=last_changed, by=entity_id, color=state, 3 rows"
    );
}

#[test]
fn the_lane_and_color_are_the_first_labels_that_fit() {
    let csv = "pipeline,branch,started_at,finished_at,result,trigger\n\
         build,main,2026-01-01T00:00,2026-01-01T01:00,ok,push\n\
         build,dev,2026-01-01T01:00,2026-01-01T02:00,failed,push\n\
         test,main,2026-01-01T00:00,2026-01-01T02:00,ok,manual\n";
    assert_eq!(
        auto(csv).summary(),
        "start=started_at, end=finished_at, by=pipeline, color=result, 3 rows"
    );
    let without_result = csv
        .replace(",result", "")
        .replace(",ok", "")
        .replace(",failed", "");
    assert_eq!(
        auto(&without_result).summary(),
        "start=started_at, end=finished_at, by=pipeline, color=branch, 3 rows"
    );
}

#[test]
fn flags_win() {
    let csv = "host,region,at,later,state\n\
         a,east,2026-01-01,2026-01-03,on\nb,east,2026-01-02,2026-01-04,off\n\
         a,west,2026-01-03,2026-01-05,off\n";
    assert_eq!(
        plan_text(csv, "--start later --by region,host --color host")
            .unwrap_err()
            .message,
        "'host' is given twice"
    );
    assert_eq!(
        plan_text(csv, "--start later --by region,host")
            .unwrap()
            .summary(),
        "start=later, by=region · host, color=state, 3 rows"
    );
    assert_eq!(
        plan_text(csv, "--end later --color region")
            .unwrap()
            .summary(),
        "start=at, end=later, by=host, color=region, 3 rows"
    );
}

#[test]
fn misspelled_columns_list_the_columns() {
    let err = plan_text("at,state\n2026-01-01,on\n", "--by host").unwrap_err();
    assert_eq!(
        err.to_string(),
        "render timeline: no column named 'host'\nhelp: columns: at (datetime), state (string)"
    );
}

#[test]
fn without_a_datetime_theres_nothing_to_draw() {
    let err = plan_text("host,took_s,n,seen\na,5,7,1797840000000\n", "").unwrap_err();
    assert_eq!(
        err.to_string(),
        "render timeline: nothing to draw: no datetime column for the start; use --start, \
         or for Unix times, --type, as in --type seen=unix-ms\n\
         help: columns: host (string), took_s (duration), n (number), seen (number)"
    );
    let unix = plan_text("host,at\na,1797840000\n", "--start at").unwrap_err();
    assert_eq!(
        unix.message,
        "--start at is a number column, not a datetime; for Unix times, add --type at=unix"
    );
    let not_a_time = plan_text("host,at\na,2026-01-01\n", "--start host").unwrap_err();
    assert_eq!(
        not_a_time.message,
        "--start host is a string column, not a datetime"
    );
}

#[test]
fn spans_keep_their_real_length_when_clocks_go_back() {
    // The end has no offset, so it's read as local time: 02:30 PST.
    let table = input::read(b"start,end\n2026-11-01T00:30:00-07:00,2026-11-01 02:30:00\n").unwrap();
    let options = Options {
        zone: Zone::named("America/Los_Angeles").unwrap(),
        ..Options::default()
    };
    let plan = charts::plan(table, &timeline(""), options).unwrap();
    assert_eq!(spans(&plan), [": 0-3"]);
    assert_eq!(plan.explain()["time_zone"], "America/Los_Angeles");
    assert_eq!(
        plan.warnings(),
        ["end has 1 value with no offset, read as America/Los_Angeles time"]
    );
}

#[test]
fn a_negative_length_is_left_out_however_short() {
    let plan = auto(
        r#"{"render-press": "table", "columns": [
        {"name": "at", "type": "datetime"}, {"name": "took", "type": "duration"}
    ], "rows": [
        {"at": "2026-01-01T00:00:00+00:00", "took": 3600000000000},
        {"at": "2026-01-01T00:30:00+00:00", "took": -1},
        {"at": "2026-01-01T00:40:00+00:00", "took": 0},
        {"at": "2026-01-01T00:50:00+00:00", "took": -3600000000000}
    ]}"#,
    );
    assert_eq!(plan.explain()["rows_ending_before_start"], 2);
    assert_eq!(
        plan.warnings(),
        ["left out 2 rows that end before they start, first in row 1"]
    );
}

#[test]
fn an_end_with_a_malformed_value_is_left_out() {
    // Each state then lasts until the next.
    let csv = "host,start,end,result\na,2026-01-01T00:00,2026-01-01T01:00,ok\n\
               a,2026-01-01T02:00,never,ok\na,2026-01-01T03:00,2026-01-01T04:00,failed\n";
    let plan = auto(csv);
    assert_eq!(plan.summary(), "start=start, by=host, color=result, 3 rows");
    assert_eq!(
        plan.warnings(),
        [
            "end was left out: 1 value isn't a datetime, on line 3: never.\n\
          To draw the rest: --type end=datetime"
        ]
    );
    // A word for a missing end is one that's still going.
    let running = auto(&csv.replace("never", "n/a"));
    assert_eq!(running.explain()["open"], 1);
    assert_eq!(running.warnings(), ["end has 1 missing value: n/a"]);
    let err = plan_text(
        "host,start,end\na,2026-01-01T00:00,2026-01-01T01:00\n\
         a,2026-01-01T02:00,now\na,2026-01-01T03:00,2026-01-01T04:00\n",
        "",
    )
    .unwrap_err();
    assert_eq!(
        err.help.unwrap().lines().last(),
        Some("To draw the rest: --type end=datetime")
    );
}

#[test]
fn states_are_drawn_as_written() {
    // Whether render picks the column or a flag names it.
    let csv = "entity,last_changed,state\nt,2026-01-01T00:00,20\nt,2026-01-01T01:00,unavailable\n\
               t,2026-01-01T02:00,21\nt,2026-01-01T03:00,error\nt,2026-01-01T04:00,20\n";
    for flags in ["", "--color state", "--color entity --by state"] {
        let plan = plan_text(csv, flags).unwrap();
        assert!(plan.warnings().is_empty(), "{flags}");
        let said = plan.explain().to_string();
        assert!(
            said.contains(r#""error""#) && said.contains(r#""unavailable""#),
            "{flags}"
        );
    }

    let csv = "time,reading\n2026-01-01T00:00,45%\n2026-01-01T01:00,50%\n2026-01-01T02:00,45%\n";
    let plan = plan_text(csv, "").unwrap();
    assert_eq!(plan.explain()["color"], "reading");
    let said = plan.explain().to_string();
    assert!(said.contains(r#""45%""#) && said.contains(r#""50%""#));

    let csv = "time,device,status\n2026-01-01T00:00,phone,4G\n2026-01-01T00:00,tablet,5G\n\
               2026-01-01T01:00,phone,5G\n2026-01-01T01:00,tablet,4G\n";
    let plan = plan_text(csv, "").unwrap();
    assert_eq!(plan.explain()["color"], "status");
    assert_eq!(plan.explain()["lanes"].as_array().unwrap().len(), 2);
}
