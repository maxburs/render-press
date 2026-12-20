//! Colors for each theme. The fixed themes use Tableau 10 for lines and
//! states. The terminal's theme blends its foreground and background for
//! text and grid, and takes lines and states from its palette, each
//! adjusted to show on its background, falling back to Tableau 10 where the
//! palette won't do.

use plotters::style::RGBColor;

use super::{TerminalColors, Theme};
use crate::plan::Meaning;

type Rgb = [u8; 3];

pub(crate) struct Colors {
    /// `None` leaves the background transparent.
    pub(crate) background: Option<RGBColor>,
    pub(crate) text: RGBColor,
    pub(crate) grid: RGBColor,
    pub(crate) axis: RGBColor,
    /// Warnings under the chart, and the sign before each.
    pub(crate) warning: RGBColor,
    pub(crate) sign: RGBColor,
}

const AMBER: Rgb = [0xd4, 0xa9, 0x1b];
/// States past those with colors of their own.
const OTHER: Rgb = [0x8b, 0x9b, 0xb0];

pub(crate) fn colors(theme: Theme) -> Colors {
    match theme {
        Theme::Dark => Colors {
            background: None,
            text: RGBColor(0xd0, 0xd0, 0xd0),
            grid: RGBColor(0x3a, 0x3a, 0x3a),
            axis: RGBColor(0x80, 0x80, 0x80),
            warning: RGBColor(0x80, 0x80, 0x80),
            sign: rgb(AMBER),
        },
        Theme::Light => Colors {
            background: Some(RGBColor(0xff, 0xff, 0xff)),
            text: RGBColor(0x33, 0x33, 0x33),
            grid: RGBColor(0xe6, 0xe6, 0xe6),
            axis: RGBColor(0x88, 0x88, 0x88),
            warning: RGBColor(0x88, 0x88, 0x88),
            sign: rgb(AMBER),
        },
        Theme::Terminal(t) => Colors {
            background: None,
            text: rgb(t.foreground),
            grid: rgb(mix(t, 0.15)),
            axis: rgb(mix(t, 0.5)),
            warning: rgb(t.foreground),
            sign: rgb(visible(AMBER, t.background)),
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

/// The colors of a chart's lines, in turn.
pub(crate) struct Lines(Vec<RGBColor>);

impl Lines {
    pub(crate) fn color(&self, index: usize) -> RGBColor {
        self.0[index % self.0.len()]
    }
}

/// Colors for `count` lines: one for each series, or each measure if there
/// are no series.
pub(crate) fn lines(theme: Theme, count: usize) -> Lines {
    let Theme::Terminal(t) = theme else {
        return Lines(TABLEAU.map(rgb).to_vec());
    };
    let palette = (count <= LINE_HUES.len())
        .then(|| hues(&t, &LINE_HUES[..count.max(1)]))
        .flatten();
    let colors = palette.unwrap_or_else(|| TABLEAU.map(|c| visible(c, t.background)).to_vec());
    Lines(colors.into_iter().map(rgb).collect())
}

/// The colors of states in a timeline or flame chart.
pub(crate) struct States {
    good: RGBColor,
    bad: RGBColor,
    off: RGBColor,
    unknown: RGBColor,
    /// For values with no meaning, in turn.
    palette: Vec<RGBColor>,
    other: RGBColor,
}

impl States {
    pub(crate) fn color(&self, meaning: Meaning) -> RGBColor {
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
        good: rgb(good),
        bad: rgb(bad),
        off: rgb(off),
        unknown: rgb(unknown),
        palette: palette.into_iter().map(rgb).collect(),
        other: rgb(other),
    }
}

/// Text that reads on a fill of `color`.
pub(crate) fn text_on(color: RGBColor) -> RGBColor {
    let RGBColor(r, g, b) = color;
    let luma = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
    if luma > 140.0 {
        RGBColor(0x1e, 0x1e, 0x1e)
    } else {
        RGBColor(0xff, 0xff, 0xff)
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

fn rgb([r, g, b]: Rgb) -> RGBColor {
    RGBColor(r, g, b)
}

fn linear(c: u8) -> f64 {
    let s = f64::from(c) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn gamma(c: f64) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

fn luminance(c: Rgb) -> f64 {
    let [r, g, b] = c.map(linear);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast, from 1 to 21.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn oklab(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(linear);
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

/// The sRGB color nearest an OKLab one, clamping channels out of gamut.
fn from_oklab([l, a, b]: [f64; 3]) -> Rgb {
    let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m_ = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s_ = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        gamma(4.076_741_662_1 * l_ - 3.307_711_591_3 * m_ + 0.230_969_929_2 * s_),
        gamma(-1.268_438_004_6 * l_ + 2.609_757_401_1 * m_ - 0.341_319_396_5 * s_),
        gamma(-0.004_196_086_3 * l_ - 0.703_418_614_7 * m_ + 1.707_614_701 * s_),
    ]
}

fn distance(a: Rgb, b: Rgb) -> f64 {
    let ([l1, a1, b1], [l2, a2, b2]) = (oklab(a), oklab(b));
    ((l1 - l2).powi(2) + (a1 - a2).powi(2) + (b1 - b2).powi(2)).sqrt()
}
