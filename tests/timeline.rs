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

/// The states in each lane, in order: `["a: on off", "b: off"]`.
fn states(plan: &Plan) -> Vec<String> {
    let full = full(plan);
    let lanes = full["lanes"].as_array().unwrap().iter();
    lanes
        .map(|lane| {
            let spans = lane["rows"].as_array().unwrap().iter();
            let states = spans.flat_map(|row| row.as_array().unwrap()).map(|s| {
                let key = s["key"].as_u64().unwrap() as usize;
                full["keys"][key]["value"].as_str().unwrap()
            });
            let name = lane["name"].as_str().unwrap_or("");
            format!("{name}: {}", states.collect::<Vec<_>>().join(" "))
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
    // No type reads hours since 1970.
    let error = plan_text("ts_hour,took_ms\n9,5\n", "--start ts_hour").unwrap_err();
    assert_eq!(
        error.message,
        "--start ts_hour is a number column, not a datetime or a duration; give its unit, \
         as in --type ts_hour=h"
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
         if they're times of day, add --type began=datetime; if durations, \
         --type began=duration"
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
fn clocks_from_the_first_hour_count_from_the_start_of_a_recording() {
    let either = "start was read as durations, as in 00:01:30, but may be times of day.\n\
                  If they're durations, add --type start=duration; if not, \
                  --type start=datetime.";
    let chapters = "chapter,start,end\na,00:00:00,00:01:30\nb,00:01:30,01:12:00\n";
    // Each warns unless a type was given, or a duration says what they are.
    for (text, flags, kind, warns) in [
        (chapters, "", "duration", true),
        (chapters, "--start start --end end", "duration", true),
        (
            "chapter,start,duration\na,00:00:00,00:01:30\nb,00:01:30,00:12:00\n",
            "",
            "duration",
            true,
        ),
        // A flag for either settles both.
        (chapters, "--type start=duration", "duration", false),
        (chapters, "--type end=duration", "duration", false),
        (chapters, "--type start=datetime", "datetime", false),
        (chapters, "--type end=datetime", "datetime", false),
        // Past 24 hours, clocks are durations.
        (
            "day,start,end\na,22:30:00,23:00:00\nb,23:30:00,25:10:00\n",
            "",
            "duration",
            false,
        ),
        // A date in a column that isn't a start or an end says nothing.
        (
            "chapter,start,end,created_at\n\
             a,00:00:00,00:01:30,2026-01-01T10:00Z\n\
             b,00:01:30,00:12:00,2026-01-01T10:00Z\n",
            "",
            "duration",
            true,
        ),
    ] {
        let plan = plan_text(text, flags).unwrap();
        let explained = explain(&plan);
        let types = explained["types"].as_str().unwrap();
        assert!(
            types.contains(&format!("start: {kind}")),
            "{text}{flags}: {types}"
        );
        let warnings: &[&str] = if warns { &[either] } else { &[] };
        assert_eq!(plan.warnings(), warnings, "{text}{flags}");
    }
    let plan = auto("start,end\n00:00:00.5,00:00:02.25\n00:00:03.75,00:00:04\n");
    assert_eq!(full(&plan)["domain"], json!([500.0, 4000.0]));
}

#[test]
fn clocks_from_later_are_times_of_day() {
    for text in [
        "task,start,end\na,09:00:00,09:15:00\nb,13:30:00,14:00:00\n",
        // Written with no seconds, they may be minutes and seconds.
        "task,start,end\na,00:00,01:30\nb,01:30,12:00\n",
        // The first row says, as a shift may start at midnight.
        "shift,start,end\na,16:00:00,23:30:00\nb,00:00:00,08:00:00\n",
        // No unit of another column's name overrules them.
        "task,cold_start_ms,start,end\na,90,09:00:00,09:15:00\nb,80,13:30:00,14:00:00\n",
        // Nor do clocks the chart doesn't use.
        "task,start,backup_start,end\na,09:00:00,00:01:00,09:15:00\nb,13:30:00,00:02:00,14:00:00\n",
        // An end with a date can't end them.
        "task,enddatetime,start,end\na,2026-01-01T09:15Z,09:00:00,09:15:00\n\
         b,2026-01-01T14:00Z,13:30:00,14:00:00\n",
    ] {
        let plan = auto(text);
        assert_eq!(plan.summary(), "start=start, end=end, 2 rows", "{text}");
        assert_eq!(
            explain(&plan)["time_zone"],
            "none, shown as written with no date",
            "{text}"
        );
        let doubts = plan.warnings();
        assert!(
            !doubts.iter().any(|w| w.contains("durations")),
            "{doubts:?}"
        );
    }

    let text = "task,start,end_ms,took_ms\na,09:00:00,1500,600000\n";
    let plan = plan_text(text, "--duration took_ms").unwrap();
    assert_eq!(
        explain(&plan)["time_zone"],
        "none, shown as written with no date"
    );
}

#[test]
fn ends_the_chart_cant_use_dont_say_what_starts_are() {
    // With a length given, no end is used.
    let text = "task,start_ms,finished_at,took_ms\na,10,2026-01-01T10:00Z,20\n";
    let plan = plan_text(text, "--duration took_ms").unwrap();
    assert_eq!(plan.summary(), "start=start_ms, duration=took_ms, 1 row");

    // The start with no date is left out, so it doesn't pick the end.
    let text = "task,timestamp,end,finish_time,start\na,2026-01-01,2026-01-02,09:30,09:00\n\
                b,2026-01-02,2026-01-03,09:30,bad\n";
    assert_eq!(auto(text).summary(), "start=timestamp, end=end, 2 rows");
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

    // Clocks from the first hour may be times of day.
    let nights = "date,start,end\n2026-01-05,00:23:10,07:41:00\n2026-01-06,00:10:00,06:50:00\n";
    let over_one_day = "if start has times of day, date's 2 dates are drawn over one day: \
                        combine the two columns to keep them apart";
    assert!(auto(nights).warnings().contains(&over_one_day.to_owned()));
    let durations = plan_text(nights, "--type start=duration").unwrap();
    assert!(durations.warnings().is_empty());
}

#[test]
fn times_the_chart_leaves_out_of_its_dates_get_a_warning() {
    let text = "task,startdate,starttime,enddate,endtime\n\
                a,2026-01-05,09:00:00,2026-01-05,10:30:00\n\
                b,2026-01-06,10:00:00,2026-01-06,11:00:00\n";
    assert_eq!(
        auto(text).warnings(),
        [
            "starttime's times aren't drawn, as startdate has only dates: \
             combine the two columns to draw them"
        ]
    );
    // An end's times go with its dates, not the start's.
    let end_first = "task,startdate,enddate,endtime,starttime\n\
                     a,2026-01-05,2026-01-05,10:30:00,09:00:00\n";
    assert!(auto(end_first).warnings()[0].starts_with("starttime's times"));
    // Dates with times of their own need no others.
    let dated = text.replace("-05,", "-05T09:00,");
    assert!(auto(&dated).warnings().is_empty());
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
            "nothing to draw: no datetime for the start, and no duration named like one; \
             use --start"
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
    let text = "job,at,end_ms,took_ms\nx,2026-01-01T00:00Z,7200000,3600000\n";
    assert_eq!(auto(text).summary(), "start=at, duration=took_ms, 1 row");
    let given = plan_text(text, "--duration end_ms").unwrap();
    assert_eq!(given.summary(), "start=at, duration=end_ms, 1 row");
    // A name with an end in it can still say a length.
    let plan = auto("start,time_to_complete\n2026-01-01T10:00:00Z,00:01:10\n");
    assert_eq!(
        plan.summary(),
        "start=start, duration=time_to_complete, 1 row"
    );
}

#[test]
fn starts_and_ends_can_count_from_the_start_of_a_run() {
    for (text, expected) in [
        (
            "task,start_ms,end_ms\na,0,420\nb,430,900\n",
            "start=start_ms, end=end_ms, 2 rows",
        ),
        (
            "job,start_s,duration_ms\na,-5,90\n",
            "start=start_s, duration=duration_ms, 1 row",
        ),
        (
            "start_s,state\n0,on\n5,off\n",
            "start=start_s, color=state, 2 rows",
        ),
        // A time's name will do if nothing else is a time.
        (
            "ts_ms,state\n3932,on\n4932,off\n",
            "start=ts_ms, color=state, 2 rows",
        ),
        // A start and an end beat a datetime that's named like neither, and
        // a datetime named like a start beats both.
        (
            "ts,start_ms,end_ms,took_ms\n2026-01-01T00:00Z,0,90,80\n",
            "start=start_ms, end=end_ms, 1 row",
        ),
        (
            "started,start_ms,end_ms,took_ms\n2026-01-01T00:00Z,0,90,80\n",
            "start=started, duration=took_ms, 1 row",
        ),
        // A start alone may be a length, so it beats no datetime.
        (
            "timestamp,cold_start_ms,state\n2026-01-01T00:00Z,90,on\n",
            "start=timestamp, color=state, 1 row",
        ),
        // `time_to_start_ms` is always a length, and so never a start.
        (
            "start_ms,time_to_start_ms\n0,90\n",
            "start=start_ms, duration=time_to_start_ms, 1 row",
        ),
    ] {
        assert_eq!(auto(text).summary(), expected, "{text}");
    }

    let plan = auto("job,start_min,end_min\na,0,60\na,-30,0\na,60,\n");
    assert_eq!(spans(&plan), ["a: 0-0.5 0.5-1.5 1.5-1.5+"]);
    let explained = explain(&plan);
    assert_eq!(explained["x_kind"], "duration");
    assert_eq!(explained["units"], "start_min: min");
    assert!(explained.get("time_zone").is_none());
    let json = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<Plan>(&json).unwrap(), plan);
}

#[test]
fn a_start_and_an_end_that_go_together_are_drawn() {
    let recording = "start,end,created_at\n00:00:00,00:01:30,2026-01-01T10:00Z\n";
    let both = "start,end,started_at,ended_at\n\
                00:00:01,00:01:00,2026-01-01T10:00,2026-01-01T10:01\n";
    for (text, flags, expected) in [
        (
            "cold_start_ms,start,end\n2,00:00:10,00:00:11\n3,00:00:13,00:00:16\n",
            "",
            "start=start, end=end, 2 rows",
        ),
        (
            "ts_ms,start_ms,end_ms\n0,5,10\n1,11,15\n",
            "",
            "start=start_ms, end=end_ms, 2 rows",
        ),
        // A type given settles clocks, whatever else has dates.
        (
            recording,
            "--type start=duration",
            "start=start, end=end, 1 row",
        ),
        (
            recording,
            "--type end=datetime",
            "start=start, end=end, 1 row",
        ),
        // Clocks from the first hour may be durations, but dates are sure.
        (both, "", "start=started_at, end=ended_at, 1 row"),
        (both, "--type start=duration", "start=start, end=end, 1 row"),
        (both, "--type end=datetime", "start=start, end=end, 1 row"),
        (
            "start,scheduled_end,end\n00:00:01,01:01:00,00:01:00\n",
            "--type end=duration",
            "start=start, end=end, 1 row",
        ),
        // A start with no values goes with no end.
        (
            "planned_start,started_ms,ended_ms\ninfinity,5,10\ninfinity,11,15\n",
            "",
            "start=started_ms, end=ended_ms, 2 rows",
        ),
        // Lanes can be clocks.
        (
            "window,start,end\n00:01:30,2026-01-01,2026-01-02\n",
            "--by window",
            "start=start, end=end, by=window, 1 row",
        ),
        (
            "batch_start_ms,finished_at_s,status\n5,1104537600,ok\n10,1104537700,ok\n",
            "--by batch_start_ms",
            "start=finished_at_s, by=batch_start_ms, color=status, 2 rows",
        ),
    ] {
        let plan = plan_text(text, flags).unwrap();
        assert_eq!(plan.summary(), expected, "{text}{flags}");
    }
}

#[test]
fn offsets_beside_a_datetime_need_names_that_go_together() {
    let measured = "timestamp,cold_start_ms,end_to_end_ms,took_ms\n2026-01-01T00:00Z,120,480,300\n";
    for (text, flags, expected) in [
        (measured, "", "start=timestamp, duration=took_ms, 1 row"),
        (
            measured,
            "--start cold_start_ms",
            "start=cold_start_ms, end=end_to_end_ms, 1 row",
        ),
        (
            "cold_start_ms,end_to_end_ms\n120,480\n",
            "",
            "start=cold_start_ms, end=end_to_end_ms, 1 row",
        ),
        (
            "timestamp,cold_start_ms,fwdStartTimeNs,fwd_completed_ns\n2026-01-01T00:00Z,9,120,480\n",
            "",
            "start=fwdStartTimeNs, end=fwd_completed_ns, 1 row",
        ),
        (
            "timestamp,runStartTimestampMs,runEndTimeStampMs\n2026-01-01T00:00Z,12,34\n",
            "",
            "start=runStartTimestampMs, end=runEndTimeStampMs, 1 row",
        ),
    ] {
        let plan = plan_text(text, flags).unwrap();
        assert_eq!(plan.summary(), expected, "{text}{flags}");
    }
}

#[test]
fn an_end_with_no_start_to_go_with_is_a_length() {
    for (text, flags, expected) in [
        (
            "started_at,completion_time_s\n2026-01-01T00:00Z,42\n",
            "",
            "start=started_at, duration=completion_time_s, 1 row",
        ),
        (
            "started_at,start_to_end_ms\n2026-01-01T00:00Z,42\n",
            "",
            "start=started_at, duration=start_to_end_ms, 1 row",
        ),
        // A flag's column doesn't end the spans.
        (
            "started_at,completion_time_s,batch_end_at\n2026-01-01T00:00Z,42,2026-01-02T00:00Z\n",
            "--by batch_end_at",
            "start=started_at, duration=completion_time_s, by=batch_end_at, 1 row",
        ),
        // Seconds after a time of day, not from the start of a recording.
        (
            "start,completion_time_s\n09:00:00,42\n",
            "",
            "start=start, duration=completion_time_s, 1 row",
        ),
        (
            "start,end_s\n00:00:10,42\n",
            "",
            "start=start, end=end_s, 1 row",
        ),
        // An offset, whose start is another.
        (
            "started_at,start_ms,end_ms,status\n2026-01-01T00:00Z,5,42,ok\n",
            "",
            "start=started_at, color=status, 1 row",
        ),
        // A malformed end may still be the one to draw.
        (
            "started_at,ended_at,completion_time_s,status\n\
             2026-01-01,2026-01-02,42,ok\n2026-01-01,2026-01-02,42,ok\n2026-01-02,bad,42,ok\n",
            "",
            "start=started_at, color=status, 3 rows",
        ),
    ] {
        let plan = plan_text(text, flags).unwrap();
        assert_eq!(plan.summary(), expected, "{text}{flags}");
    }
}

#[test]
fn a_start_and_an_end_are_the_same_kind() {
    let mixed = "a start and an end are both datetimes or both durations";
    for (text, flags, expected) in [
        (
            "job,start_ms,finished\na,5,2026-01-01T00:00Z\n",
            "--start start_ms --end finished",
            format!("--start start_ms has durations and --end finished has datetimes: {mixed}"),
        ),
        (
            "job,started,end_ms\na,2026-01-01T00:00Z,5\n",
            "--start started --end end_ms",
            format!("--start started has datetimes and --end end_ms has durations: {mixed}"),
        ),
        (
            "chapter,start,end\na,00:00,01:30\n",
            "--type start=duration",
            format!(
                "nothing to draw: start has durations and end has datetimes: {mixed}; \
                 if end has durations, add --type end=duration"
            ),
        ),
        // In 2000 and 2005, either side of where Unix times get 10 digits.
        (
            "started_at_s,finished_at_s\n946684800,1104537600\n",
            "",
            format!(
                "nothing to draw: started_at_s has durations and finished_at_s has datetimes: \
                 {mixed}; if started_at_s has Unix times, add --type started_at_s=unix"
            ),
        ),
    ] {
        assert_eq!(plan_text(text, flags).unwrap_err().message, expected);
    }
    // One given says what the other is.
    let text = "started,start_ms,end_ms,ended\n2026-01-01T00:00Z,0,90,2026-01-01T01:00Z\n";
    for (flags, expected) in [
        ("--start start_ms", "start=start_ms, end=end_ms, 1 row"),
        ("--end end_ms", "start=start_ms, end=end_ms, 1 row"),
        ("--end ended", "start=started, end=ended, 1 row"),
    ] {
        assert_eq!(plan_text(text, flags).unwrap().summary(), expected);
    }
}

#[test]
fn a_column_left_out_doesnt_say_what_starts_and_ends_are() {
    let plan = auto("started,start_ms,end_ms\n2026-01-01,0,5\n2026-01-02,3,9\nbad,4,12\n");
    assert_eq!(plan.summary(), "start=start_ms, end=end_ms, 3 rows");
    assert_eq!(
        plan.warnings(),
        [
            "started was left out: 1 value isn't a datetime, on line 4: bad.\n\
             To draw the rest: --type started=datetime"
        ]
    );
}

#[test]
fn numbers_with_no_unit_say_which_flags_draw_them() {
    for (text, flags, summary) in [
        (
            "task,start,end\na,0,420\nb,430,900\n",
            "--type start=ms,end=ms",
            "start=start, end=end, 2 rows",
        ),
        (
            "ts,dur,ph\n1000,300,X\n1300,700,X\n",
            "--type ts=ms,dur=ms",
            "start=ts, duration=dur, by=ph, 2 rows",
        ),
        (
            "time,took\n5,9\n",
            "--start time --type time=ms,took=ms",
            "start=time, duration=took, 1 row",
        ),
        (
            "task,start,end\na,1767225600,1767225900\n",
            "--type start=unix,end=unix",
            "start=start, end=end, 1 row",
        ),
        ("time_ms,took_ms\n5,9\n", "--start time_ms", ""),
    ] {
        let message = plan_text(text, "").unwrap_err().message;
        assert!(message.ends_with(&format!(" {flags}")), "{text}{message}");
        if !summary.is_empty() {
            assert_eq!(plan_text(text, flags).unwrap().summary(), summary);
        }
    }
}

#[test]
fn offsets_far_from_0_count_from_the_first() {
    for (text, from) in [
        (
            "start_ms,end_ms\n8134299,8134301\n8134301,8134305\n",
            "2h 15m 34.299s",
        ),
        // Exactly 100 times as far from 0 as they're long isn't far.
        ("start_ms,end_ms\n600,606\n", ""),
        ("start_ms,end_ms\n601,607\n", "601ms"),
        ("start_ms,end_ms\n-8134305,-8134299\n", "−2h 15m 34.305s"),
        // One time has no length to compare.
        ("start_ms,end_ms\n8134299,8134299\n", ""),
    ] {
        let explained = explain(&auto(text));
        let counts_from = explained
            .get("counts_from")
            .map_or("", |v| v.as_str().unwrap());
        assert_eq!(counts_from, from, "{text}");
    }
}

#[test]
fn placeholder_dates_are_empty() {
    const DAY: &str = "2026-01-01T";
    let placeholder =
        |column: &str, s: &str| format!("{column} has 1 placeholder date, read as empty: {s}");
    for end in [
        "0001-01-01T00:00:00Z",
        "0001-01-01T05:53:28+05:53",
        "9999-12-31",
        "9999-12-31T23:59:59.9999999Z",
        "1970-01-01T00:00:00Z",
        "1969-12-31T16:00:00-08:00",
        "infinity",
    ] {
        let rows = format!("a,{DAY}00:00Z,{DAY}02:00Z\na,{DAY}02:00Z,{end}\n");
        let plan = auto(&format!("job,start,end\n{rows}"));
        assert_eq!(spans(&plan), ["a: 0-2 2-2+"], "{end}");
        assert_eq!(plan.warnings(), [placeholder("end", end)]);
        // A row with no start is left out.
        let rows = format!("a,{DAY}00:00Z,{DAY}02:00Z\na,{end},{DAY}02:00Z\n");
        let plan = auto(&format!("job,start,end\n{rows}"));
        assert_eq!(spans(&plan), ["a: 0-2"], "{end}");
        assert_eq!(
            plan.warnings(),
            [
                placeholder("start", end),
                "left out 1 row with no start".to_owned()
            ]
        );
    }
    // Dates close to them are real.
    let plan = auto("start,end\n1969-12-31T23:00Z,1970-01-01T01:00Z\n");
    assert_eq!(spans(&plan), [": 0-2"]);
    assert!(plan.warnings().is_empty());
    // Unix times can have words for a missing one.
    let plan = auto("start_unix,end_unix\n1767225600,1767232800\n1767232800,infinity\n");
    assert_eq!(spans(&plan), [": 0-2 2-2+"]);
    assert_eq!(plan.warnings(), [placeholder("end_unix", "infinity")]);
    let plan = auto("start_unix,end_unix\n1767225600,1767232800\n1767232800,9999-12-31\n");
    assert_eq!(spans(&plan), [": 0-2 2-2+"]);
}

#[test]
fn the_start_of_1970_is_real_among_dates_as_old() {
    for (text, expected) in [
        // Offsets, as tools that only draw dates are given them.
        (
            "job,start,end\na,1970-01-01 00:00:00,1970-01-01 02:00:00\n\
             a,1970-01-01 02:00:00,1970-01-01 03:00:00\n",
            "a: 0-2 2-3",
        ),
        (
            "job,start,end\na,1969-12-31,1970-01-01\na,1970-01-01,1970-01-02\n",
            "a: 0-24 24-48",
        ),
    ] {
        let plan = auto(text);
        assert_eq!(spans(&plan), [expected], "{text}");
        assert!(plan.warnings().is_empty(), "{text}");
    }
    // Clocks say nothing of how old the dates are.
    let text = "start,end,break,lunch\n2026-01-01T00:00,1970-01-01,10:00,12:00\n";
    assert_eq!(spans(&auto(text)), [": 0-0+"]);
    // Unix times do.
    let text = "start_unix,end,born\n1767225600,2026-01-01T02:00Z,1985-01-01\n\
                1767232800,1970-01-01T00:00Z,1985-01-02\n";
    assert_eq!(spans(&auto(text)), [": 0-2 2-2+"]);

    let error = plan_text("start,end\n1970-01-01,2026-01-01T02:00Z\n", "").unwrap_err();
    assert_eq!(error.message, "nothing to draw: no row has a start");
    assert_eq!(
        error.help.unwrap(),
        "start has 1 placeholder date, read as empty: 1970-01-01"
    );
}

#[test]
fn a_column_of_only_placeholders_is_what_the_other_is() {
    for (text, expected) in [
        // Every span is still going.
        (
            "start,end\n2026-01-01T00:00Z,infinity\n2026-01-01T02:00Z,infinity\n",
            ": 0-2+ 2-2+",
        ),
        (
            "start_unix,end_s\n1767225600,0\n1767232800,0\n",
            ": 0-2+ 2-2+",
        ),
        (
            "start,end_ms\n2026-01-01T00:00Z,0\n2026-01-01T02:00Z,0\n\
             2026-01-01T02:00Z,infinity\n",
            ": 0-2+ 2-2+ 2-2+",
        ),
        // 0 is a real offset.
        ("ts_ms,end_ms\n0,18000000\n", ": 0-5"),
        ("start_hour,end_hour\n0,0\n", ": 0-0"),
        ("start_hour,duration_hour\n0,5\n-1,1\n", ": 0-1 1-6"),
        // So is midnight in times with no date.
        ("start,end\n00:00,05:00\n", ": 0-5"),
    ] {
        let plan = auto(text);
        assert_eq!(spans(&plan)[0], expected, "{text}");
    }
    let plan = auto("start,end_ms\n2026-01-01T00:00Z,0\n");
    assert_eq!(
        explain(&plan)["types"],
        "start: datetime, end_ms: datetime (ms since 1970, like start)"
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

/// Devices that report at the same times, in two rooms with the same numbers.
const DEVICES: &str = "time,room,device,state\n\
     2026-03-02T10:00,hall,1,on\n2026-03-02T10:00,hall,2,off\n\
     2026-03-02T10:00,attic,1,off\n2026-03-02T10:00,attic,2,on\n\
     2026-03-02T11:00,hall,1,off\n2026-03-02T11:00,hall,2,on\n\
     2026-03-02T11:00,attic,1,on\n2026-03-02T11:00,attic,2,off\n";

#[test]
fn a_column_that_tells_apart_changes_at_the_same_time_names_the_lanes_too() {
    let plan = auto(DEVICES);
    assert_eq!(
        plan.summary(),
        "start=time, by=room · device, color=state, 8 rows"
    );
    assert_eq!(plan.warnings(), Vec::<String>::new());
    let picked = explain(&plan)["picked"].to_string();
    assert!(
        picked.contains("device (tells apart rows that share a lane and a time)"),
        "{picked}"
    );
    // Each room can have numbers of its own, or names, which are better than
    // numbers. And it doesn't matter if the devices all agree.
    let numbers = DEVICES
        .replace("attic,1", "attic,3")
        .replace("attic,2", "attic,4");
    let names = DEVICES
        .replace("device", "unit,device")
        .replace(",1,", ",1,door,")
        .replace(",2,", ",2,window,");
    for csv in [numbers, names, DEVICES.replace("off", "on")] {
        assert_eq!(explain(&auto(&csv))["by"], "room, device", "{csv}");
    }
    // Text could be the states if none is named like one, so it's numbers that
    // name the lanes.
    let doors = "time,device,position,locked\n\
         2026-03-02T10:00,1,open,false\n2026-03-02T10:00,2,closed,true\n\
         2026-03-02T11:00,1,closed,false\n2026-03-02T11:00,2,open,false\n";
    assert_eq!(
        auto(doors).summary(),
        "start=time, by=device, color=position, 4 rows"
    );
    // --by is taken as given.
    let plan = plan_text(DEVICES, "--by room").unwrap();
    assert_eq!(explain(&plan)["by"], "room");
    assert!(plan.warnings()[0].ends_with("try --by room,device"));
    // Intervals at the same time get rows of their own in their lane.
    let intervals = DEVICES
        .replace("state", "state,took")
        .replace("on\n", "on,5min\n")
        .replace("off\n", "off,5min\n");
    assert_eq!(
        auto(&intervals).summary(),
        "start=time, duration=took, by=room, color=state, 8 rows"
    );
}

#[test]
fn numbers_that_describe_a_state_dont_name_the_lanes() {
    // Machines polled together, as factories log them: `alarm` tells apart the
    // rows at each time too, but is 1 only when the status is 3.
    let machines = "time,alarm,machine,status\n\
         2026-03-02T10:00,0,1,2\n2026-03-02T10:00,1,2,3\n\
         2026-03-02T10:01,1,1,3\n2026-03-02T10:01,0,2,2\n\
         2026-03-02T10:02,0,1,2\n2026-03-02T10:02,1,2,3\n";
    let plan = auto(machines);
    assert_eq!(
        plan.summary(),
        "start=time, by=machine, color=status, 6 rows"
    );
    assert_eq!(plan.warnings(), Vec::<String>::new());

    // Each light has a brightness of its own when it's on.
    let lights = "time,light,brightness,state\n\
         2026-03-02T10:00,hall,128,on\n2026-03-02T10:00,hall,0,off\n\
         2026-03-02T11:00,attic,255,on\n2026-03-02T11:00,attic,0,off\n";
    // These have more values than rows that share a time.
    let readings = "time,temperature,state\n\
         2026-03-02T10:00,20,on\n2026-03-02T10:00,21,off\n\
         2026-03-02T11:00,21,on\n2026-03-02T11:00,22,off\n\
         2026-03-02T12:00,22,on\n2026-03-02T12:00,20,off\n";
    let fractions = "time,volts,state\n\
         2026-03-02T10:00,1.5,on\n2026-03-02T10:00,3.5,off\n\
         2026-03-02T11:00,3.5,on\n2026-03-02T11:00,1.5,off\n";
    let all_different = "time,temperature,state\n\
         2026-03-02T10:00,20,on\n2026-03-02T10:00,21,off\n\
         2026-03-02T10:00,22,on\n2026-03-02T10:00,23,off\n";
    for (csv, by) in [
        (lights, "light"),
        (readings, ""),
        (fractions, ""),
        (all_different, ""),
    ] {
        let plan = auto(csv);
        assert_eq!(explain(&plan)["by"], by, "{csv}");
        assert!(plan.warnings()[0].starts_with("left out "), "{csv}");
    }
    // Without rows at the same time, nothing says that IDs name things.
    let apart = "time,user_id,state\n2026-03-02T10:00,1,on\n2026-03-02T10:01,2,off\n\
         2026-03-02T10:02,1,off\n2026-03-02T10:03,2,on\n";
    assert_eq!(auto(apart).summary(), "start=time, color=state, 4 rows");
}

#[test]
fn changes_left_out_for_another_at_the_same_time_are_counted() {
    // There are more devices than rows at any time, so it only suggests them,
    // and not the events, which would nearly all get a lane of their own. Two
    // rows say that device 2 is off, so one of them can go.
    let sparse = "time,event,device,state\n2026-03-02T10:00,1,1,on\n\
         2026-03-02T10:00,2,2,off\n2026-03-02T10:00,2,2,off\n\
         2026-03-02T11:00,3,3,on\n2026-03-02T12:00,4,4,off\n2026-03-02T13:00,5,1,off\n\
         2026-03-02T13:00,6,2,on\n2026-03-02T14:00,7,3,off\n2026-03-02T15:00,8,4,on\n";
    let plan = auto(sparse);
    assert_eq!(plan.summary(), "start=time, color=state, 9 rows");
    assert_eq!(
        plan.warnings(),
        [
            "left out 2 rows with the same time as another row in their lane, \
             such as 2026-03-02 10:00. If device names the lanes, try --by device"
        ]
    );
    for csv in [sparse, &sparse.replace("state", "position")] {
        assert!(auto(csv).warnings()[0].ends_with("try --by device"));
        let plan = plan_text(csv, "--by device").unwrap();
        assert_eq!(plan.warnings(), Vec::<String>::new());
    }
    // It adds to the lanes there are.
    let in_a_room = sparse
        .replace("time,", "time,my room,")
        .replace(":00,", ":00,hall,");
    let warnings = auto(&in_a_room).warnings();
    assert!(
        warnings[0].ends_with("If device names the lanes, try --by 'my room,device'"),
        "{warnings:?}"
    );
    // Offsets are written as durations, not dates in 1970.
    let offsets = "start_ms,device,state\n1000,1,on\n3932,1,off\n3932,2,on\n\
         4000,2,off\n5000,3,on\n6000,3,off\n";
    let warnings = auto(offsets).warnings();
    assert!(
        warnings[0].ends_with("such as 3.932 s. If device names the lanes, try --by device"),
        "{warnings:?}"
    );
    // The column suggested tells the most rows apart, which may not be all of
    // them: here, a machine has two errors in an hour.
    let errors = "time,shift,machine,error\n\
         2026-03-02T10:00,1,1,e1\n2026-03-02T10:00,1,1,e2\n2026-03-02T10:00,1,2,e3\n\
         2026-03-02T10:00,2,3,e4\n2026-03-02T12:00,2,3,e1\n2026-03-02T13:00,1,2,e1\n";
    let warnings = auto(errors).warnings();
    assert!(
        warnings[0].starts_with("left out 3 rows ") && warnings[0].ends_with("try --by machine"),
        "{warnings:?}"
    );
    // None is suggested if none would help.
    let clash = "time,room,floor,state\n2026-03-02T10:00,hall,1,on\n\
         2026-03-02T10:00,hall,1,off\n2026-03-02T11:00,attic,2,on\n\
         2026-03-02T12:00,hall,1,on\n2026-03-02T13:00,attic,2,off\n";
    assert_eq!(
        auto(clash).warnings(),
        [
            "left out 1 row with the same time as another row in its lane, \
             such as 2026-03-02 10:00"
        ]
    );
    // Nor if each lane would then stay in one state, leaving no changes to draw.
    let steady = "time,heater,mode\n2026-03-02T10:00,1,eco\n2026-03-02T10:00,2,boost\n\
         2026-03-02T10:00,3,eco\n2026-03-02T11:00,1,eco\n2026-03-02T11:00,2,boost\n\
         2026-03-02T11:00,3,eco\n";
    let warnings = auto(steady).warnings();
    assert!(
        warnings[0].starts_with("left out 2 rows ") && warnings[0].ends_with("2026-03-02 10:00"),
        "{warnings:?}"
    );
}

#[test]
fn the_latest_of_rows_at_the_same_time_is_drawn() {
    let log = "time,check,state\n2026-03-02T10:00,build,pending\n\
         2026-03-02T11:00,license,pending\n2026-03-02T11:00,license,success\n\
         2026-03-02T12:00,build,success\n";
    let drawn = ["build: pending success", "license: success"];
    assert_eq!(states(&auto(log)), drawn);
    // Some logs list the newest first, as GitHub does for a commit's checks.
    let mut lines: Vec<&str> = log.lines().collect();
    lines[1..].reverse();
    assert_eq!(states(&auto(&lines.join("\n"))), drawn);
    // One that lists each check in turn doesn't, even if it ends on an older
    // row than it starts on.
    let by_check = "time,check,state\n2026-03-02T11:00,build,pending\n\
         2026-03-02T12:00,build,running\n2026-03-02T12:00,build,success\n\
         2026-03-02T09:00,license,pending\n2026-03-02T10:00,license,success\n";
    assert_eq!(
        states(&auto(by_check)),
        ["build: pending success", "license: pending success"]
    );
}

#[test]
fn lanes_with_the_same_joined_name_stay_apart() {
    let plan = auto(
        "time,room,unit,state\n\
         2026-03-02T10:00,A · B,C,on\n2026-03-02T10:00,A,B · C,off\n\
         2026-03-02T10:00,A · B,D,on\n2026-03-02T10:00,A,D,on\n\
         2026-03-02T11:00,A · B,C,off\n2026-03-02T11:00,A,B · C,on\n",
    );
    assert_eq!(explain(&plan)["by"], "room, unit");
    assert_eq!(states(&plan)[0], "A · B · C: on off");
    assert_eq!(states(&plan)[1], "A · B · C: off on");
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
        "render timeline: nothing to draw: no datetime for the start, and no duration named \
         like one; use --start, or for Unix times, --type, as in --type seen=unix-ms\n\
         help: columns: host (string), took_s (duration), n (number), seen (number)"
    );
    let unix = plan_text("host,at\na,1797840000\n", "--start at").unwrap_err();
    assert_eq!(
        unix.message,
        "--start at is a number column, not a datetime or a duration; for Unix times, \
         add --type at=unix"
    );
    let not_a_time = plan_text("host,at\na,2026-01-01\n", "--start host").unwrap_err();
    assert_eq!(
        not_a_time.message,
        "--start host is a string column, not a datetime or a duration"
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

    // Sizes aren't states, even beside a value that isn't one.
    let csv = "start,result_bytes,result\n0s,0,ok\n1s,0,fail\n2s,error,fail\n";
    assert_eq!(plan_text(csv, "").unwrap().explain()["color"], "result");
}
