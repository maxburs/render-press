//! Drawing in CSS pixels. A [`Canvas`] records shapes into a [`Scene`],
//! which [`Scene::svg`] writes as SVG and [`Scene::png`] draws with resvg.
//! Text is measured with the embedded [`font`], and drawn in it, so it looks
//! the same on every machine. The scene holds nothing specific to SVG, so
//! other painters can draw it.

pub(crate) mod font;
mod png;
mod svg;

pub use self::png::Compression;

use crate::kit::color::Rgb;

/// How many device pixels a PNG has to a CSS pixel. Paths are thinned, and
/// the ends of rectangles and lines snapped, to these pixels.
const SCALE: f64 = 2.0;

/// Where a text's position is on the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// The left end, centered vertically.
    Left,
    /// The right end, centered vertically.
    Right,
    /// The middle of the top.
    Top,
    /// The right end, centered on the line, of text that climbs to it at an
    /// angle of this many degrees.
    Slanted(u8),
}

/// One thing drawn, in CSS pixels.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// A filled rectangle between two corners: `opacity` 0 is clear and 1
    /// solid. [`Canvas`] puts the corners on device pixels, and PNGs rely on
    /// that: a thinner rectangle could vanish from one.
    Rect {
        from: (f64, f64),
        to: (f64, f64),
        color: Rgb,
        opacity: f64,
    },
    /// A straight line, `width` wide.
    Line {
        from: (f64, f64),
        to: (f64, f64),
        color: Rgb,
        width: f64,
    },
    /// Straight lines through `points`, `width` wide, with round joins.
    Path {
        points: Vec<(f64, f64)>,
        color: Rgb,
        width: f64,
    },
    /// A filled circle.
    Dot {
        at: (f64, f64),
        radius: f64,
        color: Rgb,
    },
    /// One line of text in the embedded font, `size` pixels high, with its
    /// `anchor` at `at`.
    Text {
        text: String,
        at: (f64, f64),
        anchor: Anchor,
        size: f64,
        color: Rgb,
    },
}

/// A drawing: its size in CSS pixels, and its shapes, in the order drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub width: f64,
    pub height: f64,
    pub shapes: Vec<Shape>,
}

/// Records what's drawn on it as shapes. It leaves out points that aren't
/// finite, which a scale over numbers too far apart can give, as SVG has no
/// way to write them.
pub(crate) struct Canvas {
    shapes: Vec<Shape>,
}

/// A scene `width` by `height` CSS pixels, painted by `paint`.
pub(crate) fn scene(width: u32, height: u32, paint: impl FnOnce(&mut Canvas)) -> Scene {
    let mut canvas = Canvas { shapes: Vec::new() };
    paint(&mut canvas);
    Scene {
        width: f64::from(width),
        height: f64::from(height),
        shapes: canvas.shapes,
    }
}

impl Canvas {
    pub(crate) fn rect(&mut self, from: (f64, f64), to: (f64, f64), color: Rgb) {
        self.faded_rect(from, to, color, 1.0);
    }

    /// A rectangle you can see through: `opacity` 0 is clear and 1 solid.
    pub(crate) fn faded_rect(
        &mut self,
        from: (f64, f64),
        to: (f64, f64),
        color: Rgb,
        opacity: f64,
    ) {
        if !(finite(from) && finite(to)) {
            return;
        }
        self.shapes.push(Shape::Rect {
            from: snap(from),
            to: snap(to),
            color,
            opacity,
        });
    }

    pub(crate) fn line(&mut self, from: (f64, f64), to: (f64, f64), color: Rgb, width: f64) {
        if !(finite(from) && finite(to)) {
            return;
        }
        self.shapes.push(Shape::Line {
            from: snap(from),
            to: snap(to),
            color,
            width,
        });
    }

    /// A polyline, without the points that wouldn't change how it looks.
    pub(crate) fn path(&mut self, points: &[(f64, f64)], color: Rgb, width: f64) {
        let points = if points.iter().all(|&p| finite(p)) {
            thin(points)
        } else {
            let finite: Vec<_> = points.iter().copied().filter(|&p| finite(p)).collect();
            thin(&finite)
        };
        self.shapes.push(Shape::Path {
            points,
            color,
            width,
        });
    }

    /// A polyline drawn as dashes `on` long, `off` apart.
    pub(crate) fn dashed(
        &mut self,
        points: &[(f64, f64)],
        (on, off): (f64, f64),
        color: Rgb,
        width: f64,
    ) {
        for dash in dashes(points, on, off) {
            self.path(&dash, color, width);
        }
    }

    pub(crate) fn dot(&mut self, at: (f64, f64), radius: f64, color: Rgb) {
        if !finite(at) {
            return;
        }
        self.shapes.push(Shape::Dot { at, radius, color });
    }

    pub(crate) fn text(
        &mut self,
        text: &str,
        at: (f64, f64),
        anchor: Anchor,
        size: f64,
        color: Rgb,
    ) {
        if !finite(at) {
            return;
        }
        self.shapes.push(Shape::Text {
            text: text.to_owned(),
            at,
            anchor,
            size,
            color,
        });
    }
}

fn finite((x, y): (f64, f64)) -> bool {
    x.is_finite() && y.is_finite()
}

/// A point moved to the nearest device pixel's corner, so edges don't fall
/// between pixels, which resvg takes longer to smooth.
fn snap((x, y): (f64, f64)) -> (f64, f64) {
    ((x * SCALE).round() / SCALE, (y * SCALE).round() / SCALE)
}

/// Keeps, for each run of more than four points in the same column of
/// device pixels, the first, the lowest, the highest and the last. They draw
/// the same as all of them, to within that column.
fn thin(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let column = |p: (f64, f64)| (p.0 * SCALE).round();
    let mut out: Vec<(f64, f64)> = Vec::new();
    for run in points.chunk_by(|a, b| column(*a) == column(*b)) {
        if run.len() <= 4 {
            out.extend_from_slice(run);
            continue;
        }
        let by_y = |a: &(usize, &(f64, f64)), b: &(usize, &(f64, f64))| a.1.1.total_cmp(&b.1.1);
        let low = run.iter().enumerate().min_by(by_y).map_or(0, |(i, _)| i);
        let high = run.iter().enumerate().max_by(by_y).map_or(0, |(i, _)| i);
        let mut keep = [0, low, high, run.len() - 1];
        keep.sort_unstable();
        for (n, &i) in keep.iter().enumerate() {
            if n == 0 || keep[n - 1] != i {
                out.push(run[i]);
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinning_keeps_each_columns_ends_and_extremes() {
        let points = [
            (0.0, 5.0),
            (0.1, 9.0),
            (0.2, 1.0),
            (0.15, 4.0),
            (0.1, 6.0),
            (3.0, 2.0),
        ];
        assert_eq!(
            thin(&points),
            [(0.0, 5.0), (0.1, 9.0), (0.2, 1.0), (0.1, 6.0), (3.0, 2.0)]
        );
    }

    #[test]
    fn short_runs_in_a_column_keep_every_point() {
        // A step: its corner shares a column with the points either side.
        let step = [(409.28, 28.0), (409.72, 28.0), (409.72, 277.0)];
        assert_eq!(thin(&step), step);
    }

    #[test]
    fn points_that_arent_finite_are_left_out() {
        let mut c = Canvas { shapes: Vec::new() };
        c.path(&[(0.0, 1.0), (f64::NAN, 2.0), (3.0, 4.0)], [0, 0, 0], 1.5);
        c.line((0.0, 0.0), (f64::INFINITY, 0.0), [0, 0, 0], 1.0);
        c.text("x", (f64::NAN, 0.0), Anchor::Left, 12.0, [0, 0, 0]);
        let Shape::Path { points, .. } = &c.shapes[0] else {
            panic!("{:?}", c.shapes[0]);
        };
        assert_eq!(points, &[(0.0, 1.0), (3.0, 4.0)]);
        assert_eq!(c.shapes.len(), 1);
    }

    #[test]
    fn rectangles_and_lines_snap_to_device_pixels_but_paths_dont() {
        let mut c = Canvas { shapes: Vec::new() };
        c.rect((0.3, 0.7), (10.2, 4.9), [0, 0, 0]);
        c.path(&[(0.3, 0.7), (10.2, 4.9)], [0, 0, 0], 1.5);
        assert_eq!(
            c.shapes[0],
            Shape::Rect {
                from: (0.5, 0.5),
                to: (10.0, 5.0),
                color: [0, 0, 0],
                opacity: 1.0
            }
        );
        let Shape::Path { points, .. } = &c.shapes[1] else {
            panic!("{:?}", c.shapes[1]);
        };
        assert_eq!(points, &[(0.3, 0.7), (10.2, 4.9)]);
    }
}
