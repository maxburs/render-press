//! What a chart's layout is made of: the areas it plots in, and its texts,
//! each shortened to the room it has and placed before anything is painted.

use crate::kit::color::Rgb;
use crate::kit::scene::font;
use crate::kit::scene::{Anchor, Canvas};

/// The size of a chart's text in CSS pixels, to match the terminal's. Charts are
/// 8 pixels wide for each column, and the letters of most monospace fonts are
/// about 0.6 of the font's size wide, which makes the terminal's about 13.
pub(crate) const FONT: f64 = 13.0;
/// The size of text that comes second: labels on bars, and warnings.
pub(crate) const SMALL_FONT: f64 = 12.0;

/// The widest the labels beside a plot may be, as a share of the width.
pub(crate) const LABEL_SHARE: f64 = 0.325;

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

    /// How far across, and how far up, a pixel along the text goes.
    fn direction(&self) -> (f64, f64) {
        match self.anchor {
            Anchor::Slanted(degrees) => {
                let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
                (cos, sin)
            }
            _ => (1.0, 0.0),
        }
    }

    /// The corners of about where the text's glyphs go: as wide as it
    /// measures, and a line of its size high, centered on its anchor or hung
    /// from it.
    fn corners(&self) -> [(f64, f64); 4] {
        let (width, half) = (self.width, self.size / 2.0);
        let (left, top) = match self.anchor {
            Anchor::Left => (0.0, -half),
            Anchor::Right | Anchor::Slanted(_) => (-width, -half),
            Anchor::Top => (-width / 2.0, 0.0),
        };
        let (right, bottom) = (left + width, top + self.size);
        let (across, up) = self.direction();
        [(left, top), (right, top), (right, bottom), (left, bottom)].map(|(x, y)| {
            (
                self.at.0 + x * across + y * up,
                self.at.1 + y * across - x * up,
            )
        })
    }

    /// The smallest upright area that holds the text.
    pub(crate) fn bounds(&self) -> Area {
        let [first, rest @ ..] = self.corners();
        let start = Area {
            left: first.0,
            top: first.1,
            right: first.0,
            bottom: first.1,
        };
        rest.iter().fold(start, |b, &(x, y)| Area {
            left: b.left.min(x),
            top: b.top.min(y),
            right: b.right.max(x),
            bottom: b.bottom.max(y),
        })
    }

    /// Whether the two overlap by more than a pixel each way, as a font's
    /// lines can by less without touching.
    pub(crate) fn overlaps(&self, other: &Label) -> bool {
        // They're clear of each other if they are along a side of either.
        let sides = [self, other].map(|label| {
            let (across, up) = label.direction();
            [(across, -up), (up, across)]
        });
        sides.as_flattened().iter().all(|(dx, dy)| {
            let span = |label: &Label| {
                let along = label.corners().map(|(x, y)| x * dx + y * dy);
                (
                    along.into_iter().fold(f64::INFINITY, f64::min),
                    along.into_iter().fold(f64::NEG_INFINITY, f64::max),
                )
            };
            let (a, b) = (span(self), span(other));
            a.1.min(b.1) - a.0.max(b.0) > 1.0
        })
    }

    /// Whether it's inside an image `width` wide, by [`EDGE`] or more.
    pub(crate) fn inside(&self, width: f64) -> bool {
        let Area { left, right, .. } = self.bounds();
        left >= EDGE && right <= width - EDGE
    }

    /// Moves a label with its middle at its anchor across by as little as
    /// puts it `pad` inside an image `width` wide.
    pub(crate) fn move_inside(&mut self, width: f64, pad: f64) {
        let half = self.width / 2.0;
        self.at.0 = self.at.0.min(width - pad - half).max(pad + half);
    }

    pub(crate) fn paint(&self, c: &mut Canvas, color: Rgb) {
        c.text(&self.text, self.at, self.anchor, self.size, color);
    }
}

/// `text`, too wide for `room`, with its middle left out for `…`, so both
/// ends of names like `binary_sensor.problem_1` stay.
fn shorten(text: &str, room: f64, size: f64) -> String {
    let chars: Vec<char> = text.chars().collect();
    longest(chars.len(), room, size, |keep| {
        let tail = keep / 2;
        let head = keep - tail;
        chars[..head]
            .iter()
            .chain(&['…'])
            .chain(&chars[chars.len() - tail..])
            .collect()
    })
}

/// The longest `keeping(n)` that fits in `room`, with `n` below `all`, or
/// `keeping(0)` if none fits. A binary search keeps measurements few, however
/// long the text. Rare accents make longer text narrower, so it may keep a
/// letter or two fewer than would fit.
pub(super) fn longest(
    all: usize,
    room: f64,
    size: f64,
    keeping: impl Fn(usize) -> String,
) -> String {
    let (mut fits, mut wider) = (0, all);
    while wider - fits > 1 {
        let keep = (fits + wider) / 2;
        if font::width(&keeping(keep), size) <= room {
            fits = keep;
        } else {
            wider = keep;
        }
    }
    keeping(fits)
}
