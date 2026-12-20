//! The embedded font: Inter, under the SIL Open Font License (see
//! assets/fonts/Inter-LICENSE.txt). Text is measured with it, and plotters and
//! resvg draw text with it, never scanning the system's fonts.

use std::sync::{Once, OnceLock};

use ab_glyph::{Font as _, FontRef};
use resvg::usvg::{Font, FontData, FontKey, FontResolver};

static INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");

/// The family name the canvas uses; plotters registers Inter under it.
pub(super) const FAMILY: &str = "sans-serif";

pub(super) fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        plotters::style::register_font(FAMILY, plotters::style::FontStyle::Normal, INTER)
            .unwrap_or_else(|_| panic!("the embedded font is valid"));
    });
}

/// The width of `text` at a font size of `size`. plotters' own estimate
/// doesn't match the size it writes into the SVG, so measure here.
pub(crate) fn width(text: &str, size: f64) -> f64 {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    let font =
        FONT.get_or_init(|| FontRef::try_from_slice(INTER).expect("the embedded font is valid"));
    let em = f64::from(font.units_per_em().unwrap_or(2048.0));
    let mut total = 0.0;
    let mut previous = None;
    for c in text.chars() {
        let glyph = font.glyph_id(c);
        if let Some(previous) = previous {
            total += f64::from(font.kern_unscaled(previous, glyph));
        }
        total += f64::from(font.h_advance_unscaled(glyph));
        previous = Some(glyph);
    }
    total * size / em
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
