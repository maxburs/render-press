//! What a chart's layout is made of: the areas it plots in, and its texts,
//! each shortened to the room it has and placed before anything is painted.

use crate::kit::color::Rgb;
use crate::kit::scene::font;
use crate::kit::scene::{Anchor, Canvas};

/// The widest the labels beside a plot may be, as a share of the width.
pub(crate) const LABEL_SHARE: f64 = 0.3;

/// How far inside the image a text must end to be whole: a glyph's ink can
/// reach a little past its advance, which is all a text's width counts.
pub(crate) const EDGE: f64 = 2.0;

/// A rectangle in CSS pixels, such as the area a chart plots its data in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Area {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
}

#[cfg(test)]
impl Area {
    /// Whether the two overlap by more than a pixel each way, as a font's
    /// lines can by less without touching.
    pub(crate) fn overlaps(&self, other: &Area) -> bool {
        self.right.min(other.right) - self.left.max(other.left) > 1.0
            && self.bottom.min(other.bottom) - self.top.max(other.top) > 1.0
    }
}

/// A line of text, placed: shortened with `…` to the room it had, with its
/// anchor at `at`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Label {
    pub(crate) text: String,
    pub(crate) at: (f64, f64),
    pub(crate) anchor: Anchor,
    pub(crate) size: f64,
    /// How wide the text is, once shortened.
    pub(crate) width: f64,
}

impl Label {
    /// The texts drawn in a scene, as they were placed.
    #[cfg(test)]
    pub(crate) fn drawn(scene: &crate::kit::scene::Scene) -> Vec<Label> {
        use crate::kit::scene::Shape;
        let label = |shape: &Shape| match shape {
            Shape::Text {
                text,
                at,
                anchor,
                size,
                ..
            } => Some(Label::new(text, *at, *anchor, *size, f64::INFINITY)),
            _ => None,
        };
        scene.shapes.iter().filter_map(label).collect()
    }

    /// `text` at `size`, shortened to at most `room` wide, with its
    /// `anchor` at `at`.
    pub(crate) fn new(text: &str, at: (f64, f64), anchor: Anchor, size: f64, room: f64) -> Label {
        Label::within(text, at, anchor, size, room, room)
    }

    /// Like [`Label::new`], but whole if it's at most `fits` wide, such as
    /// to the image's edge, and else shortened to `room`, which can leave a
    /// margin. Texts that fitted before stay as they were.
    pub(crate) fn within(
        text: &str,
        at: (f64, f64),
        anchor: Anchor,
        size: f64,
        fits: f64,
        room: f64,
    ) -> Label {
        let mut width = font::width(text, size);
        let text = if width <= fits {
            text.to_owned()
        } else {
            let short = shorten(text, room, size);
            width = font::width(&short, size);
            short
        };
        Label {
            text,
            at,
            anchor,
            size,
            width,
        }
    }

    /// About where the text's glyphs go: as wide as it measures, and a line
    /// of its size high, centered on its anchor or hung from it.
    pub(crate) fn bounds(&self) -> Area {
        let (x, y) = self.at;
        let (left, top) = match self.anchor {
            Anchor::Left => (x, y - self.size / 2.0),
            Anchor::Right => (x - self.width, y - self.size / 2.0),
            Anchor::Top => (x - self.width / 2.0, y),
        };
        Area {
            left,
            top,
            right: left + self.width,
            bottom: top + self.size,
        }
    }

    /// Whether it's inside an image `width` wide, by [`EDGE`] or more.
    pub(crate) fn inside(&self, width: f64) -> bool {
        let Area { left, right, .. } = self.bounds();
        left >= EDGE && right <= width - EDGE
    }

    pub(crate) fn paint(&self, c: &mut Canvas, color: Rgb) {
        c.text(&self.text, self.at, self.anchor, self.size, color);
    }
}

/// `text`, too wide for `room`, with its middle left out for `…`, so both
/// ends of names like `binary_sensor.problem_1` stay.
fn shorten(text: &str, room: f64, size: f64) -> String {
    let chars: Vec<char> = text.chars().collect();
    let short = |keep: usize| -> String {
        let tail = keep / 2;
        let head = keep - tail;
        chars[..head]
            .iter()
            .chain(&['…'])
            .chain(&chars[chars.len() - tail..])
            .collect()
    };
    // The most characters to keep that fit. Each one more makes the text
    // wider, so a binary search finds it in a few measurements.
    let (mut fits, mut wider) = (0, chars.len());
    while wider - fits > 1 {
        let keep = (fits + wider) / 2;
        if font::width(&short(keep), size) <= room {
            fits = keep;
        } else {
            wider = keep;
        }
    }
    short(fits)
}
