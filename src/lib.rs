//! render-press: charts from tables, drawn inline in the terminal.
//!
//! A table goes through these modules: [`input`] reads it, [`charts`] picks
//! the chart's columns and prepares its data as a plan, then lays the plan
//! out and paints it as a scene of shapes. [`kit::scene`] writes the scene
//! as an SVG or draws it as a PNG, which [`kit::terminal`] shows inline.
//!
//! - [`charts`] has the list of charts, and a folder for each with its
//!   flags, the planning only it does, and its drawing.
//! - [`plan`] and [`draw`] hold the planning and drawing more than one chart
//!   uses. A plan holds no pixels or colors, so planning never uses drawing.
//! - [`kit`] is code that isn't specific to render-press, such as reading
//!   CSV and JSON, the terminal's image protocols, and the scene of shapes
//!   with its SVG writer and embedded font. It uses nothing else in the
//!   crate.
//!
//! The program, in `main.rs` and `run.rs`, parses the flags, reads the input,
//! and prints, writes or draws the chart.
//!
//! `docs/architecture.md` has a diagram of how a table becomes a chart.

pub mod charts;
pub mod draw;
pub mod input;
pub mod kit;
pub mod plan;
