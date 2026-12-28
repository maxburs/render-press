//! Colors for each theme. The fixed themes use Tableau 10 for lines and
//! states. The terminal's theme blends its foreground and background for
//! text and grid, and takes lines and states from its palette, each
//! adjusted to show on its background, falling back to Tableau 10 where the
//! palette won't do.

use super::{TerminalColors, Theme};
use crate::kit::color::{Rgb, contrast, distance, from_oklab, oklab};
use crate::plan::Meaning;

pub(crate) struct Colors {
    /// `None` leaves the background transparent.
    pub(crate) background: Option<Rgb>,
    pub(crate) text: Rgb,
    pub(crate) grid: Rgb,
    pub(crate) axis: Rgb,
    /// Warnings under the chart, and the sign before each.
    pub(crate) warning: Rgb,
    pub(crate) sign: Rgb,
}

const AMBER: Rgb = [0xd4, 0xa9, 0x1b];
/// States past those with colors of their own.
const OTHER: Rgb = [0x8b, 0x9b, 0xb0];

pub(crate) fn colors(theme: Theme) -> Colors {
    match theme {
        Theme::Dark => Colors {
            background: None,
            text: [0xd0, 0xd0, 0xd0],
            grid: [0x3a, 0x3a, 0x3a],
            axis: [0x80, 0x80, 0x80],
            warning: [0x80, 0x80, 0x80],
            sign: AMBER,
        },
        Theme::Light => Colors {
            background: Some([0xff, 0xff, 0xff]),
            text: [0x33, 0x33, 0x33],
            grid: [0xe6, 0xe6, 0xe6],
            axis: [0x88, 0x88, 0x88],
            warning: [0x88, 0x88, 0x88],
            sign: AMBER,
        },
        Theme::Terminal(t) => Colors {
            background: None,
            text: t.foreground,
            grid: mix(t, 0.15),
            axis: mix(t, 0.5),
            warning: t.foreground,
            sign: visible(AMBER, t.background),
        },
    }
}

/// Tableau 10, with the yellow and gray darkened to show on white.
const TABLEAU: [Rgb; 10] = [
    [0x4e, 0x79, 0xa7],
    [0xf2, 0x8e, 0x2b],
    [0xe1, 0x57, 0x59],
    [0x76, 0xb7, 0xb2],
    [0x59, 0xa1, 0x4f],
    [0xd4, 0xa9, 0x1b],
    [0xb0, 0x7a, 0xa1],
    [0xff, 0x9d, 0xa7],
    [0x9c, 0x75, 0x5f],
    [0x9d, 0x95, 0x90],
];

/// The ANSI colors that follow Tableau's hues, as indexes into the palette.
const BLUE: usize = 4;
const YELLOW: usize = 3;
const RED: usize = 1;
const CYAN: usize = 6;
const GREEN: usize = 2;
const MAGENTA: usize = 5;
const LINE_HUES: [usize; 6] = [BLUE, YELLOW, RED, CYAN, GREEN, MAGENTA];
const STATE_HUES: [usize; 4] = [BLUE, YELLOW, CYAN, MAGENTA];
/// Tableau's colors for states with no meaning, leaving out its red, green
/// and gray.
const TABLEAU_STATES: [usize; 7] = [0, 1, 3, 5, 6, 7, 8];
const DARK_NEUTRAL_SERIES: [u8; 10] = [0x6e, 0x88, 0xa2, 0xbc, 0xd6, 0xf0, 0x5a, 0x74, 0x9c, 0x38];
const LIGHT_NEUTRAL_SERIES: [u8; 10] = [0xb4, 0x99, 0x80, 0x66, 0x4d, 0x33, 0xc8, 0xe0, 0x1a, 0x09];

/// The colors of a chart's lines, in turn.
pub(crate) struct Lines(Vec<Rgb>);

impl Lines {
    pub(crate) fn color(&self, index: usize) -> Rgb {
        self.0[index % self.0.len()]
    }
}

/// Colors for `count` lines: one for each series, or each measure if there
/// are no series.
pub(crate) fn lines(theme: Theme, count: usize) -> Lines {
    let Theme::Terminal(t) = theme else {
        return Lines(TABLEAU.to_vec());
    };
    let palette = (count <= LINE_HUES.len())
        .then(|| hues(&t, &LINE_HUES[..count.max(1)]))
        .flatten();
    let colors = palette.unwrap_or_else(|| TABLEAU.map(|c| visible(c, t.background)).to_vec());
    Lines(colors)
}

/// The colors of states in a timeline or flame chart.
pub(crate) struct States {
    good: Rgb,
    bad: Rgb,
    off: Rgb,
    unknown: Rgb,
    /// For values with no meaning, in turn.
    palette: Vec<Rgb>,
    other: Rgb,
}

impl States {
    pub(crate) fn color(&self, meaning: Meaning) -> Rgb {
        match meaning {
            Meaning::Good => self.good,
            Meaning::Bad => self.bad,
            Meaning::Off => self.off,
            Meaning::Unknown => self.unknown,
            Meaning::Palette(i) => self.palette[i % self.palette.len()],
            Meaning::Other => self.other,
        }
    }
}

/// Colors for the states a chart draws.
pub(crate) fn states(theme: Theme, used: impl IntoIterator<Item = Meaning>) -> States {
    let tableau = |adjust: &dyn Fn(Rgb) -> Rgb| {
        (
            adjust(TABLEAU[4]),
            adjust(TABLEAU[2]),
            TABLEAU_STATES.map(|i| adjust(TABLEAU[i])).to_vec(),
        )
    };
    let (good, bad, palette, off, unknown, other) = match theme {
        Theme::Dark => {
            let (good, bad, palette) = tableau(&|c| c);
            (good, bad, palette, [0x6e; 3], [0x48; 3], OTHER)
        }
        Theme::Light => {
            let (good, bad, palette) = tableau(&|c| c);
            (good, bad, palette, [0xb4; 3], [0xdc; 3], OTHER)
        }
        Theme::Terminal(t) => {
            let (mut good, mut bad, mut others) = (false, false, 0);
            for meaning in used {
                match meaning {
                    Meaning::Good => good = true,
                    Meaning::Bad => bad = true,
                    Meaning::Palette(i) => others = others.max(i + 1),
                    _ => {}
                }
            }
            let mut wanted: Vec<usize> = Vec::new();
            wanted.extend(good.then_some(GREEN));
            wanted.extend(bad.then_some(RED));
            let fits = others <= STATE_HUES.len();
            wanted.extend(&STATE_HUES[..others.min(STATE_HUES.len())]);
            let (good, bad, palette) = if fits && hues(&t, &wanted).is_some() {
                // Hues the chart doesn't use may be missing; they're never drawn
                let pick = |hue| pick(&t, hue).unwrap_or(t.foreground);
                (pick(GREEN), pick(RED), STATE_HUES.map(pick).to_vec())
            } else {
                tableau(&|c| visible(c, t.background))
            };
            let other = visible(OTHER, t.background);
            (good, bad, palette, mix(t, 0.4), mix(t, 0.2), other)
        }
    };
    States {
        good,
        bad,
        off,
        unknown,
        palette,
        other,
    }
}

/// Neutral colors for bar series when the theme's palette repeats.
pub(crate) fn neutral_series(theme: Theme, index: usize) -> Rgb {
    match theme {
        Theme::Dark => [DARK_NEUTRAL_SERIES[index % DARK_NEUTRAL_SERIES.len()]; 3],
        Theme::Light => [LIGHT_NEUTRAL_SERIES[index % LIGHT_NEUTRAL_SERIES.len()]; 3],
        Theme::Terminal(t) => {
            let (low, high) = terminal_neutral_range(t.background);
            let step = index % DARK_NEUTRAL_SERIES.len();
            let gray = low
                + (u16::from(high - low) * step as u16 / (DARK_NEUTRAL_SERIES.len() - 1) as u16)
                    as u8;
            [gray; 3]
        }
    }
}

fn terminal_neutral_range(background: Rgb) -> (u8, u8) {
    let mut best = (0, 0);
    let mut start = None;
    for gray in 0..=u8::MAX {
        if contrast([gray; 3], background) >= MIN_CONTRAST {
            start.get_or_insert(gray);
        } else if let Some(low) = start.take() {
            let high = gray - 1;
            if high - low > best.1 - best.0 {
                best = (low, high);
            }
        }
    }
    if let Some(low) = start
        && u8::MAX - low > best.1 - best.0
    {
        best = (low, u8::MAX);
    }
    best
}

/// Text that reads on a fill of `color`.
pub(crate) fn text_on(color: Rgb) -> Rgb {
    let [r, g, b] = color;
    let luma = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
    if luma > 140.0 {
        [0x1e, 0x1e, 0x1e]
    } else {
        [0xff, 0xff, 0xff]
    }
}

/// The palette's colors for these hues, or `None` if the terminal didn't
/// say what one is, or two are too alike to tell apart.
fn hues(t: &TerminalColors, wanted: &[usize]) -> Option<Vec<Rgb>> {
    let colors: Vec<Rgb> = wanted.iter().map(|&i| pick(t, i)).collect::<Option<_>>()?;
    let distinct = colors.iter().enumerate().all(|(i, &a)| {
        colors[i + 1..]
            .iter()
            .all(|&b| distance(a, b) >= MIN_DISTANCE)
    });
    distinct.then_some(colors)
}

/// The least WCAG asks of graphics against their background.
const MIN_CONTRAST: f64 = 3.0;
/// Closer than this in OKLab, two lines look alike.
const MIN_DISTANCE: f64 = 0.05;

/// The palette's color for a hue: the normal one if it shows on the
/// background, else the bright one, else whichever shows more, adjusted.
fn pick(t: &TerminalColors, hue: usize) -> Option<Rgb> {
    let normal = t.ansi[hue]?;
    let bg = t.background;
    if contrast(normal, bg) >= MIN_CONTRAST {
        return Some(normal);
    }
    match t.ansi[hue + 8] {
        Some(bright) if contrast(bright, bg) >= MIN_CONTRAST => Some(bright),
        Some(bright) if contrast(bright, bg) > contrast(normal, bg) => Some(visible(bright, bg)),
        _ => Some(visible(normal, bg)),
    }
}

/// `color`, with its OKLab lightness moved toward white or black, whichever
/// shows more on `bg`, until it has 3:1 contrast with `bg`. Its chroma is
/// kept, unless that can't reach 3:1, as for red on mid-gray: then it fades
/// with the lightness, ending at white or black.
fn visible(color: Rgb, bg: Rgb) -> Rgb {
    if contrast(color, bg) >= MIN_CONTRAST {
        return color;
    }
    let target = if contrast([255; 3], bg) > contrast([0; 3], bg) {
        1.0
    } else {
        0.0
    };
    let [l, a, b] = oklab(color);
    let toward = |t: f64, fade: bool| {
        let chroma = if fade { 1.0 - t } else { 1.0 };
        from_oklab([l + (target - l) * t, a * chroma, b * chroma])
    };
    let fade = contrast(toward(1.0, false), bg) < MIN_CONTRAST;
    let at = |t: f64| toward(t, fade);
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        if contrast(at(mid), bg) >= MIN_CONTRAST {
            high = mid;
        } else {
            low = mid;
        }
    }
    at(high)
}

/// `share` of the foreground, and the rest of the background, mixed in sRGB.
fn mix(t: TerminalColors, share: f64) -> Rgb {
    let channel = |i: usize| {
        let (f, b) = (f64::from(t.foreground[i]), f64::from(t.background[i]));
        (f * share + b * (1.0 - share)).round() as u8
    };
    [channel(0), channel(1), channel(2)]
}
