//! Line chart plans: what `render linechart` picks for each fixture, and the
//! rules behind it on tiny tables.

use render_press::charts::linechart::Quantity;
use render_press::charts::{self, ChartOptions, LegendPlace, Plan, Request, linechart};
use render_press::input;
use render_press::plan::{Error, Options, Zone};
use serde_json::{Value, json};

fn fixture(path: &str) -> Plan {
    let bytes = std::fs::read(format!(
        "{}/tests/fixtures/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let table = input::read(&bytes).unwrap();
    charts::plan(table, &linechart(None, &[], &[]), Options::default()).unwrap()
}

fn linechart(x: Option<&str>, y: &[&str], by: &[&str]) -> Request {
    Request::Linechart(linechart::Flags {
        x: x.map(str::to_owned),
        y: y.iter().map(|s| s.to_string()).collect(),
        by: by.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    })
}

fn plan_csv(csv: &str, request: Request) -> Result<Plan, Error> {
    let table = input::read(csv.as_bytes()).unwrap();
    charts::plan(table, &request, Options::default())
}

/// The plan of a CSV table with every column picked automatically.
fn auto(csv: &str) -> Plan {
    plan_csv(csv, linechart(None, &[], &[])).unwrap()
}

fn explain(plan: &Plan) -> Value {
    plan.explain()
}

/// The plan as the Nushell module sees it, points and all.
fn full(plan: &Plan) -> Value {
    serde_json::to_value(plan).unwrap()
}

fn snapshot(plan: &Plan) -> Value {
    json!({
        "summary": plan.summary(),
        "explain": plan.explain(),
    })
}

#[test]
fn daily_users() {
    insta::assert_json_snapshot!(snapshot(&fixture("synthetic/daily-users.csv")));
}

#[test]
fn daily_users_wide() {
    insta::assert_json_snapshot!(snapshot(&fixture("synthetic/daily-users-wide.json")));
}

#[test]
fn ci_daily_success_rate() {
    insta::assert_json_snapshot!(snapshot(&fixture("derived/ci-daily.json")));
}

#[test]
fn ci_daily_success_rate_and_median() {
    insta::assert_json_snapshot!(snapshot(&fixture("derived/ci-daily-median.json")));
}

#[test]
fn ci_runs() {
    insta::assert_json_snapshot!(snapshot(&fixture("synthetic/ci-runs.json")));
}

#[test]
fn fremont_bridge() {
    insta::assert_json_snapshot!(snapshot(&fixture("seattle/fremont-bridge.csv")));
}

#[test]
fn home_assistant_sensors() {
    insta::assert_json_snapshot!(snapshot(&fixture("derived/ha-sensors.json")));
}

#[test]
fn plans_round_trip_through_json() {
    let plan = fixture("synthetic/daily-users.csv");
    let json = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<Plan>(&json).unwrap(), plan);
}

#[test]
fn times_without_an_offset_are_shown_as_written() {
    let naive = auto("time,v\n2026-01-02 10:00:00,1\n2026-01-02 11:00:00.5,2\n");
    assert_eq!(explain(&naive)["time_zone"], "none, shown as written");
    assert_eq!(
        full(&naive)["lines"][0]["segments"][0][0][0],
        1_767_348_000_000.0
    );

    let offset = auto("time,v\n2026-01-02T10:00:00+02:00,1\n2026-01-02T11:00:00Z,2\n");
    assert_eq!(explain(&offset)["time_zone"], "UTC");
    assert_eq!(
        full(&offset)["lines"][0]["segments"][0][0][0],
        1_767_340_800_000.0
    );
}

#[test]
fn time_labels_follow_the_span() {
    let format = |csv: &str| explain(&auto(csv))["time_labels"].clone();
    assert_eq!(
        format("t,v\n2026-01-02T10:00,1\n2026-01-02T10:01:30,2\n"),
        "%H:%M:%S"
    );
    assert_eq!(
        format("t,v\n2026-01-02T10:00,1\n2026-01-03T10:00,2\n"),
        "%H:%M"
    );
    assert_eq!(format("t,v\n2026-01-02,1\n2026-02-02,2\n"), "%b %d");
    assert_eq!(format("t,v\n2026-01-02,1\n2026-01-03,2\n"), "%b %d");
    assert_eq!(format("t,v\n2024-01-02,1\n2026-02-02,2\n"), "%Y-%m");
    // A lone point is drawn a day wide, and rows with nothing to draw
    // don't widen the span.
    assert_eq!(format("t,v\n2026-01-02T10:00,1\n"), "%H:%M");
    assert_eq!(
        format("t,v\n2026-01-02T10:00,1\n2026-01-02T10:01,\n"),
        "%H:%M"
    );
    assert_eq!(format("t,v\n2026-01-02,1\n"), "%b %d");
}

#[test]
fn a_word_for_a_missing_value_breaks_the_line() {
    let plan = auto("date,state\n2026-01-01,1\n2026-01-02,unavailable\n2026-01-03,1\n");
    assert_eq!(plan.summary(), "x=date, y=state, 3 rows");
    assert_eq!(explain(&plan)["lines"][0]["segments"], 2);
}

#[test]
fn a_few_words_among_numbers_are_warned_about() {
    // host and ver are text, and run_id is an ID, so their words aren't
    // missing or malformed values.
    let plan = auto(
        "date,v,temp,host,ver,run_id\n\
         2026-01-01,1,20,a,1.2.0,1\n2026-01-02,2,unavailable,a,1.2.1,2\n\
         2026-01-03,3,21,a,1.2.1,pending\n2026-01-04,4,unknown,a,latest,3\n\
         2026-01-05,5,unavailable,a,1.3.0,4\n2026-01-06,6,22,a,1.3.0,5\n\
         2026-01-07,7,23,a,1.3.0,6\n",
    );
    assert_eq!(
        plan.warnings(),
        ["temp has 3 missing values: unavailable, unknown"]
    );
    assert_eq!(plan.summary(), "x=date, y=v,temp, by=ver, 7 rows");
}

#[test]
fn csv_fields_past_the_header_are_warned_about() {
    // Windows line breaks and a blank line don't throw the line number off.
    let plan = auto(
        "date,v\r\n2026-01-01,1\r\n\r\n2026-01-02,2,x\r\n2026-01-03,3\r\n2026-01-04,4,x,y\r\n",
    );
    assert_eq!(
        plan.warnings(),
        ["left out fields past the 2 header columns in 2 rows, first on line 4"]
    );
}

#[test]
fn csv_rows_shorter_than_the_header_are_warned_about() {
    // A quoted field across lines doesn't throw the line number off.
    let csv = "date,note,v\n2026-01-01,\"a\nb\",1\n\n2026-01-02,b\n2026-01-03,c,3\n";
    assert_eq!(
        auto(csv).warnings(),
        ["1 row on line 5 has fewer fields than the header, so its last columns are empty"]
    );
    assert_eq!(
        auto(&format!("{csv}2026-01-04\n")).warnings(),
        [
            "2 rows, first on line 5, have fewer fields than the header, \
          so their last columns are empty"
        ]
    );
}

#[test]
fn only_empty_cells_are_gaps() {
    let plan = auto("date,v\n2026-01-01,1\n2026-01-02,\n2026-01-03,3\n2026-01-04,4\n");
    assert_eq!(explain(&plan)["types"], "date: datetime, v: number");
    assert_eq!(explain(&plan)["lines"][0]["segments"], 2);
}

#[test]
fn true_and_false_are_bools_drawn_as_steps() {
    let plan = auto("date,up\n2026-01-01,true\n2026-01-02,FALSE\n2026-01-03,true\n");
    assert_eq!(explain(&plan)["types"], "date: datetime, up: bool");
    assert_eq!(explain(&plan)["drawn_as"], "steps");
}

#[test]
fn type_detection_can_be_turned_off() {
    let table = input::read(b"date,v\n2026-01-01,1\n2026-01-02,2\n").unwrap();
    let err = charts::plan(
        table,
        &linechart(None, &[], &[]),
        Options {
            detect_types: false,
            ..Options::default()
        },
    )
    .unwrap_err();
    assert_eq!(
        err.help.as_deref(),
        Some("columns: date (string), v (string)")
    );
}

#[test]
fn integers_are_numbers_not_epoch_times() {
    let plan = auto("ts,v\n1767225600,5\n1767225660,7\n1767225720,6\n");
    assert_eq!(plan.summary(), "x=ts, y=v, 3 rows");
    assert_eq!(explain(&plan)["x_kind"], "number");
}

#[test]
fn columns_named_like_ids_are_not_plotted() {
    let plan = auto("user_id,date,count\n7,2026-01-01,5\n8,2026-01-02,6\n");
    assert_eq!(plan.summary(), "x=date, y=count, 2 rows");
    assert_eq!(explain(&plan)["ignored"], "user_id (named like an ID)");
}

#[test]
fn without_a_datetime_x_is_a_sorted_measure_or_the_row() {
    assert_eq!(
        auto("size,ms\n1,5\n2,9\n4,20\n").summary(),
        "x=size, y=ms, 3 rows"
    );
    assert_eq!(auto("ms\n5\n9\n20\n").summary(), "x=row, y=ms, 3 rows");
}

#[test]
fn x_can_be_a_duration_or_unix_time_by_its_name() {
    let x = |csv: &str| {
        let plan = auto(csv);
        let explained = explain(&plan);
        let kind = explained["x_kind"].as_str().unwrap().to_owned();
        (plan.summary(), kind, explained["units"].clone())
    };
    let elapsed = x("elapsed_s,v\n0,1\n600,2\n");
    let summary = "x=elapsed_s, y=v, 2 rows".to_owned();
    assert_eq!(
        elapsed,
        (summary, "duration".into(), json!("elapsed_s: min"))
    );
    // A Unix time is a datetime, so it's x even when it isn't first.
    let unix = x("v,ts_ms\n1,1767225600000\n2,1767229200000\n");
    let summary = "x=ts_ms, y=v, 2 rows".to_owned();
    assert_eq!(unix, (summary, "datetime".into(), json!("")));
}

#[test]
fn a_duration_x_far_from_0_counts_from_the_lowest() {
    let counts = |csv: &str, request: Request| {
        let explained = explain(&plan_csv(csv, request).unwrap());
        (
            explained["units"].clone(),
            explained.get("counts_from").cloned(),
        )
    };
    let x = || linechart(Some("x_s"), &[], &[]);
    let far = "x_s,v\n8135,1\n8134,2\n8140,3\n";
    assert_eq!(
        counts(far, x()),
        (json!("x_s: s"), Some(json!("2h 15m 34s")))
    );
    // Not if the axis reaches most of the way to 0, or has no length.
    assert_eq!(
        counts("x_s,v\n100,1\n101,2\n", x()),
        (json!("x_s: s"), None)
    );
    assert_eq!(
        counts("x_s,v\n7200,1\n7200,2\n", x()),
        (json!("x_s: h"), None)
    );
    // A row with no value isn't drawn.
    let gap = "x_s,v\n0,\n8134,2\n8140,3\n";
    assert_eq!(counts(gap, x()).1, Some(json!("2h 15m 34s")));
    let log = Request::Linechart(linechart::Flags {
        x: Some("x_s".to_owned()),
        x_log: true,
        ..Default::default()
    });
    assert_eq!(counts(far, log).1, None);
}

#[test]
fn by_skips_columns_that_dont_split_the_lines_further() {
    let plan = auto(
        "date,host,region,unit,v\n\
         2026-01-01,a,east,%,1\n2026-01-01,b,west,%,2\n\
         2026-01-02,a,east,%,3\n2026-01-02,b,west,%,4\n",
    );
    assert_eq!(plan.summary(), "x=date, y=v, by=host, 4 rows");
    assert_eq!(
        explain(&plan)["ignored"],
        "region (doesn't split the lines further), unit (one value)"
    );
}

#[test]
fn by_takes_numbers_with_a_few_words_if_they_say_which_line_a_row_is_in() {
    // An ID.
    let ids = auto("date,device_id,v\n2026-01-01,1,5\n2026-01-02,1,6\n2026-01-03,A,9\n");
    assert_eq!(ids.summary(), "x=date, y=v, by=device_id, 3 rows");
    // Rows that share an x have different ones.
    let sizes = "date,shop,size,sold\n\
                 2026-01-01,a,38,1\n2026-01-01,a,40,2\n2026-01-01,a,XL,3\n\
                 2026-01-02,a,38,2\n2026-01-02,a,40,3\n2026-01-02,b,40,3\n";
    let plan = auto(sizes);
    assert_eq!(plan.summary(), "x=date, y=sold, by=shop · size, 6 rows");
    assert!(plan.warnings().is_empty());
    // Not if they'd have to draw two rows at one x in a line anyway.
    let twice = auto(&format!("{sizes}2026-01-02,b,40,4\n"));
    assert_eq!(twice.summary(), "x=date, y=sold, by=shop, 7 rows");
    assert!(twice.warnings()[0].starts_with("size was left out: 1 value isn't a number"));
}

/// Checks that a line chart warns that it left `month` out, and its columns.
#[track_caller]
fn leaves_months_out(csv: &str, summary: &str) {
    let plan = auto(csv);
    assert_eq!(plan.summary(), summary);
    assert_eq!(
        plan.warnings(),
        [
            "month was left out: its months have no day, as in 2026-01.\n\
          For a time axis, add one, as in 2026-01-01"
        ]
    );
    let ignored = explain(&plan)["ignored"].to_string();
    assert!(ignored.contains("month (months with no day)"), "{ignored}");
}

#[test]
fn months_with_no_day_warn_where_a_date_would_be_x() {
    leaves_months_out(
        "month,sold\n2026-01,4\n,2\n2026-02,9\n2026-03,6\n",
        "x=row, y=sold, 4 rows",
    );
    leaves_months_out(
        "month,sold,returned\n2026-01,4,3\n2026-02,6,1\n2026-03,9,2\n",
        "x=sold, y=returned, 3 rows",
    );
    // A gap in two rows doesn't make the months repeat.
    leaves_months_out(
        "day,month,temp\n1,2026-01,7\n2,N/A,2\n3,2026-02,9\n4,N/A,4\n",
        "x=day, y=temp, 4 rows",
    );
    // A column named like a time comes first, unless a flag takes it.
    let cohorts = "cohort,date,v\n2025-01,2026-01,4\n2025-01,2026-02,9\n2025-02,2026-03,5\n";
    for (by, splits, left_out) in [
        (&[][..], "cohort", "date"),
        (&["cohort"], "cohort", "date"),
        (&["date"], "date", "cohort"),
    ] {
        let plan = plan_csv(cohorts, linechart(None, &[], by)).unwrap();
        assert_eq!(plan.summary(), format!("x=row, y=v, by={splits}, 3 rows"));
        let warnings = plan.warnings();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with(&format!("{left_out} was left out: its months")));
    }
    // They don't split the lines either, as each would be a dot.
    let shops = "2026-01,a,7\n2026-01,b,2\n2026-02,a,9\n2026-02,b,4\n";
    leaves_months_out(
        &format!("month,shop,sold\n{shops}"),
        "x=row, y=sold, by=shop, 4 rows",
    );
    // Nor if x is the same in every row, and then --by month isn't suggested.
    let level = shops.replace(",a,", ",a,1,").replace(",b,", ",b,1,");
    let plan = auto(&format!("month,shop,level,sold\n{level}"));
    assert_eq!(plan.summary(), "x=level, y=sold, by=shop, 4 rows");
    assert_eq!(
        plan.warnings(),
        [
            "month was left out: its months have no day, as in 2026-01.\n\
             For a time axis, add one, as in 2026-01-01",
            "4 rows have the same level as another in their line, such as 1, \
             and are drawn as dots: combine them"
        ]
    );
}

#[test]
fn months_with_no_day_dont_warn_where_they_wouldnt_be_x() {
    let quiet = |csv: &str, x: Option<&str>, by: &[&str], summary: &str| {
        let plan = plan_csv(csv, linechart(x, &[], by)).unwrap();
        assert_eq!(plan.summary(), summary);
        assert!(plan.warnings().is_empty(), "{:?}", plan.warnings());
        let ignored = explain(&plan)["ignored"].to_string();
        assert!(!ignored.contains("months with no day"), "{ignored}");
    };
    let days = "month,day,temp\n2026-01,1,7\n2026-02,1,2\n2026-01,2,9\n2026-02,2,4\n";
    quiet(days, None, &[], "x=day, y=temp, by=month, 4 rows");
    let sold = "month,sold\n2026-01,7\n2026-01,2\n2026-02,9\n2026-02,4\n";
    quiet(sold, None, &["month"], "x=row, y=sold, by=month, 4 rows");
    let dated = "month,date,sold\n2026-01,2026-01-31,7\n2026-02,2026-02-28,2\n";
    quiet(dated, None, &[], "x=date, y=sold, 2 rows");
    let one = "month,sold\n2026-01,7\n2026-01,2\n";
    quiet(one, None, &[], "x=row, y=sold, 2 rows");
    let spaced = "month,sold\n2026-01,7\n 2026-01,2\n";
    quiet(spaced, None, &[], "x=row, y=sold, 2 rows");
    let given = "month,level,sold\n2026-01,1,7\n2026-02,2,2\n";
    quiet(given, Some("level"), &[], "x=level, y=sold, 2 rows");
    // There's no month 13, so these are case numbers.
    let cases = "case,sold\n2026-11,7\n2026-12,2\n2026-13,4\n";
    quiet(cases, None, &[], "x=row, y=sold, 3 rows");
}

#[test]
fn at_most_ten_lines_keeping_the_largest() {
    let mut csv = String::from("date,host,v\n");
    for host in 0..12 {
        for day in 1..=3 {
            csv += &format!("2026-01-0{day},h{host:02},{}\n", 100 + host);
        }
    }
    let plan = auto(&csv);
    assert_eq!(explain(&plan)["lines"].as_array().unwrap().len(), 10);
    assert_eq!(explain(&plan)["left_out"], "h01, h00");
    assert_eq!(plan.warnings(), ["left out 2 lines: h01, h00"]);
}

#[test]
fn lines_without_totals_keep_the_first_seen() {
    let mut csv = String::from("date,host,v\n");
    for host in 0..12 {
        csv += &format!("2026-01-01,h{host:02},-{host}.5\n2026-01-02,h{host:02},1\n");
    }
    assert_eq!(explain(&auto(&csv))["left_out"], "h10, h11");
}

#[test]
fn several_measures_leave_room_for_fewer_series() {
    let mut csv = String::from("date,host,a,b\n");
    for host in 0..6 {
        csv += &format!("2026-01-01,h{host},1,2\n2026-01-02,h{host},1,2\n");
    }
    let plan = auto(&csv);
    assert_eq!(explain(&plan)["lines"].as_array().unwrap().len(), 10);
    assert_eq!(plan.warnings(), ["left out 1 series (2 lines): h5"]);
}

#[test]
fn missing_days_break_regular_lines() {
    let plan =
        auto("date,v\n2026-01-01,1\n2026-01-02,2\n2026-01-03,3\n2026-01-05,5\n2026-01-06,6\n");
    assert_eq!(explain(&plan)["spacing"], "every 1 day");
    assert_eq!(explain(&plan)["gaps"], 1);
    assert_eq!(explain(&plan)["drawn_as"], "lines");
    assert_eq!(explain(&plan)["lines"][0]["segments"], 2);
}

/// How many lines a chart of dates draws, and how `--explain` describes their
/// spacing.
fn spacing_of(dates: &[&str]) -> (Value, Value, Value) {
    let rows = dates.iter().enumerate().map(|(i, d)| format!("{d},{i}\n"));
    let explain = explain(&auto(&format!("date,v\n{}", rows.collect::<String>())));
    (
        explain["spacing"].clone(),
        explain["drawn_as"].clone(),
        explain["lines"][0]["segments"].clone(),
    )
}

#[test]
fn dates_an_even_number_of_months_apart_are_regular() {
    let cases: [(&[&str], &str, usize); 8] = [
        (
            &["2026-01-01", "2026-02-01", "2026-03-01", "2026-04-01"],
            "every 1 month",
            1,
        ),
        // April is missing.
        (
            &[
                "2026-01-15",
                "2026-02-15",
                "2026-03-15",
                "2026-05-15",
                "2026-06-15",
            ],
            "every 1 month",
            2,
        ),
        // The last day of each month, and the 30th, which February lacks.
        (
            &[
                "2023-12-31",
                "2024-01-31",
                "2024-02-29",
                "2024-03-31",
                "2024-04-30",
            ],
            "every 1 month",
            1,
        ),
        (
            &[
                "2025-12-30",
                "2026-01-30",
                "2026-02-28",
                "2026-03-30",
                "2026-04-30",
            ],
            "every 1 month",
            1,
        ),
        (
            &["2025-10-01", "2026-01-01", "2026-04-01", "2026-07-01"],
            "every 3 months",
            1,
        ),
        // Each of these years has 365 days.
        (
            &["2021-01-01", "2022-01-01", "2023-01-01", "2024-01-01"],
            "every 1 year",
            1,
        ),
        // 2024 is missing.
        (
            &[
                "2021-01-01",
                "2022-01-01",
                "2023-01-01",
                "2025-01-01",
                "2026-01-01",
            ],
            "every 1 year",
            2,
        ),
        (
            &["2016-02-29", "2020-02-29", "2024-02-29", "2028-02-29"],
            "every 4 years",
            1,
        ),
    ];
    for (dates, spacing, segments) in cases {
        let expected = (json!(spacing), json!("lines"), json!(segments));
        assert_eq!(spacing_of(dates), expected, "{dates:?}");
    }
}

#[test]
fn dates_about_a_month_apart_are_irregular() {
    let cases: [&[&str]; 4] = [
        &["2026-01-01", "2026-02-02", "2026-03-01", "2026-04-01"],
        // The last weekday of each month: 05-29 isn't the last day.
        &["2026-03-31", "2026-04-30", "2026-05-29", "2026-06-30"],
        &[
            "2026-01-01T06:00",
            "2026-02-01T06:00",
            "2026-03-01T06:05",
            "2026-04-01T06:00",
        ],
        // More months are missing than not.
        &["2026-01-01", "2026-02-01", "2026-06-01", "2026-12-01"],
    ];
    for dates in cases {
        let expected = (json!("irregular"), json!("steps"), json!(1));
        assert_eq!(spacing_of(dates), expected, "{dates:?}");
    }
    let (spacing, ..) = spacing_of(&["2026-01-01", "2026-01-31", "2026-03-02", "2026-04-01"]);
    assert_eq!(spacing, "every 30 days");
}

#[test]
fn irregular_times_are_drawn_as_unbroken_steps() {
    let plan = auto(
        "date,v\n2026-01-01T00:00,1\n2026-01-01T00:07,2\n2026-01-01T03:00,3\n2026-01-02T00:00,4\n",
    );
    assert_eq!(explain(&plan)["spacing"], "irregular");
    assert_eq!(explain(&plan)["drawn_as"], "steps");
    assert_eq!(explain(&plan)["lines"][0]["segments"], 1);
}

#[test]
fn points_are_sorted_by_x() {
    let plan = auto("date,v\n2026-01-03,3\n2026-01-01,1\n2026-01-02,2\n");
    let xs: Vec<f64> = full(&plan)["lines"][0]["segments"][0]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p[0].as_f64().unwrap())
        .collect();
    assert!(xs.is_sorted());
    assert_eq!(xs.len(), 3);
}

#[test]
fn points_sharing_an_x_are_dots_not_a_zigzag() {
    let plan =
        auto("date,v\n2026-01-01,1\n2026-01-02,2\n2026-01-02,5\n2026-01-03,3\n2026-01-04,4\n");
    let line = &explain(&plan)["lines"][0];
    assert_eq!(line["dots"], 2);
    assert_eq!(line["segments"], 2);
    assert_eq!(line["points"], 5);
    assert_eq!(
        plan.warnings(),
        [
            "2 rows have the same date as another in their line, such as 2026-01-02, and are \
             drawn as dots: combine them"
        ]
    );
}

#[test]
fn a_warning_about_a_repeated_x_names_a_column_that_tells_the_rows_apart() {
    let tip = |csv: &str, by: &[&str]| {
        let plan = plan_csv(csv, linechart(None, &[], by)).unwrap();
        let warning = plan.warnings().join("\n");
        let (_, tip) = warning.split_once("combine them").unwrap();
        tip.to_owned()
    };
    let ids = "at,sensor_id,v\n1,7,20\n1,9,50\n2,7,21\n2,9,51\n";
    assert_eq!(tip(ids, &[]), ", or pass --by sensor_id");
    assert_eq!(explain(&auto(ids))["drawn_as"], "dots");
    // A number that isn't named like an ID is taken for a measure, but
    // these are numbered runs, unlike the readings below.
    let runs = "at,run,v\n1,1,20\n1,2,50\n2,1,21\n2,2,51\n";
    assert_eq!(tip(runs, &[]), ", or pass --by run");
    // `--by` can't take a column `--y` has.
    let given = plan_csv(runs, linechart(None, &["run", "v"], &[])).unwrap();
    assert!(given.warnings()[0].ends_with("combine them"));
    let readings = "at,temp,humidity\n1,20,41\n1,25,50\n2,21,40\n2,26,52\n";
    assert_eq!(tip(readings, &[]), "");
    let requests = "at,request_id,v\n1,1,20\n1,2,50\n2,3,21\n2,4,51\n";
    assert_eq!(tip(requests, &[]), "");
    // It keeps the columns the rows are already split by.
    let sites = "at,site,sensor,v\n1,a,x,20\n1,a,y,50\n1,b,x,30\n2,a,x,21\n2,a,y,51\n2,b,x,31\n";
    assert_eq!(tip(sites, &["site"]), ", or pass --by site,sensor");
}

#[test]
fn rows_at_one_x_with_one_value_between_them_are_one_point() {
    let plan = auto(
        "date,temp,humidity\n2026-01-01,20,\n2026-01-01,,40\n2026-01-02,21,\n2026-01-02,,41\n",
    );
    for line in explain(&plan)["lines"].as_array().unwrap() {
        assert_eq!((&line["segments"], &line["dots"]), (&1.into(), &0.into()));
    }
    assert!(plan.warnings().is_empty());
}

#[test]
fn a_wide_table_draws_at_most_ten_columns_keeping_the_largest() {
    let names: Vec<String> = (1..=12).map(|n| format!("node {n}")).collect();
    let mut csv = format!("date,{}\n", names.join(","));
    for day in 1..=3 {
        let counts: Vec<String> = (1..=12).map(|n| (n % 12).to_string()).collect();
        csv += &format!("2026-01-0{day},{}\n", counts.join(","));
    }
    let plan = auto(&csv);
    assert_eq!(explain(&plan)["lines"].as_array().unwrap().len(), 10);
    assert_eq!(explain(&plan)["y_left_out"], "node 1, node 12");
    assert_eq!(plan.warnings(), ["left out 2 columns: node 1, node 12"]);
    assert!(plan.info().is_empty());
}

#[test]
fn measures_more_than_ten_times_apart_get_their_own_panels() {
    let panels = |csv: &str| explain(&auto(csv))["panels"].clone();
    assert_eq!(
        panels("date,a,b\n2026-01-01,1,10\n2026-01-02,2,20\n"),
        "a, b"
    );
    assert_eq!(
        panels("date,a,b\n2026-01-01,1,10\n2026-01-02,2,21\n"),
        "b | a"
    );
    assert_eq!(
        panels("date,a,b\n2026-01-01,0,10\n2026-01-02,0,21\n"),
        "a, b"
    );
}

#[test]
fn durations_far_apart_get_panels_in_their_own_units() {
    let csv = "date,db_ms,job_s\n2026-01-01,40,90\n2026-01-02,55,110\n";
    let plan = |y_max: &[Quantity]| {
        let plan = explain(&plan_csv(csv, ranged(None, &[], y_max)).unwrap());
        (plan["panels"].clone(), plan["units"].clone())
    };
    assert_eq!(
        plan(&[]),
        ("job_s | db_ms".into(), "db_ms: ms, job_s: s".into())
    );
    // The top given for durations is every one's.
    assert_eq!(
        plan(&[Quantity::Duration(60e9)]),
        ("db_ms, job_s".into(), "db_ms: s, job_s: s".into())
    );
    // A number's isn't.
    assert_eq!(plan(&[Quantity::Number(60.0)]).0, "job_s | db_ms");
}

#[test]
fn durations_and_file_sizes_get_units() {
    let json = r#"{"render-press": "table", "columns": [
        {"name": "date", "type": "datetime"},
        {"name": "took", "type": "duration"},
        {"name": "size", "type": "filesize"}
    ], "rows": [
        {"date": "2026-01-01T00:00:00+00:00", "took": 1500000000, "size": 2000000},
        {"date": "2026-01-02T00:00:00+00:00", "took": 90000000000, "size": 3500000}
    ]}"#;
    let table = input::read(json.as_bytes()).unwrap();
    let plan = charts::plan(table, &linechart(None, &[], &[]), Options::default()).unwrap();
    assert_eq!(explain(&plan)["units"], "took: s, size: MB");
    assert_eq!(explain(&plan)["panels"], "took | size");
}

#[test]
fn misspelled_columns_list_the_columns() {
    let err = plan_csv("date,v\n2026-01-01,1\n", linechart(Some("datee"), &[], &[])).unwrap_err();
    assert_eq!(
        err.to_string(),
        "render linechart: no column named 'datee'\nhelp: columns: date (datetime), v (number)"
    );
}

#[test]
fn x_and_y_must_be_plottable() {
    let csv = "date,host,v\n2026-01-01,a,1\n";
    let x = plan_csv(csv, linechart(Some("host"), &[], &[])).unwrap_err();
    assert_eq!(
        x.message,
        "--x host is a string column, not a datetime, number, percent or duration"
    );
    let y = plan_csv(csv, linechart(None, &["host"], &[])).unwrap_err();
    assert_eq!(
        y.message,
        "--y host is a string column, not a number, percent, duration, file size or bool"
    );
    let twice = plan_csv(csv, linechart(None, &["v"], &["v"])).unwrap_err();
    assert_eq!(twice.message, "'v' is given twice");
}

#[test]
fn columns_left_out_by_flags_get_no_note() {
    let plan = plan_csv(
        "date,a,b,up\n2026-01-01,1,2,true\n2026-01-02,3,4,false\n",
        linechart(None, &["a"], &[]),
    )
    .unwrap();
    assert_eq!(explain(&plan)["ignored"], "b (not needed), up (not needed)");
    assert!(plan.info().is_empty());
}

#[test]
fn bools_beside_measures_get_a_note() {
    let plan = auto("date,a,up\n2026-01-01,1,true\n2026-01-02,3,false\n");
    assert_eq!(explain(&plan)["ignored"], "up (a bool beside measures)");
    assert_eq!(plan.info(), ["ignored: up"]);
    assert!(plan.warnings().is_empty());
}

fn in_zone(zone: &str, csv: &str) -> Plan {
    let table = input::read(csv.as_bytes()).unwrap();
    let options = Options {
        zone: Zone::named(zone).unwrap(),
        ..Options::default()
    };
    charts::plan(table, &linechart(None, &[], &[]), options).unwrap()
}

/// The plan of a CSV table in America/Los_Angeles, where clocks go back an
/// hour on 2026-11-01.
fn in_los_angeles(csv: &str) -> Plan {
    in_zone("America/Los_Angeles", csv)
}

#[test]
fn a_daily_series_stays_regular_when_clocks_go_back() {
    let plan = in_los_angeles(
        "day,v\n2026-10-30T00:00:00-07:00,1\n2026-10-31T00:00:00-07:00,2\n\
         2026-11-01T00:00:00-07:00,3\n2026-11-02T00:00:00-08:00,4\n\
         2026-11-04T00:00:00-08:00,5\n",
    );
    let explain = explain(&plan);
    assert_eq!(explain["time_zone"], "America/Los_Angeles");
    assert_eq!(explain["spacing"], "every 1 day");
    assert_eq!(explain["gaps"], 1);
    assert_eq!(explain["drawn_as"], "lines");
}

#[test]
fn gaps_are_counted_where_local_days_go_back() {
    // A made-up zone whose clocks go back 36 hours, so that the first two times
    // are local midnight on 11-01 and then on 10-31.
    let plan = in_zone(
        "STD24DST-12,M3.2.0/2,M11.1.0/2",
        "t,v\n2026-10-31T12:00Z,1\n2026-11-01T00:00Z,2\n2026-11-03T00:00Z,3\n\
         2026-11-04T00:00Z,4\n",
    );
    assert_eq!(explain(&plan)["spacing"], "every 1 day");
    assert_eq!(explain(&plan)["gaps"], 0);
}

#[test]
fn a_monthly_series_is_regular_in_local_time() {
    let plan = in_los_angeles(
        "month,v\n2026-08-01T07:00:00Z,1\n2026-09-01T07:00:00Z,2\n2026-10-01T07:00:00Z,3\n\
         2026-12-01T08:00:00Z,4\n2027-01-01T08:00:00Z,5\n",
    );
    let explain = explain(&plan);
    assert_eq!(explain["spacing"], "every 1 month");
    assert_eq!(explain["gaps"], 1);
    assert_eq!(explain["lines"][0]["segments"], 2);
}

#[test]
fn local_midnights_are_labeled_as_dates() {
    let plan = in_los_angeles("day,v\n2026-11-01T00:00:00-07:00,1\n2026-11-02T00:00:00-08:00,2\n");
    assert_eq!(explain(&plan)["time_labels"], "%b %d");
}

#[test]
fn times_without_an_offset_among_ones_with_are_local() {
    let plan = in_los_angeles("time,v\n2026-11-01T00:00:00-07:00,1\n2026-11-01 03:00:00,2\n");
    let points = &full(&plan)["lines"][0]["segments"][0];
    let ms = points[1][0].as_f64().unwrap() - points[0][0].as_f64().unwrap();
    assert_eq!(ms / 3_600_000.0, 4.0);
    assert_eq!(
        plan.warnings(),
        ["time has 1 value with no offset, read as America/Los_Angeles time"]
    );
}

#[test]
fn a_series_every_36_hours_is_regular_in_local_time() {
    let plan = in_los_angeles(
        "t,v\n2026-10-28T00:00:00-07:00,1\n2026-10-29T12:00:00-07:00,2\n\
         2026-10-31T00:00:00-07:00,3\n2026-11-01T12:00:00-08:00,4\n",
    );
    assert_eq!(explain(&plan)["drawn_as"], "lines");
}

#[test]
fn explain_lists_the_options_given() {
    let request = Request::Linechart(linechart::Flags {
        options: ChartOptions {
            x_title: Some(String::new()),
            legend: Some(LegendPlace::Top),
            ..Default::default()
        },
        ..Default::default()
    });
    let plan = plan_csv("x,v\n1,2\n", request).unwrap();
    assert_eq!(
        explain(&plan)["options"],
        json!({"x_title": "", "legend": "top"})
    );
    assert_eq!(explain(&auto("x,v\n1,2\n")).get("options"), None);
}

fn ranged(y_title: Option<&str>, y_min: &[Quantity], y_max: &[Quantity]) -> Request {
    Request::Linechart(linechart::Flags {
        y_title: y_title.map(str::to_owned),
        y_min: y_min.to_vec(),
        y_max: y_max.to_vec(),
        ..Default::default()
    })
}

fn fixture_with(path: &str, request: Request) -> Plan {
    let path = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    let table = input::read(&std::fs::read(path).unwrap()).unwrap();
    charts::plan(table, &request, Options::default()).unwrap()
}

/// Runs that took 1.2 to 3.1 seconds, as the Nushell module passes them.
const TOOK: &str = r#"{"render-press": "table",
  "columns": [{"name": "run", "type": "int"}, {"name": "took", "type": "duration"}],
  "rows": [
    {"run": 1, "took": 1200000000}, {"run": 2, "took": 2500000000},
    {"run": 3, "took": 1800000000}, {"run": 4, "took": 3100000000},
    {"run": 5, "took": 2200000000}
  ]}"#;

/// Latencies of a cache, as the Nushell module passes them.
const LATENCY: &str = r#"{"render-press": "table",
  "columns": [{"name": "at", "type": "datetime"}, {"name": "latency", "type": "duration"}],
  "rows": [
    {"at": "2026-01-01T00:00:00Z", "latency": 120000},
    {"at": "2026-01-01T00:01:00Z", "latency": 345500},
    {"at": "2026-01-01T00:02:00Z", "latency": 80000}
  ]}"#;

#[test]
fn short_durations_are_in_microseconds() {
    let plan = auto(LATENCY);
    insta::assert_json_snapshot!(json!({
        "explain": plan.explain(),
        "points": full(&plan)["lines"][0]["segments"],
    }));
}

#[test]
fn a_number_y_max_puts_every_number_in_one_panel() {
    let users = "synthetic/daily-users.csv";
    let panels = |request| explain(&fixture_with(users, request))["panels"].clone();
    assert_eq!(panels(ranged(None, &[], &[])), "active_users | release");
    let top = ranged(None, &[], &[Quantity::Number(20_000.0)]);
    assert_eq!(panels(top), "release, active_users");
    // Each panel's top still comes from its data.
    let bottom = ranged(None, &[Quantity::Number(100.0)], &[]);
    assert_eq!(panels(bottom), "active_users | release");
}

#[test]
fn a_durations_unit_comes_from_its_axis_range() {
    let units = |request| explain(&plan_csv(TOOK, request).unwrap())["units"].clone();
    assert_eq!(units(ranged(None, &[], &[])), "took: s");
    let short = ranged(None, &[], &[Quantity::Duration(900e6)]);
    assert_eq!(units(short), "took: ms");
    let long = ranged(None, &[], &[Quantity::Duration(300e9)]);
    assert_eq!(units(long), "took: min");
}

#[test]
fn points_past_the_range_are_counted_in_the_axis_unit() {
    let request = ranged(
        None,
        &[Quantity::Duration(1.5e9)],
        &[Quantity::Duration(2e9)],
    );
    let plan = plan_csv(TOOK, request).unwrap();
    assert_eq!(
        plan.info(),
        ["1 point of took below 1.5 s", "3 points of took above 2 s"]
    );
    assert_eq!(plan.warnings(), [] as [String; 0]);
    // An end between round values is rounded.
    let request = ranged(None, &[Quantity::Duration(1.23456e9)], &[]);
    let plan = plan_csv(TOOK, request).unwrap();
    assert_eq!(plan.info(), ["1 point of took below 1.235 s"]);
    // Measures sharing a panel write an end alike, from all its points:
    // 1.235 s would put b's point at 1.2347 s below it.
    let both = r#"{"render-press": "table",
      "columns": [{"name": "run", "type": "int"},
        {"name": "a", "type": "duration"}, {"name": "b", "type": "duration"}],
      "rows": [{"run": 1, "a": 1000000000, "b": 1000000000},
        {"run": 2, "a": 2000000000, "b": 1234700000}]}"#;
    let request = ranged(None, &[Quantity::Duration(1.23456e9)], &[]);
    let plan = plan_csv(both, request).unwrap();
    assert_eq!(
        plan.info(),
        ["1 point of a below 1.2346 s", "1 point of b below 1.2346 s"]
    );
}

#[test]
fn explain_lists_the_y_options_given() {
    let request = ranged(
        Some("Load"),
        &[Quantity::Number(0.0), Quantity::Duration(1.5e9)],
        &[Quantity::Number(30.0), Quantity::Filesize(5e6)],
    );
    let plan = plan_csv(TOOK, request).unwrap();
    assert_eq!(
        explain(&plan)["options"],
        json!({"y_title": "Load", "y_min": "0, 1.5 s", "y_max": "30, 5 MB"})
    );
    // Neither numbers nor file sizes are drawn, but a bare 0 never warns.
    assert_eq!(
        plan.warnings(),
        [
            "--y-max 30 matches no panel; took is in seconds, so try --y-max 30s",
            "--y-max 5 MB matches no panel: the chart has no file sizes"
        ]
    );
}

#[test]
fn a_number_range_with_no_numbers_suggests_the_unit_it_may_be_in() {
    let max = |csv: &str, max: &[Quantity]| {
        let plan = plan_csv(csv, ranged(None, &[], max)).unwrap();
        (plan.warnings(), plan.info())
    };
    let none: [String; 0] = [];
    let number = Quantity::Number(2000.0);
    let took = "run,took_ms\n1,1200\n2,3100\n";
    let (warnings, info) = max(took, &[number]);
    assert_eq!(
        warnings,
        ["--y-max 2000 matches no panel; took_ms is in milliseconds, so try --y-max 2000ms"]
    );
    assert_eq!(info, none);
    // The value it suggests does what was meant.
    let meant = Quantity::parse("2000ms").unwrap();
    let (warnings, info) = max(took, &[meant]);
    assert_eq!(warnings, none);
    assert_eq!(info, ["1 point of took_ms above 2 s"]);
    // A bare 0 sets the durations' panel.
    let (warnings, info) = max("run,below_ms\n1,-5\n2,-3\n", &[Quantity::Number(0.0)]);
    assert_eq!((warnings.len(), info.len()), (0, 0));

    // Only a measure without a value of its own may be meant.
    let (warnings, _) = max(
        "run,took_ms,size_mb\n1,1200,5\n2,3100,7\n",
        &[number, meant],
    );
    assert_eq!(
        warnings,
        ["--y-max 2000 matches no panel; size_mb is in MB, so try --y-max 2000MB"]
    );
    let (warnings, _) = max(took, &[number, meant]);
    assert_eq!(
        warnings,
        ["--y-max 2000 matches no panel: the chart has no numbers"]
    );
    // A percent read from text has no unit in its name, but takes one.
    let (warnings, _) = max("run,usage\n1,45%\n2,50%\n", &[Quantity::Number(100.0)]);
    assert_eq!(
        warnings,
        ["--y-max 100 matches no panel; usage is in percent, so try --y-max 100%"]
    );
}

#[test]
fn a_number_range_beside_numbers_hints_at_the_unit_in_a_name() {
    let csv = "run,took_ms,users\n1,1200,5\n2,3100,7\n";
    let notes = |min: &[Quantity], max: &[Quantity]| {
        let plan = plan_csv(csv, ranged(None, min, max)).unwrap();
        assert_eq!(plan.warnings(), [] as [String; 0]);
        plan.info()
    };
    let number = Quantity::Number(2000.0);
    assert_eq!(
        notes(&[], &[number]),
        [
            "--y-max 2000 is for the numbers; took_ms is in milliseconds, so for it, add \
             --y-max 2000ms"
        ]
    );
    let none: [String; 0] = [];
    assert_eq!(notes(&[], &[number, Quantity::Duration(5e9)]), none);
    assert_eq!(notes(&[Quantity::Number(0.0)], &[]), none);
}

fn logs(by: &[&str], y_log: bool, x_log: bool) -> Request {
    Request::Linechart(linechart::Flags {
        x: x_log.then(|| "x".to_owned()),
        by: by.iter().map(|s| s.to_string()).collect(),
        y_log,
        x_log,
        ..Default::default()
    })
}

#[test]
fn a_log_scale_leaves_out_values_at_or_below_0_before_picking_lines() {
    // 11 series, one more than fit. Its negative value ranks them in the
    // order first seen, but a log scale leaves it out first, so they're
    // ranked by total, and neg is left out.
    let mut csv = String::from("t,host,v\n1,neg,-5\n");
    for i in 1..=10 {
        csv.push_str(&format!("1,h{i},{i}\n"));
    }
    let plain = plan_csv(&csv, logs(&["host"], false, false)).unwrap();
    assert_eq!(explain(&plain)["left_out"], "h10");
    let log = plan_csv(&csv, logs(&["host"], true, false)).unwrap();
    assert_eq!(explain(&log)["left_out"], "neg");
    // Only the points left out of the lines drawn are counted.
    assert_eq!(log.warnings(), ["left out 1 line: neg"]);
    csv.push_str("2,h10,0\n3,h10,-1\n");
    let log = plan_csv(&csv, logs(&["host"], true, false)).unwrap();
    assert_eq!(
        log.warnings(),
        [
            "left out 1 line: neg",
            "left out 2 points of v at or below 0, which a log scale can't show"
        ]
    );
}

#[test]
fn a_log_scale_puts_numbers_in_one_panel_and_keeps_one_with_no_points() {
    let csv = "t,big,small,none,up\n1,1000,0.5,0,true\n2,2000,-1,-3,false\n";
    let request = Request::Linechart(linechart::Flags {
        y: ["big", "small", "none", "up"].map(str::to_owned).to_vec(),
        y_log: true,
        ..Default::default()
    });
    let plan = plan_csv(csv, request).unwrap();
    assert_eq!(explain(&plan)["panels"], "big, small, none | up");
    assert_eq!(
        plan.warnings(),
        ["left out 3 points at or below 0, which a log scale can't show: 1 of small, 2 of none"]
    );
    // Durations stay in nanoseconds, each tick getting its own unit.
    let plan = plan_csv(TOOK, logs(&[], true, false)).unwrap();
    assert_eq!(explain(&plan)["units"], "took: ns");
}

#[test]
fn a_y_log_scale_with_nothing_above_0_fails() {
    let fails = |csv: &str| plan_csv(csv, logs(&[], true, false)).unwrap_err().message;
    assert_eq!(
        fails("t,a\n1,0\n2,-1\n"),
        "--y-log leaves nothing to draw: no value of a is above 0"
    );
    assert_eq!(
        fails("t,a,b,c\n1,0,-1,0\n2,,0,-2\n"),
        "--y-log leaves nothing to draw: no value of a, b or c is above 0"
    );
    // A value above 0 in a row with no x has nothing to draw it at.
    assert_eq!(
        fails("t,a\n,5\n1,0\n2,-1\n"),
        "--y-log leaves nothing to draw: the rows with a value of a above 0 have no t"
    );
    // With both scales log, the one that left the last points out is named.
    let both = |csv: &str| plan_csv(csv, logs(&[], true, true)).unwrap_err().message;
    assert_eq!(
        both("x,a\n1,0\n2,-1\n"),
        "--y-log leaves nothing to draw: no value of a is above 0"
    );
    assert_eq!(
        both("x,a\n0,5\n1,-1\n"),
        "--y-log leaves nothing to draw: no row with x above 0 has a value of a above 0"
    );
    // A bool's panel isn't a log scale, so it still has something to draw.
    let request = Request::Linechart(linechart::Flags {
        y: ["a", "up"].map(str::to_owned).to_vec(),
        y_log: true,
        ..Default::default()
    });
    assert!(plan_csv("t,a,up\n1,0,true\n", request).is_ok());
}

#[test]
fn a_chart_with_no_row_to_draw_fails() {
    // Its only value is in a row with no x, so there's nothing to draw it
    // at, with or without a log scale.
    let csv = "t,v\n2026-12-15,\n2026-12-16,\n,5\n";
    for request in [linechart(None, &[], &[]), logs(&[], true, false)] {
        assert_eq!(
            plan_csv(csv, request).unwrap_err().message,
            "nothing to draw: the rows with a value of v have no t"
        );
    }
}

#[test]
fn an_x_log_scale_needs_numbers_or_durations_above_0() {
    let fails = |csv: &str, x: Option<&str>| {
        let request = Request::Linechart(linechart::Flags {
            x: x.map(str::to_owned),
            x_log: true,
            ..Default::default()
        });
        plan_csv(csv, request).unwrap_err().message
    };
    assert_eq!(
        fails("v\n1\n2\n", None),
        "--x-log needs an x of numbers or durations, not the row number; name one with --x"
    );
    assert_eq!(
        fails("t,v\n2026-01-01T00:00:00Z,1\n", None),
        "--x-log needs an x of numbers or durations, but t is a datetime column"
    );
    assert_eq!(
        fails("x,v\n0,1\n-2,2\n", Some("x")),
        "--x-log leaves nothing to draw: no x is above 0"
    );
    // Rows left out are counted apart from those with no x.
    let plan = plan_csv("x,v\n0,1\n,2\n1,3\n10,4\n", logs(&[], false, true)).unwrap();
    assert_eq!(
        plan.warnings(),
        [
            "left out 1 row with no x",
            "left out 1 row with x at or below 0, which a log scale can't show"
        ]
    );
    assert_eq!(explain(&plan)["options"], json!({"x_log": true}));

    // It needs a point left, not only an x.
    assert_eq!(
        fails("x,v\n0,10\n1,\n", Some("x")),
        "--x-log leaves nothing to draw: no row with x above 0 has a value"
    );
}

#[test]
fn what_a_log_scale_leaves_out_doesnt_rank_lines() {
    // A row left out for its x takes its measures with it: a has no point
    // left, so it'"'"'s the one of 11 measures left out.
    let csv = "x,a,b,c,d,e,f,g,h,i,j,k\n0,100,0,0,0,0,0,0,0,0,0,0\n1,0,1,1,1,1,1,1,1,1,1,1\n";
    let plan = plan_csv(csv, logs(&[], true, true)).unwrap();
    assert_eq!(explain(&plan)["y_left_out"], "a");
    // Series with no points left go after those with some, even when
    // they'"'"'re ranked in the order first seen.
    let request = Request::Linechart(linechart::Flags {
        y: ["a", "b", "c", "d", "e", "f"].map(str::to_owned).to_vec(),
        by: vec!["g".to_owned()],
        y_log: true,
        ..Default::default()
    });
    let plan = plan_csv("g,a,b,c,d,e,f\nA,0,0,0,0,0,0\nB,1.5,1,1,1,1,1\n", request).unwrap();
    assert_eq!(explain(&plan)["left_out"], "A");
}

#[test]
fn rows_with_no_x_dont_rank_lines() {
    let flags = |x_log| {
        Request::Linechart(linechart::Flags {
            x: Some("x".to_owned()),
            x_log,
            ..Default::default()
        })
    };
    // Only k has a value in a row with an x, so it's kept and the last of
    // the empty ones is left out.
    let csv = "x,a,b,c,d,e,f,g,h,i,j,k\n,1,1,1,1,1,1,1,1,1,1,\n1,,,,,,,,,,,1\n";
    for x_log in [false, true] {
        let plan = plan_csv(csv, flags(x_log)).unwrap();
        assert_eq!(explain(&plan)["y_left_out"], "j", "x_log: {x_log}");
    }
    // A decimal in a row left out doesn't stop the rest adding up, so
    // measures are ranked by total.
    let csv = "x,a,b,c,d,e,f,g,h,i,j,k\n0,0.5,0,0,0,0,0,0,0,0,0,0\n1,1,2,3,4,5,6,7,8,9,10,11\n";
    let plan = plan_csv(csv, flags(true)).unwrap();
    assert_eq!(explain(&plan)["y_left_out"], "a");
}
