//! More colors in a theme's own style, for the series after its hues run out.

use super::{Rgb, contrast, from_oklab, oklab};

const MIN_CONTRAST: f64 = 3.0;
const MIN_DISTANCE: f64 = 0.05;
/// How far a color must be from the rest to keep the theme's lightness.
const ENOUGH: f64 = 0.08;
/// How far, once those moves are tried, to stay in the theme's style at all.
const WIDEN: f64 = 0.07;
/// Lightness moves, tried in turn.
const STEPS: [f64; 3] = [0.0, 0.06, 0.12];
/// How far past the theme's lightest and darkest a color may go.
const BEYOND: f64 = 0.05;
/// Degrees kept clear of the red and green, and between added colors.
const HUE_APART: f64 = 25.0;
/// The least share of the theme's chroma a color may keep.
const MIN_CHROMA: f64 = 0.75;
/// Colors with less chroma have no hue to speak of.
const GRAY: f64 = 0.03;
/// Red-green color blindness counts from a third of the distance.
const COLOR_BLIND: f64 = 3.0;

/// Machado et al. 2009, for no working red cones, then no green ones.
const BLIND: [[[f64; 3]; 3]; 2] = [
    [
        [0.152286, 1.052583, -0.204868],
        [0.114503, 0.786281, 0.099216],
        [-0.003882, -0.048116, 1.051998],
    ],
    [
        [0.367322, 0.860646, -0.227968],
        [0.280085, 0.672501, 0.047413],
        [-0.01182, 0.04294, 0.968881],
    ],
];

type Lab = [f64; 3];

/// A color with how each kind of eye sees it.
struct Seen {
    color: Rgb,
    hue: f64,
    views: [Lab; 3],
}

fn seen(color: Rgb) -> Seen {
    let lab = oklab(color);
    let linear = color.map(|c| {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    });
    let gamma = |v: f64| {
        let c = v.clamp(0.0, 1.0);
        let s = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round() as u8
    };
    let blind = |m: &[[f64; 3]; 3]| {
        oklab(m.map(|row| gamma(row[0] * linear[0] + row[1] * linear[1] + row[2] * linear[2])))
    };
    Seen {
        color,
        hue: lch(lab)[2],
        views: [lab, blind(&BLIND[0]), blind(&BLIND[1])],
    }
}

fn lch([l, a, b]: Lab) -> [f64; 3] {
    [l, a.hypot(b), b.atan2(a).to_degrees().rem_euclid(360.0)]
}

/// A color from lightness, chroma and hue, losing chroma rather than hue when
/// sRGB can't show it, as clamping would. In a build, this belongs in
/// `color.rs`, which already has the matrices.
fn within_srgb([l, c, h]: [f64; 3]) -> Rgb {
    let (sin, cos) = h.to_radians().sin_cos();
    let at = |c: f64| [l, c * cos, c * sin];
    let fits = |c: f64| {
        let [l, a, b] = at(c);
        let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m_ = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s_ = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        [
            4.076_741_662_1 * l_ - 3.307_711_591_3 * m_ + 0.230_969_929_2 * s_,
            -1.268_438_004_6 * l_ + 2.609_757_401_1 * m_ - 0.341_319_396_5 * s_,
            -0.004_196_086_3 * l_ - 0.703_418_614_7 * m_ + 1.707_614_701 * s_,
        ]
        .iter()
        .all(|v| (-1e-4..=1.0001).contains(v))
    };
    if fits(c) {
        return from_oklab(at(c));
    }
    let (mut low, mut high) = (0.0, c);
    for _ in 0..16 {
        let middle = (low + high) / 2.0;
        if fits(middle) {
            low = middle
        } else {
            high = middle
        }
    }
    from_oklab(at(low))
}

fn apart(a: f64, b: f64) -> f64 {
    let gap = (a - b).rem_euclid(360.0);
    gap.min(360.0 - gap)
}

fn between(a: Lab, b: Lab) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The theme's lightness and chroma at a hue, between its own hues' either side.
fn tuned(anchors: &[[f64; 3]], hue: f64) -> [f64; 2] {
    let after = anchors.iter().position(|c| c[2] >= hue).unwrap_or(0);
    let (a, b) = (
        anchors[(after + anchors.len() - 1) % anchors.len()],
        anchors[after],
    );
    let span = (b[2] - a[2]).rem_euclid(360.0);
    let share = if span == 0.0 {
        0.0
    } else {
        (hue - a[2]).rem_euclid(360.0) / span
    };
    [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share]
}

/// Every hue at any lightness and chroma the theme's own hues span, for when
/// none near the theme's own lightness is far enough from the rest.
fn anywhere(all: &[[f64; 3]], bg: Rgb, clear: impl Fn(f64) -> bool) -> Vec<Seen> {
    let span = |i: usize| {
        all.iter()
            .map(|c| c[i])
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    let ((low, high), (dull, vivid)) = (span(0), span(1));
    let levels = ((high - low + 2.0 * BEYOND + 1e-4) / 0.03) as usize;
    let mut out = Vec::new();
    for hue in (0..36).map(|i| f64::from(i) * 10.0).filter(|&h| clear(h)) {
        for l in (0..=levels).map(|i| low - BEYOND + i as f64 * 0.03) {
            for c in (0..=3).map(|k| dull + (vivid - dull) * f64::from(k) / 3.0) {
                let color = within_srgb([l, c, hue]);
                if lch(oklab(color))[1] >= c * 0.9 && contrast(color, bg) >= MIN_CONTRAST {
                    out.push(seen(color));
                }
            }
        }
    }
    out
}

/// How far a color is from the nearest one taken: as most people see it, and
/// with color blindness counted too.
fn nearest(c: &Seen, taken: &[Seen]) -> (f64, f64) {
    taken.iter().fold((f64::MAX, f64::MAX), |(near, score), t| {
        let [plain, protan, deutan] = [0, 1, 2].map(|i| between(c.views[i], t.views[i]));
        (
            near.min(plain),
            score.min(plain).min(COLOR_BLIND * protan.min(deutan)),
        )
    })
}

/// Up to `count` colors that look like they belong with `base`, each far from
/// every one before it. Fewer if the theme has no room. With `widen`, looks
/// `anywhere` once none of those is `WIDEN` from the rest.
pub fn derive(base: &[Rgb], bg: Rgb, bad: Rgb, good: Rgb, count: usize, widen: bool) -> Vec<Rgb> {
    let all: Vec<_> = base.iter().map(|&c| lch(oklab(c))).collect();
    let mut anchors: Vec<_> = all.iter().copied().filter(|c| c[1] >= GRAY).collect();
    if anchors.is_empty() {
        return Vec::new();
    }
    anchors.sort_by(|a, b| a[2].total_cmp(&b[2]));
    let low = all.iter().map(|c| c[0]).fold(f64::MAX, f64::min) - BEYOND;
    let high = all.iter().map(|c| c[0]).fold(f64::MIN, f64::max) + BEYOND;
    let signs = [bad, good].map(|c| lch(oklab(c)));
    let clear = |hue: f64| {
        !signs
            .iter()
            .any(|c| c[1] >= GRAY && apart(c[2], hue) < HUE_APART)
    };

    let candidates: Vec<Vec<Seen>> = STEPS
        .iter()
        .map(|&step| {
            let mut level = Vec::new();
            for hue in (0..36).map(|i| f64::from(i) * 10.0).filter(|&h| clear(h)) {
                let [l, c] = tuned(&anchors, hue);
                let moves: &[f64] = if step == 0.0 { &[0.0] } else { &[step, -step] };
                for l in moves
                    .iter()
                    .map(|m| l + m)
                    .filter(|l| (low..=high).contains(l))
                {
                    let color = within_srgb([l, c, hue]);
                    if lch(oklab(color))[1] >= c * MIN_CHROMA && contrast(color, bg) >= MIN_CONTRAST
                    {
                        level.push(seen(color));
                    }
                }
            }
            level
        })
        .collect();

    let mut taken: Vec<Seen> = base.iter().map(|&c| seen(c)).collect();
    while taken.len() < base.len() + count {
        let mut best: Option<(&Seen, f64)> = None;
        for level in &candidates {
            for c in level {
                if taken[base.len()..]
                    .iter()
                    .any(|t| apart(t.hue, c.hue) < HUE_APART)
                {
                    continue;
                }
                let (near, score) = nearest(c, &taken);
                if near >= MIN_DISTANCE && best.is_none_or(|(_, s)| score > s) {
                    best = Some((c, score));
                }
            }
            if best.is_some_and(|(_, s)| s >= ENOUGH) {
                break;
            }
        }
        if widen && best.is_none_or(|(_, s)| s < WIDEN) {
            break;
        }
        let Some((c, _)) = best else { break };
        taken.push(seen(c.color));
    }
    if widen && taken.len() < base.len() + count {
        let candidates = anywhere(&all, bg, clear);
        let mut near: Vec<_> = candidates.iter().map(|c| nearest(c, &taken)).collect();
        while taken.len() < base.len() + count {
            let mut best = None;
            for (i, &(plain, score)) in near.iter().enumerate() {
                if plain >= MIN_DISTANCE && best.is_none_or(|(_, s)| score > s) {
                    best = Some((i, score));
                }
            }
            let Some((i, _)) = best else { break };
            let added = seen(candidates[i].color);
            for (n, c) in near.iter_mut().zip(&candidates) {
                let (plain, score) = nearest(c, std::slice::from_ref(&added));
                *n = (n.0.min(plain), n.1.min(score));
            }
            taken.push(added);
        }
    }
    taken[base.len()..].iter().map(|c| c.color).collect()
}
