//! render-press: charts from tables, drawn inline in the terminal.
//!
//! A table goes through four modules: [`input`] reads it, [`plan`] picks the
//! columns and prepares the data, [`draw`] makes an SVG or PNG, and
//! [`terminal`] shows the PNG inline.

mod charts;
pub mod draw;
pub mod input;
pub mod kit;
pub mod plan;
