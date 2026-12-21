//! A chart's `--title`, across the top of the image above the legend, in
//! text a size up from labels.

use super::layout::{EDGE, Label};
use crate::kit::color::Rgb;
use crate::kit::scene::{Anchor, Canvas};

const FONT: f64 = 14.0;
/// The height of its line.
const ROW: f64 = 20.0;
const PAD: f64 = 8.0;

pub(crate) struct Title {
    label: Option<Label>,
    /// The height it takes at the top of the image: none without a title.
    pub(crate) height: f64,
}

impl Title {
    /// `text` for a chart `width` wide, left-aligned as panel titles are,
    /// and shortened to fit.
    pub(crate) fn new(text: Option<&str>, width: f64) -> Title {
        let label = text.map(|text| {
            Label::within(
                text,
                (PAD, PAD / 2.0 + ROW / 2.0),
                Anchor::Left,
                FONT,
                width - PAD - EDGE,
                width - 2.0 * PAD,
            )
        });
        let height = if label.is_some() { ROW } else { 0.0 };
        Title { label, height }
    }

    pub(crate) fn paint(&self, c: &mut Canvas, color: Rgb) {
        if let Some(label) = &self.label {
            label.paint(c, color);
        }
    }
}
