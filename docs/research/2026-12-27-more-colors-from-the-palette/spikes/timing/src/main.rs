//! The recommended approach, the hybrid, in Rust, on `render`'s own color math,
//! to time it and see how much code it takes. With the okpalette and pastel
//! features, also times those crates on the same theme.
//!
//!   cargo run --release [--features okpalette,pastel]
//!
//! With a file from ../themes-for-rust.ts, prints the hybrid's colors for every
//! theme in it instead, to check them against the TypeScript. A second argument
//! of `matched` prints matched's.

use std::hint::black_box;
use std::time::Instant;

#[allow(dead_code)]
#[path = "../../../../../../src/kit/color.rs"]
mod color;
use color::{Rgb, contrast, distance, from_oklab, oklab};

mod derive;

fn main() {
    if let Some(path) = std::env::args().nth(1) {
        let widen = std::env::args().nth(2).is_none_or(|a| a != "matched");
        return every_theme(&std::fs::read_to_string(path).unwrap(), widen);
    }
    // Nord's background, then its blue, yellow, red, cyan, green and magenta.
    let bg = [0x2e, 0x34, 0x40];
    let six: [Rgb; 6] = [
        [0x81, 0xa1, 0xc1],
        [0xeb, 0xcb, 0x8b],
        [0xbf, 0x61, 0x6a],
        [0x88, 0xc0, 0xd0],
        [0xa3, 0xbe, 0x8c],
        [0xb4, 0x8e, 0xad],
    ];
    let hexes = |cs: &[Rgb]| {
        cs.iter()
            .map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let time = |name: &str, runs: u32, f: &mut dyn FnMut() -> Vec<Rgb>| {
        let colors = f();
        let start = Instant::now();
        for _ in 0..runs {
            black_box(f());
        }
        println!(
            "{name:<12} {:>9.3} ms  {}",
            start.elapsed().as_secs_f64() * 1e3 / f64::from(runs),
            hexes(&colors)
        );
    };
    time("matched", 1000, &mut || {
        derive::derive(black_box(&six), bg, six[2], six[4], 4, false)
    });
    time("hybrid", 1000, &mut || {
        derive::derive(black_box(&six), bg, six[2], six[4], 4, true)
    });
    time("  to 14", 1000, &mut || {
        derive::derive(black_box(&six), bg, six[2], six[4], 8, true)
    });
    println!(
        "closest pair among the six: {:.3}",
        (0..6)
            .flat_map(|i| (0..i).map(move |j| (i, j)))
            .map(|(i, j)| distance(six[i], six[j]))
            .fold(f64::MAX, f64::min)
    );

    #[cfg(feature = "okpalette")]
    {
        use okpalette::*;
        let colors = six.map(|[r, g, b]| Rgb8 { r, g, b });
        let back = |cs: Vec<Rgb8>| cs.into_iter().map(|c| [c.r, c.g, c.b]).collect::<Vec<_>>();
        time("okpalette", 20, &mut || {
            back(PaletteGenerator::new().extend(&colors, 10).unwrap())
        });

        // Held to the lightness and chroma the six span, and 3:1.
        let lch = colors.map(|c| c.to_oklab().to_oklch());
        let span = |f: fn(&Oklch) -> f32| {
            lch.iter()
                .map(f)
                .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ((l0, l1), (c0, c1)) = (span(|c| c.l), span(|c| c.c));
        let bounded = PaletteGenerator::new()
            .constraints(
                CandidateConstraints::default()
                    .with_lightness(LightnessRange::new(l0, l1).unwrap())
                    .with_chroma(ChromaRange::new(Some(c0), Some(c1)).unwrap()),
            )
            .backgrounds(
                [Rgb8 {
                    r: bg[0],
                    g: bg[1],
                    b: bg[2],
                }],
                BackgroundContrast::Wcag,
            )
            .unwrap()
            .colorblind_mode(ColorblindMode::RedGreen);
        time("  bounded", 20, &mut || {
            back(bounded.extend(&colors, 10).unwrap())
        });
    }
    #[cfg(feature = "pastel")]
    {
        let fixed: Vec<pastel::Color> = six
            .iter()
            .map(|&[r, g, b]| pastel::Color::from_rgb(r, g, b))
            .collect();
        time("pastel", 3, &mut || {
            let (colors, _) = pastel::distinct::distinct_colors(
                10,
                pastel::distinct::DistanceMetric::CIE76,
                fixed.clone(),
                &mut |_| {},
            );
            colors
                .iter()
                .map(|c| {
                    let c = c.to_rgba();
                    [c.r, c.g, c.b]
                })
                .collect()
        });
    }
}

fn every_theme(themes: &str, widen: bool) {
    let hex = |s: &str| [1, 3, 5].map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap());
    let themes: Vec<Vec<Rgb>> = themes
        .lines()
        .map(|l| l.split(' ').map(hex).collect())
        .collect();
    let start = Instant::now();
    let mut slowest = 0.0_f64;
    let made: Vec<Vec<Rgb>> = themes
        .iter()
        .map(|t| {
            let start = Instant::now();
            let colors = derive::derive(&t[3..], t[0], t[1], t[2], 13 - t.len(), widen);
            slowest = slowest.max(start.elapsed().as_secs_f64() * 1e3);
            colors
        })
        .collect();
    eprintln!(
        "{:.3} ms per theme, {slowest:.3} at most",
        start.elapsed().as_secs_f64() * 1e3 / themes.len() as f64
    );
    for colors in made {
        println!(
            "{}",
            colors
                .iter()
                .map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
