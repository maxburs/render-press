//! A plan's warnings, drawn small under the chart's axis title, each after a
//! warning sign, so a saved or pasted chart still says where it differs from
//! its data. Every chart kind draws them the same way.

use super::layout::Label;
use super::theme::Colors;
use crate::kit::scene::font;
use crate::kit::scene::{Anchor, Canvas};

const FONT: f64 = 11.0;
/// The height of a line of warning text.
const LINE: f64 = 15.0;
const PAD: f64 = 8.0;
/// Space above the first warning, below the axis title.
const ABOVE: f64 = 2.0;
/// Before each warning, in amber. Inter has the glyph.
const SIGN: &str = "⚠";
/// The most lines each line of a warning wraps onto; past them it ends in
/// `…`.
const MAX_LINES: usize = 2;

/// Warnings wrapped to a chart's width.
pub(crate) struct Warnings {
    /// Each line, and whether it starts a warning and so gets the sign.
    lines: Vec<(bool, String)>,
    /// Where the text starts, after the sign.
    indent: f64,
    /// The widest a line may be.
    room: f64,
}

impl Warnings {
    pub(crate) fn new(warnings: &[String], width: f64) -> Warnings {
        let indent = PAD + font::width(&format!("{SIGN} "), FONT);
        let room = width - indent - PAD;
        let lines = warnings
            .iter()
            .flat_map(|w| {
                w.lines()
                    .flat_map(|line| wrap(line, room))
                    .enumerate()
                    .map(|(i, line)| (i == 0, line))
            })
            .collect();
        Warnings {
            lines,
            indent,
            room,
        }
    }

    /// The height the warnings add under the chart: none without any.
    pub(crate) fn height(&self) -> f64 {
        if self.lines.is_empty() {
            0.0
        } else {
            ABOVE + self.lines.len() as f64 * LINE + PAD
        }
    }

    /// The warnings placed from `top`, the bottom of the axis title.
    pub(crate) fn place(&self, top: f64) -> Placed {
        let lines = self.lines.iter().enumerate().map(|(i, (first, line))| {
            let y = top + ABOVE + LINE * (i as f64 + 0.5);
            let sign = first.then(|| Label::new(SIGN, (PAD, y), Anchor::Left, FONT, self.indent));
            let text = Label::new(line, (self.indent, y), Anchor::Left, FONT, self.room);
            (sign, text)
        });
        Placed(lines.collect())
    }
}

/// Placed warnings: each line's text, after a sign if it starts a warning.
pub(crate) struct Placed(Vec<(Option<Label>, Label)>);

impl Placed {
    pub(crate) fn paint(&self, c: &mut Canvas, colors: &Colors) {
        for (sign, text) in &self.0 {
            if let Some(sign) = sign {
                sign.paint(c, colors.sign);
            }
            text.paint(c, colors.warning);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_warnings_second_line_is_never_cut_for_its_first() {
        let long = "a long reason ".repeat(20);
        let warnings = Warnings::new(&[format!("{long}\nTo draw it: --type a=b")], 300.0);
        let lines: Vec<&str> = warnings.lines.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[1].ends_with('…'));
        assert_eq!(lines[2], "To draw it: --type a=b");
        assert!(warnings.lines[0].0 && !warnings.lines[1].0 && !warnings.lines[2].0);
    }
}
