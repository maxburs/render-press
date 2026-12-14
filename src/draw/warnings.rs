//! A plan's warnings, drawn small and muted under the chart's axis title,
//! so a saved or pasted chart still says where it differs from its data.
//! Every chart kind draws them the same way.

use plotters::style::RGBColor;

use super::canvas::{Anchor, Canvas};
use super::font;
use super::theme::Colors;

const FONT: f64 = 11.0;
/// The height of a line of warning text.
const LINE: f64 = 15.0;
const PAD: f64 = 8.0;
/// Space above the first warning, below the axis title.
const ABOVE: f64 = 2.0;
/// Before each warning, in amber. Inter has the glyph.
const SIGN: &str = "⚠";
const AMBER: RGBColor = RGBColor(0xd4, 0xa9, 0x1b);
/// The most lines one warning wraps onto; past them it ends in `…`.
const MAX_LINES: usize = 2;

/// Warnings wrapped to a chart's width.
pub(super) struct Warnings {
    /// Each line, and whether it starts a warning and so gets the sign.
    lines: Vec<(bool, String)>,
    /// Where the text starts, after the sign.
    indent: f64,
}

impl Warnings {
    pub(super) fn new(warnings: &[String], width: f64) -> Warnings {
        let indent = PAD + font::width(&format!("{SIGN} "), FONT);
        let room = width - indent - PAD;
        let lines = warnings
            .iter()
            .flat_map(|w| {
                wrap(w, room)
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| (i == 0, line))
            })
            .collect();
        Warnings { lines, indent }
    }

    /// The height the warnings add under the chart: none without any.
    pub(super) fn height(&self) -> f64 {
        if self.lines.is_empty() {
            0.0
        } else {
            ABOVE + self.lines.len() as f64 * LINE + PAD
        }
    }

    /// Draws the warnings from `top`, the bottom of the axis title.
    pub(super) fn draw(&self, c: &mut Canvas, top: f64, colors: &Colors) {
        for (i, (first, line)) in self.lines.iter().enumerate() {
            let y = top + ABOVE + LINE * (i as f64 + 0.5);
            if *first {
                c.text(SIGN, (PAD, y), Anchor::Left, FONT, AMBER);
            }
            c.text(line, (self.indent, y), Anchor::Left, FONT, colors.axis);
        }
    }
}

/// `text` in lines no wider than `room`, broken between words, at most
/// `MAX_LINES` of them, the last ending in `…` if there's more.
fn wrap(text: &str, room: f64) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut words = text.split(' ').peekable();
    while let Some(word) = words.next() {
        let mut line = word.to_owned();
        while let Some(next) = words.peek() {
            let longer = format!("{line} {next}");
            if font::width(&longer, FONT) > room && lines.len() + 1 < MAX_LINES {
                break;
            }
            line = longer;
            words.next();
        }
        lines.push(cut(&line, room));
    }
    lines
}

/// `text`, with its end left out for `…` if it's wider than `room`, and
/// any separator left dangling before the `…` dropped too.
fn cut(text: &str, room: f64) -> String {
    if font::width(text, FONT) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    for keep in (0..chars.len()).rev() {
        let kept: String = chars[..keep].iter().collect();
        let short = kept.trim_end_matches([' ', ',', '·', ';', ':']).to_owned() + "…";
        if font::width(&short, FONT) <= room {
            return short;
        }
    }
    "…".to_owned()
}
