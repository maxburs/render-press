//! The charts, each with its flags, the planning only it does, and its
//! drawing, and the list of them that the program and the tests use.
//!
//! Each chart's flags implement [`Chart`]: they plan a chart from a typed
//! table, and the plan draws it. The [`charts!`] list below names each chart
//! once, and makes the enums that hold any of them.

pub mod common;
pub mod flamechart;
pub mod linechart;
pub mod timeline;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::draw::Style;
use crate::kit::scene::{Compression, Scene};
use crate::kit::table::Table;
use crate::plan::typed::{self, TypedTable};
use crate::plan::{Error, Options};
pub use common::Common;

/// A chart, implemented by its flags.
pub(crate) trait Chart: clap::Args + Default {
    /// What it draws from: no pixels or colors, and it round-trips through
    /// JSON.
    type Plan: Serialize + DeserializeOwned + Report;

    fn plan(&self, table: TypedTable) -> Result<Self::Plan, Error>;
    /// The chart as a scene of shapes.
    fn draw(plan: &Self::Plan, warnings: &[String], style: &Style) -> Scene;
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
                let warnings = self.warnings();
                match self {
                    $(Plan::$chart(plan) => <$flags as Chart>::draw(plan, &warnings, style),)*
                }
            }
        }

        /// Plans the chart `request` asks for: checks the table has rows,
        /// detects its columns' types, then picks the chart's columns.
        pub fn plan(table: Table, request: &Request, options: Options) -> Result<Plan, Error> {
            if table.rows == 0 {
                return Err(Error {
                    chart: request.chart(),
                    message: "nothing to draw: the table has no rows".into(),
                    help: None,
                });
            }
            let table = typed::detect_table(table, &options);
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
}

impl Plan {
    /// What was drawn, in one line: `x=date, y=active_users, by=platform, 355 rows`.
    pub fn summary(&self) -> String {
        self.report().summary()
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
        assert_eq!(names, ["linechart", "timeline", "flamechart"]);
        for name in names {
            let err = serde_json::from_value::<Plan>(serde_json::json!({ "chart": name }))
                .unwrap_err()
                .to_string();
            assert!(err.starts_with("missing field"), "{name}: {err}");
        }
    }
}
