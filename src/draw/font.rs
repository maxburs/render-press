//! The embedded font: Inter, under the SIL Open Font License (see
//! assets/fonts/Inter-LICENSE.txt). plotters measures text with it, and
//! resvg draws text with it, never scanning the system's fonts.

use std::sync::Once;

use resvg::usvg::{Font, FontData, FontKey, FontResolver};

static INTER: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");

/// The family name charts use; plotters registers Inter under it.
pub(super) const FAMILY: &str = "sans-serif";

pub(super) fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        plotters::style::register_font(FAMILY, plotters::style::FontStyle::Normal, INTER)
            .unwrap_or_else(|_| panic!("the embedded font is valid"));
    });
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
