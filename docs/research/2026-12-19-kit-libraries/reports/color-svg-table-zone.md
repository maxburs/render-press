# Report: libraries for color, SVG, tables and time zones

A research agent's report, 2026-12-19, on whether crates could replace the
rest of `src/kit/`: `color.rs`, `svg/`, `table.rs` and `zone.rs`. It read the
code at ace138a, crates.io, docs.rs and each crate's repository, and compiled
none of the candidates; the color comparison is a simulation it wrote, not a
run of the crates. Download figures are crates.io's 90-day counts ("90d") on
2026-12-19.

## Summary

1. **color.rs:** best candidates are `colorsys` 1.2.0 (`luminance`,
   `contrast_ratio`, `distance` and `Oklab` in f64, no required deps) or
   Linebender's `color` 0.3.3 (f32, no deps, same constants as ours).
   **Verdict: skip.** Pro: replaces about 45 of 65 lines. Con: `colorsys`
   gamut-maps Oklab→RGB instead of clamping, so `visible()` would pick
   different colors; `color` is f32; `palette` adds 4 crates and different
   luminance coefficients.
2. **svg/:** no crate replaces the glue, which exists because plotters takes
   integer coordinates. Two free finds:
   - `font::register()` and plotters' `ab_glyph` feature look dead for SVG
     output.
   - The kerning loop in `font::width` does nothing for Inter, which has no
     `kern` table, only GPOS. resvg (harfrust) applies that kerning when
     drawing, so measured and drawn widths can differ.

   Replacing plotters' SVG backend with an f64 SVG writer (the `svg` crate or
   `xmlwriter`) would remove about 85 lines of glue, but that replaces
   plotters itself and rewrites all 7 SVG snapshots.
3. **table.rs:** no crate helps. csv's serde path infers types, turning "007"
   into 7. csv's `Position::line()` counts from the previous record, so
   `line_at` is still needed. The JSON Lines crates are 4-line wrappers.
   **Verdict: keep.** One tiny gain: `indexmap`, already in the lock through
   serde_json, for the first-seen column map, about 6 lines.
4. **zone.rs:** jiff 1.1.1 already supplies everything it offers, and what's
   left is chart-specific. At most 5–10 lines could go. **Verdict: keep.**

**Recommendation:** add no dependency for any part. Two cheap cleanups, each
to be confirmed by a build and snapshot run: drop `font::register()` plus
plotters' `ab_glyph` feature, and decide whether to delete the no-op kerning
loop or measure with harfrust.

## Dependencies already in the lock

From `cargo tree --locked --offline`: `rgb` 0.8.53 (through resvg),
`num-traits` 0.2.19, `indexmap` 2.14.0 (through serde_json), `proc-macro2`,
`quote` and `syn` (through the derive crates), `harfrust` 0.16.2, `skrifa`
0.50.0, `read-fonts` and `xmlwriter` (all through usvg), and `ttf-parser`
0.25.1 (only through `owned_ttf_parser`, through ab_glyph).

## color.rs

**Our code.**
- `src/kit/color.rs:5-63` holds `linear`, `gamma`, `luminance`, `contrast`,
  `oklab`, `from_oklab` and `distance`.
- Only `contrast`, `distance`, `oklab` and `from_oklab` are used outside the
  file, all in `src/draw/theme.rs`. `luminance` is `pub` but unused elsewhere.
- `from_oklab` clamps each linear channel to 0..1, then gamma-encodes and
  rounds.
- `theme.rs`'s `visible()` bisects 24 times on that contrast and relies on
  the clamping.
- `tests/draw.rs:466-586` has its own f64 contrast check using
  0.2126/0.7152/0.0722 and asserts ≥ 3.0.

| Crate | Version, date | 90d / license | Maintenance | New crates in our lock |
|---|---|---|---|---|
| [palette](https://crates.io/crates/palette) | 0.7.7, 2026-08-02 | 36.4M, MIT OR Apache-2.0 | Pushed 2026-11-23; 49 open issues; MSRV 1.71 | With `default-features=false, features=["std"]`: `palette`, `palette_math`, `palette_derive` (proc-macro), `by_address`. Default features add `phf` and `approx`. |
| [color](https://crates.io/crates/color) (Linebender) | 0.3.3, 2026-05-05 | 16.3M, Apache-2.0 OR MIT | Pushed 2026-12-15 | 1 crate (75 KB, no required deps) |
| [colorsys](https://crates.io/crates/colorsys) | 1.2.0, 2026-12-07 | 212k, MIT | Pushed 2026-12-07; five releases in six days (0.8.0 on 12-02 through 1.2.0 on 12-07) | 1 crate (no required deps) |
| [oklab](https://crates.io/crates/oklab) | 1.1.2, 2024-09-01 | 61k, CC-PDDC | No release since 2024 | 1 crate plus `fast-srgb8`; `rgb` is already present |
| [contrast](https://crates.io/crates/contrast) | 0.1.1, 2025-05-31 | 9.5k, MIT OR Apache-2.0 | Single maintainer, on Codeberg | 1 crate; `rgb` and `num-traits` are already present |
| [perceive-color](https://crates.io/crates/perceive-color) | 0.1.1, 2026-11-09 | 22.6k, MIT OR Apache-2.0 | Created 2026-03; two releases | 1 crate (no required deps) |
| [csscolorparser](https://crates.io/crates/csscolorparser) / [colorgrad](https://crates.io/crates/colorgrad) | 0.9.2 (2026-11-19) / 0.9.0 (2026-09-28) | 20.7M / 270k | Active | `num-traits`; colorgrad adds `libm` |
| [wcag-contrast](https://crates.io/crates/wcag-contrast) | 0.1.1, 2026-06-22 | 98 downloads in total | Created 2026-06-21 | Not worth considering |

**Oklab constants, the main behavior risk.**
- Our `oklab` and `from_oklab` use Ottosson's original linear-sRGB↔Oklab
  matrices.
- `color`, `csscolorparser`, `oklab` and `perceive-color` use the same
  digits.
- `palette` uses them too for sRGB↔Oklab: it checks for Srgb and calls
  `linear_srgb_to_oklab` and `oklab_to_linear_srgb`
  ([palette/src/oklab.rs:281-325, 335-345](https://github.com/Ogeon/palette/blob/master/palette/src/oklab.rs)).
  Its XYZ-based matrices are only used for other RGB spaces.
- `colorsys` changed coefficients so white converts exactly
  ([ok/convert.rs in 1.2.0](https://docs.rs/crate/colorsys/1.2.0/source/src/ok/convert.rs)).
  The differences are at most about 4e-8, invisible against the 0.05
  distance threshold.

**Per candidate.**
- **`colorsys`**
  - Covers `Rgb::from([u8;3])`, `.luminance()` (0.2126/0.7152/0.0722),
    `.contrast_ratio()`, `.distance()` (Oklab Euclidean), `Oklab::from(&rgb)`
    and `.to_array()`.
  - Would replace `color.rs:5-63`, leaving a wrapper of about 20 lines.
  - Can't do what we need: `From<&Oklab> for Rgb` brings out-of-gamut colors
    into range by lowering chroma, the CSS Color 4 way
    ([ok/oklab/from.rs](https://docs.rs/crate/colorsys/1.2.0/source/src/ok/oklab/from.rs),
    [ok/gamut.rs](https://docs.rs/crate/colorsys/1.2.0/source/src/ok/gamut.rs)),
    and doesn't expose the conversion unclamped. `visible()` pushes
    lightness toward white or black and keeps chroma, which often leaves the
    gamut. We clamp per channel, so lines would get different hexes, though
    still ≥ 3:1, because the bisection measures the mapped color.
  - Its API changed several times this month.
- **`color`**
  - Covers `OpaqueColor<Srgb>::convert::<Oklab>()`, `relative_luminance()`
    (same constants,
    [color.rs:287-292](https://github.com/linebender/color/blob/main/color/src/color.rs)),
    `difference()` and `to_rgba8()`. No `contrast()`; two lines to write.
  - Everything is f32. The 24-step bisection would run in f32; the result is
    still rounded to u8, so it rarely matters, but a chosen byte could land
    within about 3e-7 of the 3.0 boundary and fail the tests' f64 `>= 3.0`
    check.
- **`palette`**
  - Covers `EuclideanDistance` for `Oklab`, `Wcag21RelativeContrast` on
    `Srgb<f64>`, and the conversions.
  - Its `relative_luminance` goes Rgb→Xyz→Luma using the primaries-derived
    matrix, whose Y row is about (0.21264, 0.71518, 0.07218), not WCAG's
    0.2126/0.7152/0.0722
    ([color_difference.rs](https://github.com/Ogeon/palette/blob/master/palette/src/color_difference.rs),
    [rgb.rs:1521-1532](https://github.com/Ogeon/palette/blob/master/palette/src/rgb/rgb.rs)).
  - Heavy use of generics.
- **`oklab`:** only `srgb_to_oklab` and `oklab_to_srgb`, about 20 of our
  lines; f32, an approximate cube root (max error 1.9e-7), CC-PDDC license.
- **`contrast`:** replaces `luminance` and `contrast`, about 8 lines. Its
  0.03928 threshold is the old WCAG value, but no u8 channel falls between
  0.03928 and 0.04045, so u8 results are the same.
- **`perceive-color`:** the same math as ours, but it exposes only Oklch,
  and its `suggest_foreground` is a different algorithm that can't replace
  `visible()`.
- **`csscolorparser` / `colorgrad`:** Oklab conversion only (f32), no
  luminance, contrast or distance; colorgrad is for gradients.

**Simulation.** Reimplementing `visible()` with WCAG's coefficients and with
palette's, over 450 (color, background) cases: the Light and Dark Modern
palettes, Tableau 10 and the 8 pure colors, on nine backgrounds from white to
black. One output differed: on `757575`, pure blue gave `7eddff` with WCAG's
coefficients and `7fddff` with palette's. The lowest contrast by the tests'
formula was 3.00018, so none fell below 3.0.

**Verdict.** Not worth a dependency. The 65 lines are standard formulas with
pinned expectations. `colorsys` changes colors, `color` changes precision,
and `palette` costs four crates and a coefficient change. If code must go,
`color` is the safest.

## svg/

**What plotters does,** from plotters-svg 0.3.7's `src/svg.rs`:
- `BackendCoord` is `(i32, i32)`, and stroke widths and circle radii are
  `u32` (`draw_line` at lines 211-233, `draw_circle` at 324-350). This forces
  the canvas to draw at twice the size and rewrite the SVG header
  (`src/kit/svg/mod.rs:33-66`).
- `draw_text` writes `font-size = size / 1.24` (line 410), which forces
  `plotters_size()`.
- Text output uses only size, family, anchor, color and style attributes, and
  reads no font data (lines 355-450). So `font::register()` and plotters'
  `ab_glyph` feature look unused for SVG.
- plotters 0.3.7 is from 2024-09-08: 80.5M 90d, MIT, repo pushed 2026-04-13,
  193 open issues.

**Text measuring.**
- ab_glyph's `kern_unscaled` reads only the legacy `kern` table
  ([owned_ttf_parser preparse.rs:119-126](https://docs.rs/owned_ttf_parser/0.25.3/src/owned_ttf_parser/preparse.rs.html)).
- `assets/fonts/Inter-Regular.ttf` has the tables GDEF, GPOS, GSUB, OS/2,
  cmap, cvt, fpgm, gasp, glyf, head, hhea, hmtx, loca, maxp, name, post and
  prep. There's no `kern` table, so `width()` is a plain sum of advances.
- resvg shapes with harfrust, which applies GPOS kerning, when it draws. The
  difference wasn't measured.
- Option: measure with harfrust (0.16.2, 2026-11-27, MIT, 26.3M 90d) and
  skrifa's `FontRef`, both already in the lock through usvg, so measuring
  would match drawing. The cost is two direct dependencies that must track
  usvg's pre-1.0 versions, and label widths would shift, changing snapshots.
  Dropping ab_glyph would also remove `ab_glyph_rasterizer`,
  `owned_ttf_parser` and `ttf-parser`.
- No dedicated text-width crate is worth it; `cosmic-text` and `parley` are
  far heavier.

**resvg glue.**
- resvg's public API is `render` and `render_node` only, so the `Pixmap` and
  `encode_png` lines are the minimum.
- usvg's default resolver has no fonts, so a resolver is required. Its
  `FontdbResolver`, behind the `fontdb` feature, needs the `fontdb` crate
  and is no simpler than our 15-line resolver.

**Writing SVG without plotters** (out of scope for this question):
- `svg` 0.18.0 (2024-09-27, 2.27M 90d), or `xmlwriter` 0.1.0, already in the
  lock through usvg.
- It would remove the doubled canvas, the header rewrite, `plotters_size`
  and `dashes` (using `stroke-dasharray`): about 85 lines of glue, for a
  writer of about 60 lines. It would drop plotters, `plotters-backend` and
  `plotters-svg`.
- 7 of the 53 snapshots hold plotters-formatted SVG, so they'd change.
- `thin()` thins points by pixel column; `lttb` and `minmaxlttb` target a
  point count instead, so they don't fit.

**Verdict.** No crate removes this glue.

## table.rs

- csv's serde path calls `infer_deserialize`: "true"/"false" become bools,
  then integers and floats, else strings
  ([csv-1.4.0/src/deserializer.rs:202-224](https://docs.rs/crate/csv/1.4.0/source/src/deserializer.rs)).
  Reading rows into `serde_json::Value` would turn "007" into a number. CSV
  cells must stay text until type detection, so the code reads
  `StringRecord`s itself.
- `csv::Position::line()` is where the previous record ended, so a blank
  line before a record counts into it; `line_at` is still needed.
- `serde_json::Deserializer::into_iter` is already the streaming API we use.
  It accepts concatenated or multi-line values, a superset of JSON Lines.
- [jsonl](https://crates.io/crates/jsonl) 4.0.1 and
  [serde-jsonlines](https://crates.io/crates/serde-jsonlines) 0.7.0 only wrap
  it, more strictly. The faster parsers (`simd-json`, `sonic-rs`,
  `simd-csv`) bring their own value types and only help with large inputs.
- Nothing reads CSV, JSON and JSON Lines records alike without Arrow or
  Polars, which were ruled out in the
  [source layout RFC](../../../rfc/2026-12-19-source-layout/README.md#the-typed-table).
- A small tidy-up: `indexmap::IndexMap<String, Column>` for the first-seen
  column order would save about 6 lines and a linear lookup; indexmap is
  already in the lock.

**Verdict.** Keep.

## zone.rs

jiff 1.1.1 (2026-12-09; Unlicense OR MIT; 185.6M 90d) already does the heavy
lifting, and `zone.rs` already uses it.

| Our code | What jiff offers | Saves |
|---|---|---|
| `from_tz` | `TimeZone::try_system_with_tz_env` (already used); the rest is ours: empty `TZ`, the UTC fallback note, and naming a POSIX zone, which has no IANA name | 0 |
| `instant` | `to_ambiguous_timestamp(..).compatible()` (already used) | 0 |
| `day_start` | `Date::to_zoned_datetime` gives the first instant of the date; our check for a skipped day, as in Samoa in 2011, has no jiff equivalent | 0 |
| `starts_day` | `start_of_day` is the same call; it can't flag the second of a repeated midnight, which ours catches | 0 |
| `abbreviations` | only `to_offset_info` and `following`, which we use | 0 |
| `named` | `DateTimeParser::parse_time_zone` parses IANA names, fixed offsets and POSIX strings | about 3–4 lines; it would also accept `-05:00` |
| the saved form | `jiff::fmt::serde::tz::required` serializes a `TimeZone` as a string, but our JSON is `{"name": …}` with a fallback, kept in snapshots | about 0 |

The tests hold about 90 of the 316 lines.

**Verdict.** Keep. At most about 5–10 lines, with no new dependency.

## Gaps

- The color comparison is a simulation, not a run of any crate. The
  `palette` clamping is read from its source.
- How much the kerning differs between ab_glyph and resvg wasn't measured.
- "plotters never reads font data for SVG" was read from the source, to be
  confirmed by a build and the snapshots.
