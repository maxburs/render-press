//! The legend across the top of a chart: its title, then each entry's
//! swatch and name, in rows that wrap to the chart's width.

use super::layout::{EDGE, Label};
use crate::kit::scene::Anchor;

const FONT: f64 = 12.0;
/// The height of a row.
const ROW: f64 = 18.0;
const PAD: f64 = 8.0;
/// Space between a swatch and its name.
const SWATCH_GAP: f64 = 5.0;

pub(crate) struct Legend {
    pub(crate) title: Option<Label>,
    /// Each entry's swatch, as its left end on the middle of its row, and
    /// its name.
    pub(crate) entries: Vec<((f64, f64), Label)>,
    /// The height of its rows, and the space under them: none if it's
    /// empty.
    pub(crate) height: f64,
}

impl Legend {
    /// A legend of `names`, each after a swatch `swatch` wide, for a chart
    /// `width` wide, from `top` down. Texts too wide for a row of their own
    /// are shortened.
    pub(crate) fn new<'a>(
        top: f64,
        title: Option<&str>,
        names: impl IntoIterator<Item = &'a str>,
        swatch: f64,
        width: f64,
    ) -> Legend {
        let middle = |row: usize| top + PAD / 2.0 + ROW * (row as f64 + 0.5);
        let (mut at, mut row) = (PAD, 0);
        let title = title.map(|title| {
            let label = Label::within(
                title,
                (at, middle(row)),
                Anchor::Left,
                FONT,
                width - PAD - EDGE,
                width - 2.0 * PAD,
            );
            at += label.width + 12.0;
            label
        });
        let indent = PAD + swatch + SWATCH_GAP;
        let mut entries = Vec::new();
        for name in names {
            let mut label = Label::within(
                name,
                (0.0, 0.0),
                Anchor::Left,
                FONT,
                width - indent - EDGE,
                width - indent - PAD,
            );
            let w = swatch + SWATCH_GAP + label.width;
            if at + w > width - PAD && at > PAD {
                at = PAD;
                row += 1;
            }
            label.at = (at + swatch + SWATCH_GAP, middle(row));
            entries.push(((at, middle(row)), label));
            at += w + 14.0;
        }
        let height = if title.is_none() && entries.is_empty() {
            0.0
        } else {
            (row + 1) as f64 * ROW + 4.0
        };
        Legend {
            title,
            entries,
            height,
        }
    }
}
