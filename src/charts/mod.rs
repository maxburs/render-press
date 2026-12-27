//! The charts, each with its flags, the planning only it does, and its
//! drawing, and the list of them that the program and the tests use.
//!
//! Each chart's flags implement [`Chart`]: they plan a chart from a typed
//! table, and the plan draws it. The [`charts!`] list below names each chart
//! once, and makes the enums that hold any of them.

pub mod barchart;
pub mod common;
pub mod flamechart;
pub mod linechart;
pub mod timeline;

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::ops::{Deref, DerefMut};

use crate::draw::Style;
use crate::kit::scene::{Compression, Scene};
use crate::kit::table::Table;
use crate::plan::types::{self, TypedTable};
use crate::plan::{Error, Options};
pub use common::{ChartOptions, Common, LegendPlace};

/// Warnings that depend on drawing a plan at a particular size.
#[derive(Debug, Default)]
pub struct DrawWarnings {
    pub(crate) messages: Vec<String>,
    pub(crate) categories_left_out: usize,
}

impl Deref for DrawWarnings {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.messages
    }
}

impl DerefMut for DrawWarnings {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.messages
    }
}

/// A chart, implemented by its flags.
pub(crate) trait Chart: clap::Args + Default {
    /// What it draws from: no pixels or colors, and it round-trips through
    /// JSON.
    type Plan: Serialize + DeserializeOwned + Report;

    fn plan(&self, table: TypedTable) -> Result<Self::Plan, Error>;
    /// The chart as a scene of shapes.
    fn draw(plan: &Self::Plan, warnings: &[String], style: &Style) -> Scene;
    fn draw_with_warnings(
        plan: &Self::Plan,
        warnings: &[String],
        style: &Style,
    ) -> (Scene, DrawWarnings) {
        (Self::draw(plan, warnings, style), DrawWarnings::default())
    }
}

/// What a plan says about itself.
pub(crate) trait Report {
    /// What was drawn, in one line: `x=date, y=active_users, by=platform,
    /// 355 rows`.
    fn summary(&self) -> String;
    /// Where the chart differs from the data, or the data doesn't add up:
    /// rows or lines left out, spans moved, values lumped together. They're
    /// drawn under the chart and printed on stderr.
    fn warnings(&self) -> Vec<String>;
    /// Everything else worth knowing, such as the columns ignored, printed
    /// with `--verbose`.
    fn info(&self) -> Vec<String>;
    /// The plan without its data, as `--explain` prints it.
    fn explain(&self) -> serde_json::Value;
    /// The options every chart takes, as given.
    fn options(&self) -> &ChartOptions;
    /// The options given, as `--explain` lists them.
    fn explain_options(&self) -> serde_json::Map<String, serde_json::Value> {
        self.options().explain()
    }
}

/// Makes, from a list of `"name" => Variant(Flags, Plan)`:
///
/// - `Request`, an enum with a variant holding each chart's flags;
/// - `Command`, the subcommands: a variant for each chart, named `name`,
///   with its flags followed by the [`Common`] ones;
/// - `Plan`, an enum with a variant holding each chart's plan, tagged
///   `"chart": "name"` in JSON;
/// - `plan()`, which plans the chart a `Request` asks for.
///
/// The names are literals because serde's `rename` won't take a constant.
macro_rules! charts {
    ($($name:literal => $chart:ident($flags:ty, $plan:ty),)*) => {
        /// The chart to draw, with any columns the user named.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Request {
            $($chart($flags),)*
        }

        impl Request {
            pub fn chart(&self) -> &'static str {
                match self {
                    $(Request::$chart(_) => $name,)*
                }
            }
        }

        /// A subcommand for each chart.
        #[derive(clap::Subcommand)]
        pub enum Command {
            $(
                #[command(name = $name)]
                $chart {
                    #[command(flatten)]
                    flags: $flags,
                    #[command(flatten)]
                    common: Common,
                },
            )*
        }

        impl Command {
            /// The chart's flags, and the flags every chart shares.
            pub fn split(self) -> (Request, Common) {
                match self {
                    $(Command::$chart { flags, common } => (Request::$chart(flags), common),)*
                }
            }
        }

        /// A chart's plan: every choice that depends on the data.
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[serde(tag = "chart")]
        #[expect(clippy::large_enum_variant, reason = "render holds one chart plan, not a collection of plans")]
        pub enum Plan {
            $(
                #[serde(rename = $name)]
                $chart($plan),
            )*
        }

        impl Plan {
            pub fn chart(&self) -> &'static str {
                match self {
                    $(Plan::$chart(_) => $name,)*
                }
            }

            fn report(&self) -> &dyn Report {
                match self {
                    $(Plan::$chart(plan) => plan,)*
                }
            }

            /// The chart as a scene of shapes, in CSS pixels.
            pub fn scene(&self, style: &Style) -> Scene {
                self.scene_with_warnings(style).0
            }

            /// The scene and warnings that depend on the layout, not the table.
            pub fn scene_with_warnings(&self, style: &Style) -> (Scene, DrawWarnings) {
                let warnings = self.warnings();
                match self {
                    $(Plan::$chart(plan) => <$flags as Chart>::draw_with_warnings(plan, &warnings, style),)*
                }
            }

            /// Plan warnings combined with those caused by this draw's layout.
            pub fn warnings_for_draw(&self, layout: &DrawWarnings) -> Vec<String> {
                let plan = self.warnings();
                match self {
                    Plan::Barchart(chart) | Plan::Columnchart(chart) => {
                        chart.warnings_for_draw(&plan, layout)
                    }
                    _ => plan
                        .into_iter()
                        .chain(layout.messages.iter().cloned())
                        .collect(),
                }
            }

            /// Warnings a saved plan has not already reported.
            pub fn warnings_for_redraw(&self, layout: &DrawWarnings) -> Vec<String> {
                let plan = self.warnings();
                self.warnings_for_draw(layout)
                    .into_iter()
                    .filter(|warning| !plan.contains(warning))
                    .collect()
            }
        }

        /// Plans the chart `request` asks for: checks the table has rows,
        /// finds its columns' types, then picks the chart's columns.
        pub fn plan(table: Table, request: &Request, options: Options) -> Result<Plan, Error> {
            if table.rows == 0 {
                return Err(Error {
                    chart: request.chart(),
                    message: "nothing to draw: the table has no rows".into(),
                    help: None,
                });
            }
            let table = types::type_table(table, request.chart(), &options)?;
            match request {
                $(Request::$chart(flags) => Chart::plan(flags, table).map(Plan::$chart),)*
            }
        }
    };
}

charts! {
    "linechart" => Linechart(linechart::Flags, linechart::LinePlan),
    "timeline" => Timeline(timeline::Flags, timeline::TimelinePlan),
    "flamechart" => Flamechart(flamechart::Flags, flamechart::FlamePlan),
    "barchart" => Barchart(barchart::BarFlags, barchart::BarPlan),
    "columnchart" => Columnchart(barchart::ColumnFlags, barchart::BarPlan),
}

impl Plan {
    /// What was drawn, in one line: `x=date, y=active_users, by=platform, 355 rows`.
    pub fn summary(&self) -> String {
        self.report().summary()
    }

    /// The chart's `--title`, if it has one.
    pub fn title(&self) -> Option<&str> {
        self.report().options().title()
    }

    /// Where the chart differs from the data, or the data doesn't add up:
    /// rows or lines left out, spans moved, values lumped together. They're
    /// drawn under the chart and printed on stderr.
    pub fn warnings(&self) -> Vec<String> {
        self.report().warnings()
    }

    /// Everything else worth knowing, such as the columns ignored, printed
    /// with `--verbose`.
    pub fn info(&self) -> Vec<String> {
        self.report().info()
    }

    /// The plan without its data, as `--explain` prints it, with its
    /// warnings and info.
    pub fn explain(&self) -> serde_json::Value {
        let mut out = self.report().explain();
        let options = self.report().explain_options();
        if !options.is_empty() {
            out["options"] = options.into();
        }
        out["warnings"] = self.warnings().into();
        out["info"] = self.info().into();
        out
    }

    /// The chart as SVG.
    pub fn svg(&self, style: &Style) -> String {
        self.scene(style).svg()
    }

    /// The chart as PNG bytes, drawn at twice the style's size.
    pub fn png(&self, style: &Style, compression: Compression) -> Vec<u8> {
        self.scene(style).png(compression)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each chart's subcommand has the name its plans are tagged with in
    /// JSON, so the Nushell module and `render draw` agree on it.
    #[test]
    fn subcommands_match_json_tags() {
        use clap::Subcommand;
        let command = Command::augment_subcommands(clap::Command::new("render"));
        let names: Vec<&str> = command.get_subcommands().map(|c| c.get_name()).collect();
        assert_eq!(
            names,
            [
                "linechart",
                "timeline",
                "flamechart",
                "barchart",
                "columnchart"
            ]
        );
        for name in names {
            let err = serde_json::from_value::<Plan>(serde_json::json!({ "chart": name }))
                .unwrap_err()
                .to_string();
            assert!(err.starts_with("missing field"), "{name}: {err}");
        }
    }

    /// Every text drawn fits in the image and clear of the others, however
    /// narrow it is and however long the names, titles and numbers it shows.
    #[test]
    fn no_text_is_cut_off_or_overlaps() {
        use crate::draw::layout::Label;
        use crate::draw::{Height, Theme};

        let long = "the_platform_that_each_user_was_using_when_they_first_signed_in";
        let lines = |by: &[&str]| {
            Request::Linechart(linechart::Flags {
                by: by.iter().map(|b| (*b).to_owned()).collect(),
                ..Default::default()
            })
        };
        let spans = Request::Timeline(timeline::Flags {
            by: vec![format!("{long}_lane")],
            color: Some(long.to_owned()),
            ..Default::default()
        });
        let flames = Request::Flamechart(flamechart::Flags::default());
        let bars = Request::Barchart(barchart::BarFlags::default());
        let columns = Request::Columnchart(barchart::ColumnFlags::default());
        let sales = format!(
            "{long},result,{long}_count,{long}_ms\n\
             {long},succeeded,1e60,2000\n{long},failed,-1e60,3000\n\
             shorter,succeeded,12,100000\nshorter,failed,3,200000\n"
        );
        let dates = jiff::civil::date(2026, 1, 1)
            .series(jiff::Span::new().days(1))
            .take(100)
            .map(|day| format!("{day},12\n"))
            .collect::<String>();
        let cases = [
            (
                format!(
                    "time,users,{long}\n2026-01-01,5,{long}\n2026-01-02,7,{long}\n2026-01-01,3,ios\n2026-01-02,4,ios\n"
                ),
                lines(&[long]),
            ),
            (
                format!("{long}_x,{long}_a,{long}_b\n1,12,1000\n2,15,2000\n3,11,1500\n"),
                lines(&[]),
            ),
            (
                "step,value\n1,1e60\n2,3e60\n3,2.5e60\n".to_owned(),
                lines(&[]),
            ),
            ("step,value\n1,-3e300\n2,2e300\n".to_owned(), lines(&[])),
            (
                "step,value\n1,123456789012345\n2,323456789012345\n".to_owned(),
                lines(&[]),
            ),
            ("step,value\n1,-1.5e-7\n2,3e-7\n".to_owned(), lines(&[])),
            // Only one time to put labels around.
            (
                "time,value\n2026-01-01T10:00:00Z,5\n".to_owned(),
                lines(&[]),
            ),
            (
                format!(
                    "{long}_lane,{long}_start,{long}_end,{long}\n\
                     {long},2026-03-02T10:00:00Z,2026-03-02T10:20:00Z,{long}\n\
                     build,2026-03-02T10:25:00Z,2026-03-02T10:40:00Z,failed\n"
                ),
                spans,
            ),
            (
                format!(
                    "stack,start,end\n\
                     main;{long},2026-01-01T00:00:00Z,2026-01-01T00:00:07Z\n\
                     main;run,2026-01-01T00:00:07Z,2026-01-01T00:00:24Z\n"
                ),
                flames,
            ),
            (sales.clone(), bars),
            (sales, columns.clone()),
            (format!("date,count\n{dates}"), columns),
        ];
        let titled = |request: &Request| {
            let options = ChartOptions {
                title: Some(format!("{long} over time, every day")),
                x_title: Some(format!("{long}_x")),
                legend: Some(LegendPlace::Top),
            };
            let mut request = request.clone();
            match &mut request {
                Request::Linechart(flags) => flags.options = options,
                Request::Timeline(flags) => flags.options = options,
                Request::Flamechart(flags) => flags.options = options,
                Request::Barchart(flags) => flags.fields.options = options,
                Request::Columnchart(flags) => flags.fields.options = options,
            }
            request
        };
        // A line chart's y title, and its log scales' labels.
        let logged = |request: &Request, x_log: bool| {
            let mut request = titled(request);
            if let Request::Linechart(flags) = &mut request {
                flags.y_title = Some(format!("{long} per day"));
                flags.y_log = true;
                flags.x_log = x_log;
            }
            request
        };
        let cases = cases.iter().flat_map(|(data, request)| {
            [
                (data, request.clone()),
                (data, titled(request)),
                (data, logged(request, false)),
                (data, logged(request, true)),
            ]
        });
        for (data, request) in cases {
            let table = crate::input::read(data.as_bytes()).unwrap();
            let plan = match plan(table, &request, Options::default()) {
                Ok(plan) => plan,
                // Most of these xs are datetimes or row numbers.
                Err(e) if e.message.starts_with("--x-log needs an x") => continue,
                Err(e) => panic!("{}", e.message),
            };
            for width in [240, 320, 400, 600, 800, 1200, 1600] {
                let style = Style {
                    theme: Theme::Light,
                    width,
                    height: Height::Auto,
                };
                let scene = plan.scene(&style);
                let labels = Label::drawn(&scene);
                for (i, label) in labels.iter().enumerate() {
                    let (text, b) = (&label.text, label.bounds());
                    let inside = b.left >= 0.0
                        && b.top >= 0.0
                        && b.right <= scene.width
                        && b.bottom <= scene.height;
                    assert!(inside, "{text:?} is cut off at width {width}: {b:?}");
                    for other in &labels[..i] {
                        assert!(
                            !b.overlaps(&other.bounds()),
                            "{text:?} overlaps {:?} at width {width}: {b:?}",
                            other.text
                        );
                    }
                }
            }
        }
    }
}
