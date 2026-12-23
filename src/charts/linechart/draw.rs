//! Draws a line chart plan: gives `draw::xy` what to lay out, then paints the
//! layout and its lines, cut where they leave the plot.

use super::plan::LinePlan;
use crate::draw::Style;
use crate::draw::layout::Area;
use crate::draw::theme::{self, Colors};
use crate::draw::xy::{Key, Layout, Looks, Xy, layout};
use crate::kit::color::Rgb;
use crate::kit::scene::{self as canvas, Canvas, Scene};
use crate::plan::xy::Line;

const LINE_WIDTH: f64 = 1.5;
const SWATCH: f64 = 16.0;

pub(crate) fn draw(plan: &LinePlan, warnings: &[String], style: &Style) -> Scene {
    let colors = theme::colors(style.theme);
    let (looks, layout) = place(plan, warnings, style, &colors);
    paint(plan, &looks, &layout, &colors)
}

/// How a plan's lines look, and where everything goes.
fn place<'a>(
    plan: &'a LinePlan,
    warnings: &[String],
    style: &Style,
    colors: &Colors,
) -> (Looks<'a>, Layout) {
    let looks = Looks::new(&plan.lines, &plan.y, &plan.panels, style.theme);
    let key = if plan.options.legend() {
        looks.legend(&plan.by, colors)
    } else {
        Key::default()
    };
    let runs = |l: &'a Line| {
        let runs = l.segments.iter().chain([&l.dots]);
        runs.map(|run| (l.measure, run.as_slice()))
    };
    let xy = Xy {
        x: &plan.x,
        y: &plan.y,
        panels: &plan.panels,
        axes: &plan.axes,
        points: plan.lines.iter().flat_map(runs).collect(),
        title: plan.options.title(),
        x_title: (plan.options).x_title(|| plan.x.title().unwrap_or("row").to_owned()),
    };
    let layout = layout(&xy, key, SWATCH, warnings, style);
    (looks, layout)
}

fn paint(plan: &LinePlan, looks: &Looks, layout: &Layout, colors: &Colors) -> Scene {
    let (width, height) = (layout.width, layout.height);
    let x = &layout.axis.x;
    canvas::scene(width as u32, height as u32, |c| {
        if let Some(background) = colors.background {
            c.rect((0.0, 0.0), (width, height), background);
        }
        layout.title.paint(c, colors.text);
        for (entry, at, label) in &layout.legend {
            swatch(c, *at, entry.color, entry.dash);
            label.paint(c, colors.text);
        }
        if let Some(title) = &layout.legend_title {
            title.paint(c, colors.text);
        }
        for panel in &layout.panels {
            let Area {
                left,
                top,
                right,
                bottom,
            } = panel.area;
            for (v, _) in &panel.ticks {
                let y = panel.y.map(*v);
                c.line((left, y), (right, y), colors.grid, 1.0);
            }
            for (_, label) in &layout.axis.ticks {
                let at = label.at.0;
                c.line((at, top), (at, bottom), colors.grid, 1.0);
            }
            c.line((left, top), (left, bottom), colors.axis, 1.0);
            c.line((left, bottom), (right, bottom), colors.axis, 1.0);
            for (_, label) in &panel.ticks {
                label.paint(c, colors.text);
            }
            if let Some(title) = &panel.title {
                title.paint(c, colors.text);
            }
        }
        for line in &plan.lines {
            let Some(panel) = looks.panel_of(line.measure).map(|p| &layout.panels[p]) else {
                continue;
            };
            let color = looks.color_of(line);
            let at = |p: &[f64; 2]| (x.map(p[0]), panel.y.map(p[1]));
            // Lines are cut where they leave the plot, which a range given
            // can leave points outside of. They're cut by value, so an
            // outlier far past the plot can't overflow a pixel.
            let band = panel.y.domain;
            let inside = |p: &&[f64; 2]| band.0 <= p[1] && p[1] <= band.1;
            for segment in &line.segments {
                if let [point] = segment.as_slice() {
                    if inside(&point) {
                        c.dot(at(point), 2.5, color);
                    }
                    continue;
                }
                let mut points: Vec<(f64, f64)> =
                    segment.iter().map(|p| (x.map(p[0]), p[1])).collect();
                if plan.steps {
                    points = step_after(&points);
                }
                let (runs, alone) = clip(&points, band, |a, b| panel.y.gap(a, b));
                for run in runs {
                    let run: Vec<(f64, f64)> =
                        run.into_iter().map(|(x, v)| (x, panel.y.map(v))).collect();
                    match looks.dash_of(line.measure) {
                        Some(dash) => c.dashed(&run, dash, color, LINE_WIDTH),
                        None => c.path(&run, color, LINE_WIDTH),
                    }
                }
                // A point on an end that the line only touches.
                for (x, v) in alone {
                    c.dot((x, panel.y.map(v)), 2.5, color);
                }
            }
            for dot in line.dots.iter().filter(inside).map(at) {
                c.dot(dot, 2.0, color);
            }
        }
        layout.axis.paint(c, colors);
        layout.warnings.paint(c, colors);
    })
}

fn swatch(c: &mut Canvas, (x, y): (f64, f64), color: Rgb, dash: Option<(f64, f64)>) {
    let points = [(x, y), (x + SWATCH, y)];
    match dash {
        Some(dash) => c.dashed(&points, dash, color, 2.0),
        None => c.path(&points, color, 2.0),
    }
}

/// Points for a step-after line: each value holds until the next point.
fn step_after(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(points.len() * 2);
    for w in points.windows(2) {
        out.push(w[0]);
        out.push((w[1].0, w[0].1));
    }
    out.extend(points.last());
    out
}

/// Points of a line, `(x, y)`.
type Points = Vec<(f64, f64)>;

/// The runs of a line of `(x, y)` points inside a band of y values, `(low,
/// high)`: a line that leaves the band and comes back is two runs. Points
/// inside are kept exactly, and a line leaves at the band's edge exactly; a
/// part that only touches the band isn't a run, but a point inside that no
/// run keeps, on an edge between parts outside, is returned on its own, to
/// be drawn as a dot. `gap(a, b)` is how far `b` is past `a` where the y
/// axis is even, which places the edges.
fn clip(
    points: &[(f64, f64)],
    (low, high): (f64, f64),
    gap: impl Fn(f64, f64) -> f64,
) -> (Vec<Points>, Points) {
    // Below the band, inside it, or above it.
    let side = |y: f64| {
        if y < low {
            -1
        } else if y > high {
            1
        } else {
            0
        }
    };
    let mut runs: Vec<Points> = Vec::new();
    // A repeated point, as a step between equal values gives, adds nothing
    // to a run and isn't alone.
    let mut points = points.to_vec();
    points.dedup();
    let mut in_run = vec![false; points.len()];
    for (i, w) in points.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let (sp, sq) = (side(p.1), side(q.1));
        if sp != 0 && sp == sq {
            continue;
        }
        // Where the segment crosses the edge at `y`, measured from its
        // nearer end so an outlier's size doesn't swamp it. Values whose
        // difference overflows are halved first.
        let half = if gap(p.1, q.1).is_finite() { 1.0 } else { 0.5 };
        let cross = |y: f64| {
            let span = gap(p.1 * half, q.1 * half);
            let from_p = gap(p.1 * half, y * half) / span;
            let from_q = gap(y * half, q.1 * half) / span;
            let x = if from_p <= from_q {
                p.0 + from_p * (q.0 - p.0)
            } else {
                q.0 - from_q * (q.0 - p.0)
            };
            (x, y)
        };
        let edge = |s: i32| if s < 0 { low } else { high };
        let a = if sp == 0 { p } else { cross(edge(sp)) };
        let b = if sq == 0 { q } else { cross(edge(sq)) };
        if a == b {
            continue;
        }
        in_run[i] |= sp == 0;
        in_run[i + 1] |= sq == 0;
        match runs.last_mut() {
            Some(run) if run.last() == Some(&a) => run.push(b),
            _ => runs.push(vec![a, b]),
        }
    }
    let alone = points
        .iter()
        .zip(&in_run)
        .filter(|(p, kept)| !**kept && side(p.1) == 0)
        .map(|(p, _)| *p)
        .collect();
    (runs, alone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charts::linechart::{Flags, Quantity};
    use crate::charts::{self, Plan, Request};
    use crate::draw::axes::Scale;
    use crate::draw::layout::Label;
    use crate::draw::{Height, Theme};
    use crate::kit::scene::Shape;
    use crate::plan::Options;

    /// A random table and flags: a few rows of dates, times or numbers with
    /// one to three measures or two series, some cells empty, and ranges that
    /// end on a value.
    fn random_chart(mut seed: u64) -> (String, Flags) {
        let mut next = |below: u64| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) % below
        };
        let (rows, x, series) = (1 + next(10), next(8), next(3) == 0);
        // Half of the sizes are too large to write out.
        let (x, size) = (x % 4, if x < 4 { 1.5 } else { 1.5e98 });
        let measures = if series { 1 } else { 1 + next(3) };
        let scales: Vec<i32> = (0..measures).map(|_| next(10) as i32 - 3).collect();
        let (irregular, negative) = (next(2) == 0, next(4) == 0);
        let mut data = ["day", "time", "size", "step"][x as usize].to_owned();
        for m in 0..measures {
            data += &format!(",m{m}");
        }
        data += if series { ",team\n" } else { "\n" };
        let (mut at, mut values) = (0, Vec::new());
        for row in 0..rows {
            at += if irregular { 1 + next(40) } else { 1 };
            data += &match x {
                0 => format!("2026-{:02}-{:02}", 1 + at / 28 % 12, 1 + at % 28),
                1 => format!("2026-03-01T{:02}:{:02}:00Z", at / 60 % 24, at % 60),
                2 => format!("{:e}", at as f64 * size),
                _ => format!("{}", at * 1000),
            };
            for scale in &scales {
                let size = next(1000) as f64 * 10f64.powi(*scale);
                let value = if negative && next(2) == 0 {
                    -size
                } else {
                    size
                };
                let empty = next(8) == 0;
                data += &if empty {
                    ",".to_owned()
                } else {
                    format!(",{value}")
                };
                if !empty {
                    values.push(value);
                }
            }
            data += match (series, row % 2) {
                (false, _) => "\n",
                (true, 0) => ",red\n",
                (true, _) => ",blue\n",
            };
        }
        let mut end = || match next(3) {
            0 if !values.is_empty() => {
                vec![Quantity::Number(values[next(values.len() as u64) as usize])]
            }
            _ => Vec::new(),
        };
        let (y_min, y_max) = (end(), end());
        let flags = Flags {
            y_min,
            y_max,
            y_log: next(3) == 0,
            x_log: x >= 2 && next(3) == 0,
            ..Default::default()
        };
        (data, flags)
    }

    /// How far `p` is from the line from `a` to `b`.
    fn distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length == 0.0 {
            0.0
        } else {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
        };
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    #[test]
    fn random_charts_label_their_axes_and_draw_every_point_in_range() {
        // Numbers no shorter in scientific notation, and one x near the
        // largest float.
        let known = ["x,y\n1234567894.5,1\n1234567899,2\n", "x,y\n-1.7e308,5\n"];
        let known = known.map(|data| (data.to_owned(), Flags::default()));
        let mut drawn = 0;
        // Making room for seed 1837's only x label takes several passes.
        let seeds = (0..300).chain([1837]);
        for (data, flags) in seeds.map(random_chart).chain(known) {
            let table = crate::input::read(data.as_bytes()).unwrap();
            let request = Request::Linechart(flags.clone());
            // Some ranges are backwards, or have no value a log scale shows.
            let Ok(Plan::Linechart(plan)) = charts::plan(table, &request, Options::default())
            else {
                continue;
            };
            drawn += 1;
            for (width, height) in [
                (240, Height::Auto),
                (400, Height::AtMost(120)),
                (800, Height::Auto),
                (1600, Height::Fill(416)),
            ] {
                let theme = Theme::Light;
                let style = Style {
                    theme,
                    width,
                    height,
                };
                let about = format!("at width {width}, {flags:?}\n{data}");
                let (looks, layout) = place(&plan, &[], &style, &theme::colors(theme));
                assert!(!layout.axis.ticks.is_empty(), "no x labels: {about}");
                for panel in &layout.panels {
                    assert!(panel.ticks.len() >= 2, "too few y labels: {about}");
                }
                let scene = draw(&plan, &[], &style);
                let labels = Label::drawn(&scene);
                for (i, a) in labels.iter().enumerate() {
                    for b in &labels[..i] {
                        assert!(
                            !a.bounds().overlaps(&b.bounds()),
                            "{:?} overlaps {:?}: {about}",
                            a.text,
                            b.text
                        );
                    }
                }
                for line in &plan.lines {
                    let panel = &layout.panels[looks.panel_of(line.measure).unwrap()];
                    let (min, max) = plan.y_range(line.measure);
                    let color = looks.color_of(line);
                    for p in line.segments.iter().flatten().chain(&line.dots) {
                        if min.is_some_and(|min| p[1] < min) || max.is_some_and(|max| p[1] > max) {
                            continue;
                        }
                        let at = (layout.axis.x.map(p[0]), panel.y.map(p[1]));
                        assert!(
                            (0.0..=f64::from(width)).contains(&at.0)
                                && (0.0..=scene.height).contains(&at.1),
                            "{p:?} is off the image: {about}"
                        );
                        let shown = scene.shapes.iter().any(|shape| match shape {
                            Shape::Dot {
                                at: dot, color: c, ..
                            } => *c == color && distance(at, *dot, *dot) < 1.0,
                            Shape::Path {
                                points, color: c, ..
                            } => {
                                *c == color
                                    && points.windows(2).any(|w| distance(at, w[0], w[1]) < 1.0)
                            }
                            _ => false,
                        });
                        assert!(shown, "{p:?} isn't drawn: {about}");
                    }
                }
            }
        }
        assert!(drawn > 200, "only {drawn} of the charts could be drawn");
    }

    fn linear(a: f64, b: f64) -> f64 {
        b - a
    }

    #[test]
    fn a_line_that_leaves_and_comes_back_is_two_runs() {
        let line = [(0.0, 5.0), (1.0, 15.0), (2.0, 5.0), (3.0, 1.0)];
        assert_eq!(
            clip(&line, (0.0, 10.0), linear).0,
            [
                vec![(0.0, 5.0), (0.5, 10.0)],
                vec![(1.5, 10.0), (2.0, 5.0), (3.0, 1.0)]
            ]
        );
    }

    #[test]
    fn a_line_crossing_the_band_keeps_the_part_inside() {
        assert_eq!(
            clip(&[(0.0, -10.0), (4.0, 30.0)], (0.0, 10.0), linear).0,
            [vec![(1.0, 0.0), (2.0, 10.0)]]
        );
    }

    #[test]
    fn steps_along_an_edge_stay_and_points_touching_it_are_left_alone() {
        // A step that runs along the band's edge is drawn.
        let along = [(0.0, 10.0), (1.0, 10.0), (1.0, 5.0)];
        assert_eq!(
            clip(&along, (0.0, 10.0), linear),
            (vec![along.to_vec()], vec![])
        );
        // A line that comes down to the edge and leaves keeps only the
        // point on it, as does one that comes up to the other edge.
        for touch in [
            [(0.0, 20.0), (1.0, 10.0), (2.0, 20.0)],
            [(0.0, -5.0), (1.0, 0.0), (2.0, -5.0)],
        ] {
            assert_eq!(clip(&touch, (0.0, 10.0), linear), (vec![], vec![touch[1]]));
        }
        // A step between equal values repeats a point, which isn't alone.
        let flat = [(0.0, 5.0), (1.0, 5.0), (1.0, 5.0)];
        assert_eq!(
            clip(&flat, (0.0, 10.0), linear),
            (vec![flat[..2].to_vec()], vec![])
        );
    }

    #[test]
    fn outliers_far_past_the_band_leave_its_edge_beside_the_point_inside() {
        // A point 1e20 above, or 1e308 below, still leaves a line from the
        // edge to the point inside, at nearly the point's x.
        for far in [1e20, -1e308] {
            let runs = clip(&[(0.0, far), (10.0, 0.5)], (0.0, 1.0), linear).0;
            let edge = if far > 0.0 { 1.0 } else { 0.0 };
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0][1], (10.0, 0.5));
            assert_eq!(runs[0][0].1, edge);
            assert!((runs[0][0].0 - 10.0).abs() < 1e-9);
        }
        // From one end of the floats to the other, it crosses the band in
        // the middle.
        let runs = clip(&[(0.0, -f64::MAX), (2.0, f64::MAX)], (-1.0, 1.0), linear).0;
        assert_eq!(runs, [vec![(1.0, -1.0), (1.0, 1.0)]]);
        // Values too small to halve still cross where they should.
        let tiny = 5e-324;
        let runs = clip(&[(0.0, 0.0), (1.0, 2.0 * tiny)], (0.0, tiny), linear).0;
        assert_eq!(runs, [vec![(0.0, 0.0), (0.5, tiny)]]);
    }

    #[test]
    fn a_log_axis_cuts_lines_where_their_logarithms_cross_its_ends() {
        let y = Scale {
            domain: (1.0, 10.0),
            range: (0.0, 1.0),
            log: true,
        };
        let log = |a, b| y.gap(a, b);
        let runs = clip(&[(0.0, 0.1), (1.0, 10.0)], (1.0, 1.0000000005), log).0;
        assert!((runs[0][0].0 - 0.5).abs() < 1e-6, "{runs:?}");
        // Values too close for their own logarithms to differ still cross
        // an end between them.
        let (below, above) = (999999.9999999999, 1000000.0000000001);
        let runs = clip(&[(0.0, below), (1.0, above)], (1e5, 1e6), log).0;
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0][0], (0.0, below));
        assert!(
            (runs[0][1].0 - 0.5).abs() < 0.01 && runs[0][1].1 == 1e6,
            "{runs:?}"
        );
    }
}
