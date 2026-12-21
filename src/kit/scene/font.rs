//! The embedded font: Inter, under the SIL Open Font License (see
//! assets/fonts/Inter-LICENSE.txt). Text is measured with it, and resvg draws
//! text with it, never scanning the system's fonts. The SVG names only the
//! family.

use std::borrow::Cow;
use std::cell::RefCell;
use std::sync::OnceLock;

use harfrust::{Buffer, Direction, ShapeOptions, ShapePlan, ShapePlanKey, ShaperFont};
use resvg::usvg::{Font, FontData, FontKey, FontResolver};
use unicode_bidi::{BidiInfo, Level};

static INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");

/// The family name the SVG gives text; resvg draws it in Inter.
pub(super) const FAMILY: &str = "sans-serif";

/// The width of `text` at a font size of `size`, as resvg draws it once
/// it's written as SVG.
pub(crate) fn width(text: &str, size: f64) -> f64 {
    thread_local! {
        static SHAPER: RefCell<Shaper> = RefCell::new(Shaper::new());
    }
    let text = super::svg::written(text);
    let advance = SHAPER.with_borrow_mut(|shaper| shaper.advance(&text));
    advance * size / f64::from(inter().units_per_em())
}

fn inter() -> &'static harfrust::Font {
    static FONT: OnceLock<harfrust::Font> = OnceLock::new();
    FONT.get_or_init(|| harfrust::Font::new(INTER, 0).expect("the embedded font is valid"))
}

/// `text` with its whitespace collapsed as usvg does under SVG's default
/// `xml:space`: tabs and line breaks become spaces, and each run of spaces
/// one space. usvg also drops a space at either end of a text element, but
/// this keeps them, so callers can measure a gap.
fn collapse_whitespace(text: &str) -> Cow<'_, str> {
    if !text.contains(['\t', '\n', '\r']) && !text.contains("  ") {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let c = if matches!(c, '\t' | '\n' | '\r') {
            ' '
        } else {
            c
        };
        if !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Shapes text with harfrust as usvg does to draw it, kerning from the
/// font's GPOS table and all, keeping what can be reused between texts.
struct Shaper {
    font: ShaperFont<'static, 'static>,
    plans: Vec<ShapePlan>,
    buffer: Buffer,
}

impl Shaper {
    fn new() -> Self {
        Shaper {
            font: ShaperFont::new(inter()),
            plans: Vec::new(),
            buffer: Buffer::new(),
        }
    }

    /// The advance of `text`, in font units. Like usvg, this collapses
    /// whitespace, then shapes each run of one direction in the first
    /// paragraph on its own, with the font's default features, kerning among
    /// them, the script guessed from the run and no language.
    fn advance(&mut self, text: &str) -> f64 {
        let text = collapse_whitespace(text);
        let bidi = BidiInfo::new(&text, Some(Level::ltr()));
        let Some(paragraph) = bidi.paragraphs.first() else {
            return 0.0;
        };
        let (levels, runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
        let mut total = 0.0;
        for run in runs.into_iter().filter(|run| !run.is_empty()) {
            let direction = if levels[run.start].is_ltr() {
                Direction::LeftToRight
            } else {
                Direction::RightToLeft
            };
            total += self.run_advance(&text[run], direction);
        }
        total
    }

    fn run_advance(&mut self, run: &str, direction: Direction) -> f64 {
        let buffer = &mut self.buffer;
        buffer.clear();
        buffer.push_str(run);
        buffer.set_direction(direction);
        buffer.guess_segment_properties();
        let key =
            ShapePlanKey::new(inter(), buffer.script(), direction).language(buffer.language());
        let plan = match self.plans.iter().position(|plan| key.matches(plan)) {
            Some(index) => &self.plans[index],
            None => {
                self.plans.push(ShapePlan::new(
                    inter(),
                    direction,
                    buffer.script(),
                    buffer.language(),
                    &[],
                ));
                self.plans.last().expect("just pushed")
            }
        };
        harfrust::shape(&self.font, buffer, ShapeOptions::new().plan(Some(plan)))
            .expect("a plan made for the buffer shapes it");
        buffer
            .glyph_positions()
            .iter()
            .map(|p| f64::from(p.x_advance))
            .sum()
    }
}

/// Gives resvg Inter for every text element.
pub(super) struct Embedded;

impl FontResolver for Embedded {
    fn select_font(&self, _: &Font) -> Option<FontKey> {
        Some(FontKey(0))
    }

    fn select_fallback(&self, _: char, _: &Font, _: &[FontKey]) -> Option<FontKey> {
        None
    }

    fn load(&self, _: FontKey) -> Option<FontData> {
        Some(FontData::new(INTER, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use resvg::usvg::{Node, Options, Resolvers, Tree};

    /// Where usvg puts the first glyph of `text`, written as the SVG writer
    /// writes it, when it's anchored at its `anchor` on x = 0.
    fn first_glyph_x(text: &str, size: f64, anchor: &str) -> f64 {
        let mut escaped = String::new();
        super::super::svg::escape(text, &mut escaped);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><text x="0" y="50" font-family="{FAMILY}" font-size="{size}" text-anchor="{anchor}">{escaped}</text></svg>"#
        );
        let resolvers = Resolvers {
            font: &Embedded,
            ..Default::default()
        };
        let tree = Tree::from_str(&svg, &Options::default(), &resolvers).unwrap();
        let Some(Node::Text(text)) = tree.root().children().first() else {
            panic!("no text in {svg}");
        };
        let glyph = &text.layouted()[0].positioned_glyphs[0];
        f64::from(glyph.transform().tx)
    }

    /// The width usvg lays `text` out at: how far a glyph moves between text
    /// anchored at its start and at its end.
    fn drawn_width(text: &str, size: f64) -> f64 {
        first_glyph_x(text, size, "start") - first_glyph_x(text, size, "end")
    }

    #[test]
    fn text_is_as_wide_as_resvg_draws_it() {
        for text in [
            "AVATAR Ty To",
            "left out 23 lines: build · feature/search",
            "12:00",
            "a -> b",
            "Привет, мир",
            "Ωμέγα",
            "abc שלום def",
            "אב AVATAR!",
            "l\u{308}ABC",
            "Build\nfailed",
            "a \t\r\n  b",
            "Build\u{2029}stop",
            "⚠",
            "A\u{1e}WW\u{1}W",
        ] {
            for size in [9.0, 12.0, 13.5] {
                let (ours, drawn) = (width(text, size), drawn_width(text, size));
                assert!(
                    (ours - drawn).abs() < 1e-3,
                    "{text} at {size}: {ours} {drawn}"
                );
            }
        }
    }

    #[test]
    fn spaces_at_the_ends_count_so_gaps_can_be_measured() {
        assert!(width("⚠ ", 12.0) > width("⚠", 12.0));
        assert_eq!(width(" a\n\tb ", 12.0), width(" a b ", 12.0));
    }
}
