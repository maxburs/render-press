//! Drawing in CSS pixels on plotters' SVG backend. The backend only takes
//! whole numbers, so the canvas draws at twice the size, for 1.5-pixel lines
//! and smooth curves, and the SVG's width and height are set back to CSS
//! pixels; its viewBox keeps the drawing's size. Text is measured with the
//! embedded font, and [`png`] draws it in that font, so it looks the same on
//! every machine.

pub(crate) mod font;

use plotters::prelude::{DrawingBackend, IntoFont, SVGBackend};
use plotters::style::text_anchor::{HPos, Pos, VPos};
use plotters::style::{Color, RGBColor, ShapeStyle, TextStyle};

use font::FAMILY;

const SCALE: f64 = 2.0;

/// Where a text's position is on the text.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Anchor {
    /// The left end, centered vertically.
    Left,
    /// The right end, centered vertically.
    Right,
    /// The middle of the top.
    Top,
}

pub(crate) struct Canvas<'a> {
    backend: SVGBackend<'a>,
}

/// An SVG `width` by `height` CSS pixels, painted by `paint`.
pub(crate) fn svg(width: u32, height: u32, paint: impl FnOnce(&mut Canvas)) -> String {
    let mut out = String::new();
    {
        let size = (width * SCALE as u32, height * SCALE as u32);
        let mut canvas = Canvas {
            backend: SVGBackend::with_string(&mut out, size),
        };
        paint(&mut canvas);
        canvas
            .backend
            .present()
            .expect("drawing to a string can't fail");
    }
    let header = format!(
        r#"<svg width="{}" height="{}" "#,
        width * SCALE as u32,
        height * SCALE as u32
    );
    assert!(
        out.starts_with(&header),
        "plotters starts the SVG as expected"
    );
    format!(
        r#"<svg width="{width}" height="{height}" stroke-linejoin="round" {}"#,
        &out[header.len()..]
    )
}

fn px(v: f64) -> i32 {
    (v * SCALE).round() as i32
}

fn stroke(color: RGBColor, width: f64) -> ShapeStyle {
    ShapeStyle {
        color: color.to_rgba(),
        filled: false,
        stroke_width: (width * SCALE).round() as u32,
    }
}

impl Canvas<'_> {
    pub(crate) fn rect(&mut self, from: (f64, f64), to: (f64, f64), color: RGBColor) {
        self.faded_rect(from, to, color, 1.0);
    }

    /// A rectangle you can see through: `opacity` 0 is clear and 1 solid.
    pub(crate) fn faded_rect(
        &mut self,
        from: (f64, f64),
        to: (f64, f64),
        color: RGBColor,
        opacity: f64,
    ) {
        let style = ShapeStyle {
            color: color.mix(opacity),
            filled: true,
            stroke_width: 0,
        };
        self.backend
            .draw_rect((px(from.0), px(from.1)), (px(to.0), px(to.1)), &style, true)
            .expect("drawing to a string can't fail");
    }

    pub(crate) fn line(&mut self, from: (f64, f64), to: (f64, f64), color: RGBColor, width: f64) {
        self.backend
            .draw_line(
                (px(from.0), px(from.1)),
                (px(to.0), px(to.1)),
                &stroke(color, width),
            )
            .expect("drawing to a string can't fail");
    }

    /// A polyline, without the points that wouldn't change how it looks.
    pub(crate) fn path(&mut self, points: &[(f64, f64)], color: RGBColor, width: f64) {
        let points = thin(points.iter().map(|&(x, y)| (px(x), px(y))));
        self.backend
            .draw_path(points, &stroke(color, width))
            .expect("drawing to a string can't fail");
    }

    /// A polyline drawn as dashes `on` long, `off` apart.
    pub(crate) fn dashed(
        &mut self,
        points: &[(f64, f64)],
        (on, off): (f64, f64),
        color: RGBColor,
        width: f64,
    ) {
        for dash in dashes(points, on, off) {
            self.path(&dash, color, width);
        }
    }

    pub(crate) fn dot(&mut self, at: (f64, f64), radius: f64, color: RGBColor) {
        let style = ShapeStyle {
            color: color.to_rgba(),
            filled: true,
            stroke_width: 0,
        };
        self.backend
            .draw_circle(
                (px(at.0), px(at.1)),
                (radius * SCALE).round() as u32,
                &style,
                true,
            )
            .expect("drawing to a string can't fail");
    }

    pub(crate) fn text(
        &mut self,
        text: &str,
        at: (f64, f64),
        anchor: Anchor,
        size: f64,
        color: RGBColor,
    ) {
        let pos = match anchor {
            Anchor::Left => Pos::new(HPos::Left, VPos::Center),
            Anchor::Right => Pos::new(HPos::Right, VPos::Center),
            Anchor::Top => Pos::new(HPos::Center, VPos::Top),
        };
        let style = TextStyle::from((FAMILY, plotters_size(size * SCALE)).into_font())
            .color(&color)
            .pos(pos);
        self.backend
            .draw_text(text, &style, (px(at.0), px(at.1)))
            .expect("drawing to a string can't fail");
    }
}

/// The size to ask plotters for to get `size`: it writes a font size 1.24
/// times smaller than asked.
fn plotters_size(size: f64) -> f64 {
    let mut asked = size * 1.24;
    for _ in 0..4 {
        let written = asked / 1.24;
        if written == size {
            break;
        }
        asked = if written < size {
            asked.next_up()
        } else {
            asked.next_down()
        };
    }
    asked
}

/// Keeps, for each run of points in the same pixel column, the first, the
/// lowest, the highest and the last, which draw the same as all of them.
fn thin(points: impl Iterator<Item = (i32, i32)>) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::new();
    let mut run: Vec<(i32, i32)> = Vec::new();
    let flush = |run: &mut Vec<(i32, i32)>, out: &mut Vec<(i32, i32)>| {
        if run.is_empty() {
            return;
        }
        let low = run.iter().enumerate().min_by_key(|(_, p)| p.1).unwrap().0;
        let high = run.iter().enumerate().max_by_key(|(_, p)| p.1).unwrap().0;
        let mut keep = vec![0, low, high, run.len() - 1];
        keep.sort_unstable();
        keep.dedup();
        for i in keep {
            if out.last() != Some(&run[i]) {
                out.push(run[i]);
            }
        }
        run.clear();
    };
    for p in points {
        if run.last().is_some_and(|last| last.0 != p.0) {
            flush(&mut run, &mut out);
        }
        run.push(p);
    }
    flush(&mut run, &mut out);
    out
}

/// Cuts a polyline into dashes.
fn dashes(points: &[(f64, f64)], on: f64, off: f64) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    let mut dash = vec![];
    let (mut drawing, mut left) = (true, on);
    for w in points.windows(2) {
        let (mut from, to) = (w[0], w[1]);
        let mut length = (to.0 - from.0).hypot(to.1 - from.1);
        if drawing && dash.is_empty() {
            dash.push(from);
        }
        while length > left {
            let t = left / length;
            let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            if drawing {
                dash.push(at);
                out.push(std::mem::take(&mut dash));
            } else {
                dash.push(at);
            }
            length -= left;
            from = at;
            drawing = !drawing;
            left = if drawing { on } else { off };
        }
        left -= length;
        if drawing {
            dash.push(to);
        }
    }
    if dash.len() > 1 {
        out.push(dash);
    }
    out
}

/// An SVG as PNG bytes, drawn at twice its size.
pub(crate) fn png(svg: &str) -> Vec<u8> {
    let resolvers = resvg::usvg::Resolvers {
        font: &font::Embedded,
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default(), &resolvers)
        .expect("plotters writes valid SVG");
    let size = tree
        .size()
        .to_int_size()
        .scale_by(2.0)
        .expect("the chart has a size");
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size.width(), size.height()).expect("the chart has a size");
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(2.0, 2.0),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().expect("a pixmap encodes as PNG")
}
