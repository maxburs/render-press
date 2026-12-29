//! Writes a scene as SVG, in CSS pixels.

use std::borrow::Cow;
use std::fmt::Write as _;

use super::font::FAMILY;
use super::{Anchor, Scene, Shape};
use crate::kit::color::Rgb;

impl Scene {
    /// The scene as SVG. Its text names only the font's family, so it's
    /// drawn in the embedded font by [`Scene::png`], but may come out wider
    /// or narrower in other viewers.
    pub fn svg(&self) -> String {
        self.write_svg(false)
    }

    /// The SVG that [`Scene::png`] draws. Rectangles are on whole pixels of
    /// the PNG, so it says not to smooth their edges, which is quicker. A
    /// browser may draw them smaller, where bars narrower than a pixel would
    /// disappear without smoothing.
    pub(super) fn svg_for_png(&self) -> String {
        self.write_svg(true)
    }

    fn write_svg(&self, crisp: bool) -> String {
        let mut out = String::with_capacity(64 * self.shapes.len() + 256);
        let (mut w, mut h) = (String::new(), String::new());
        num(&mut w, self.width);
        num(&mut h, self.height);
        let _ = writeln!(
            out,
            r#"<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg" stroke-linejoin="round" font-family="{FAMILY}">"#
        );
        for shape in &self.shapes {
            write_shape(shape, crisp, &mut out);
        }
        out.push_str("</svg>\n");
        out
    }
}

fn write_shape(shape: &Shape, crisp: bool, out: &mut String) {
    match shape {
        Shape::Rect {
            from,
            to,
            color,
            opacity,
        } => {
            out.push_str("<rect");
            attr(out, "x", from.0.min(to.0));
            attr(out, "y", from.1.min(to.1));
            attr(out, "width", (to.0 - from.0).abs());
            attr(out, "height", (to.1 - from.1).abs());
            if crisp {
                out.push_str(r#" shape-rendering="crispEdges""#);
            }
            attr(out, "fill-opacity", *opacity);
            color_attr(out, "fill", *color);
            out.push_str("/>\n");
        }
        Shape::Line {
            from,
            to,
            color,
            width,
        } => {
            out.push_str("<line");
            attr(out, "x1", from.0);
            attr(out, "y1", from.1);
            attr(out, "x2", to.0);
            attr(out, "y2", to.1);
            color_attr(out, "stroke", *color);
            attr(out, "stroke-width", *width);
            out.push_str("/>\n");
        }
        Shape::Path {
            points,
            color,
            width,
        } => {
            out.push_str(r#"<polyline fill="none""#);
            color_attr(out, "stroke", *color);
            attr(out, "stroke-width", *width);
            out.push_str(r#" points=""#);
            for (i, (x, y)) in points.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                num(out, *x);
                out.push(',');
                num(out, *y);
            }
            out.push_str("\"/>\n");
        }
        Shape::Dot { at, radius, color } => {
            out.push_str("<circle");
            attr(out, "cx", at.0);
            attr(out, "cy", at.1);
            attr(out, "r", *radius);
            color_attr(out, "fill", *color);
            out.push_str("/>\n");
        }
        Shape::Text {
            text,
            at,
            anchor,
            size,
            color,
        } => {
            // How far below `at` the baseline is: half an x-height for text
            // centered on it, and most of the font size for text hung from it.
            let (align, dy) = match anchor {
                Anchor::Left => ("start", "0.5ex"),
                Anchor::Right | Anchor::Slanted(_) => ("end", "0.5ex"),
                Anchor::Top => ("middle", "0.76em"),
            };
            out.push_str("<text");
            attr(out, "x", at.0);
            attr(out, "y", at.1);
            out.push_str(r#" dy=""#);
            out.push_str(dy);
            out.push_str(r#"" text-anchor=""#);
            out.push_str(align);
            out.push('"');
            attr(out, "font-size", *size);
            color_attr(out, "fill", *color);
            if let Anchor::Slanted(degrees) = *anchor {
                out.push_str(r#" transform="rotate("#);
                num(out, -f64::from(degrees));
                out.push(' ');
                num(out, at.0);
                out.push(' ');
                num(out, at.1);
                out.push_str(")\"");
            }
            out.push_str(">\n");
            escape(text, out);
            out.push_str("\n</text>\n");
        }
    }
}

/// ` name="v"`, with `v` written as [`num`] writes it.
fn attr(out: &mut String, name: &str, v: f64) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    num(out, v);
    out.push('"');
}

/// ` name="#RRGGBB"`.
fn color_attr(out: &mut String, name: &str, [r, g, b]: Rgb) {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"#");
    for byte in [r, g, b] {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out.push('"');
}

/// Writes `v` with at most two decimals, and no trailing zeros. Charts have
/// many shapes, so it writes digits without formatting floats.
fn num(out: &mut String, v: f64) {
    let hundredths = (v * 100.0).round();
    // Past 2^53 hundredths aren't whole numbers; the canvas leaves out
    // numbers that aren't finite.
    if !hundredths.is_finite() || hundredths.abs() >= 9e15 {
        let _ = write!(out, "{v}");
        return;
    }
    let hundredths = hundredths as i64;
    if hundredths < 0 {
        out.push('-');
    }
    let hundredths = hundredths.unsigned_abs();
    let _ = write!(out, "{}", hundredths / 100);
    match hundredths % 100 {
        0 => {}
        f if f % 10 == 0 => {
            let _ = write!(out, ".{}", f / 10);
        }
        f => {
            let _ = write!(out, ".{f:02}");
        }
    }
}

/// Escapes `text` for XML, as [`written`].
pub(super) fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(xml_char(c)),
        }
    }
}

/// `text` as the SVG holds it. XML can't hold most control characters, so
/// they become `�`. Text is measured this way too, to be as wide as resvg
/// draws it.
pub(super) fn written(text: &str) -> Cow<'_, str> {
    if text.chars().all(|c| xml_char(c) == c) {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.chars().map(xml_char).collect())
    }
}

fn xml_char(c: char) -> char {
    match c {
        '\t' | '\n' | '\r' => c,
        c if c < ' ' || c == '\u{fffe}' || c == '\u{ffff}' => '\u{fffd}',
        c => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_have_at_most_two_decimals() {
        let written = |v: f64| {
            let mut out = String::new();
            num(&mut out, v);
            out
        };
        assert_eq!(written(3.0), "3");
        assert_eq!(written(1.5), "1.5");
        assert_eq!(written(2.0 / 3.0), "0.67");
        assert_eq!(written(-1.05), "-1.05");
        assert_eq!(written(-0.001), "0");
        assert_eq!(written(1e20), "100000000000000000000");
    }

    #[test]
    fn only_a_pngs_rectangles_have_crisp_edges() {
        let scene = Scene {
            width: 10.0,
            height: 10.0,
            shapes: vec![Shape::Rect {
                from: (1.0, 1.0),
                to: (1.5, 9.0),
                color: [0, 0, 0],
                opacity: 1.0,
            }],
        };
        assert!(scene.svg_for_png().contains("crispEdges"));
        assert!(!scene.svg().contains("crispEdges"));
    }

    #[test]
    fn text_is_escaped_into_valid_xml() {
        let scene = Scene {
            width: 10.0,
            height: 10.0,
            shapes: vec![Shape::Text {
                text: "a<b & \"c\"\u{1}".into(),
                at: (0.0, 0.0),
                anchor: Anchor::Left,
                size: 12.0,
                color: [0, 0, 0],
            }],
        };
        let svg = scene.svg();
        assert!(
            svg.contains("\na&lt;b &amp; &quot;c&quot;\u{fffd}\n</text>"),
            "{svg}"
        );
        assert!(
            resvg::usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).is_ok()
        );
    }
}
