//! The names under a column chart's columns: level if they fit, and else
//! slanted, which keeps them whole under narrower columns.

use std::collections::HashSet;

use super::draw::{FONT, PAD, TICK};
use crate::draw::axes::apart;
use crate::draw::layout::{EDGE, LABEL_SHARE, Label};
use crate::kit::scene::{Anchor, font};

/// The angles names slant at, in degrees. Shallower is easier to read and
/// takes less height, and steeper fits under narrower columns.
const SHALLOWEST: u8 = 20;
const STEEPEST: u8 = 45;

/// How far apart the lines of slanted names must be to stay clear.
const LINE: f64 = 14.0;

/// How many columns apart a sequence is best named, so its numbers are round.
const ROUND: [usize; 8] = [1, 2, 5, 10, 20, 25, 50, 100];

pub(super) struct Names {
    /// The columns that are named, and their labels.
    pub(super) labels: Vec<(usize, Label)>,
    /// Where the plots start: further in if a slanted name needs the room.
    pub(super) left: f64,
    /// How much further down than level names these reach.
    pub(super) extra: f64,
    pub(super) warning: Option<&'static str>,
}

/// Places the names of columns under plots from `left` to the end of a chart
/// `width` wide, that end at `bottom`. Making room for slanted names keeps
/// columns at least `narrowest` wide, and takes at most `depth` more height
/// than level ones.
pub(super) fn place(
    names: &[&str],
    (left, bottom): (f64, f64),
    width: f64,
    narrowest: f64,
    depth: f64,
) -> Names {
    let (right, count) = (width - PAD, names.len());
    let slot = |left: f64| (right - left) / count as f64;
    let center = |i: usize, left: f64| left + (i as f64 + 0.5) * slot(left);
    let level = |i: usize, room: f64| {
        let at = (center(i, left), bottom + TICK);
        Label::new(names[i], at, Anchor::Top, FONT, room)
    };
    let placed = |labels, warning| Names {
        labels,
        left,
        extra: 0.0,
        warning,
    };
    let sequence = sequence(names);
    // A name at either end can be to the side of its column.
    let whole = |i: usize| {
        let mut label = level(i, f64::INFINITY);
        if !label.inside(width) {
            label.move_inside(width, PAD);
        }
        label
    };
    let whole: Vec<_> = (0..count).map(whole).collect();
    let longest = whole.iter().map(|label| label.width).fold(0.0, f64::max);

    // Whether a sequence is level depends on how long its names are, not on
    // how many there are.
    let three_fit = apart((right - left) / 3.0, longest, longest);
    let shown = choose(count, sequence.filter(|_| three_fit), |shown| {
        let clear = |a: &Label, b: &Label| apart(b.at.0 - a.at.0, a.width, b.width);
        shown.iter().all(|&i| whole[i].inside(width))
            && shown.is_sorted_by(|&a, &b| clear(&whole[a], &whole[b]))
    });
    if let Some(shown) = shown {
        let labels = shown.into_iter().map(|i| (i, whole[i].clone()));
        return placed(labels.collect(), None);
    }

    let readable = |room: f64| room >= font::width("M…", FONT);
    let level_room = slot(left) - 2.0;
    let least_slot = match sequence {
        Some(_) => narrowest,
        None => narrowest.max(LINE / f64::from(STEEPEST).to_radians().sin()),
    };
    let furthest = (right - count as f64 * least_slot).floor();
    // The names at an angle: all of them, or some if they're `thinned`.
    let slanted = |degrees: u8, thinned: Option<(i128, i128)>| {
        let (sin, cos) = f64::from(degrees).to_radians().sin_cos();
        let clear = |columns: usize, left: f64| columns as f64 * slot(left) * sin >= LINE - 0.01;
        // Making room on the left only narrows the columns, so this saves
        // measuring names at angles that can't fit.
        if thinned.is_none() && !clear(1, left) {
            return None;
        }
        let room = ((depth + FONT * (1.0 - cos)) / sin).min(width * LABEL_SHARE);
        if !readable(room) || room <= level_room {
            return None;
        }
        let label = |i: usize, at: (f64, f64), room: f64| {
            Label::new(names[i], at, Anchor::Slanted(degrees), FONT, room)
        };
        // How far left of its column's center each name reaches.
        let reach = |i: usize| {
            let long = match whole[i].width {
                fits if fits <= room => fits,
                _ => label(i, (0.0, 0.0), room).width,
            };
            long * cos + sin * FONT / 2.0
        };
        let reach: Vec<_> = (0..count).map(reach).collect();
        // Where the plots start, to make room on their left for these names. If
        // that's too far in, a steeper angle may fit them, and at the steepest
        // the ones on the left are shortened.
        let start = |shown: &[usize]| {
            let needed = shown.iter().map(|&i| {
                let along = (i as f64 + 0.5) / count as f64;
                (EDGE + reach[i] - along * right) / (1.0 - along)
            });
            let needed = needed.fold(left, f64::max).ceil();
            (needed <= furthest || degrees == STEEPEST).then(|| needed.min(furthest).max(left))
        };
        let shown = choose(count, thinned, |shown| {
            start(shown).is_some_and(|left| shown.is_sorted_by(|a, b| clear(b - a, left)))
        })?;
        let left = start(&shown)?;
        let labels = shown.into_iter().map(|i| {
            let x = center(i, left);
            let at = (x, bottom + TICK + cos * FONT / 2.0);
            let room = room.min((x - EDGE - sin * FONT / 2.0) / cos);
            (i, label(i, at, room))
        });
        let labels: Vec<_> = labels.collect();
        let mut lowest = bottom + TICK + FONT;
        for (_, label) in &labels {
            lowest = lowest.max(label.bounds().bottom);
        }
        Some(Names {
            left,
            extra: lowest - bottom - TICK - FONT,
            warning: repeats(&labels),
            labels,
        })
    };
    let shallowest =
        |thinned| (SHALLOWEST..=STEEPEST).find_map(|degrees| slanted(degrees, thinned));
    let names = shallowest(None).or_else(|| shallowest(Some(sequence?)));
    if let Some(names) = names {
        return names;
    }

    if !readable(level_room) {
        let warning = "category labels do not fit; use render barchart to read them";
        return placed(Vec::new(), Some(warning));
    }
    let labels: Vec<_> = (0..count).map(|i| (i, level(i, level_room))).collect();
    let warning = repeats(&labels);
    placed(labels, warning)
}

/// A warning if shortening has made some names the same.
fn repeats(labels: &[(usize, Label)]) -> Option<&'static str> {
    let mut seen = HashSet::new();
    let distinct = labels.iter().all(|(_, label)| seen.insert(&label.text));
    (!distinct)
        .then_some("some category labels repeat after shortening; use render barchart to read them")
}

/// Which of `count` columns to name: all of them if their names are `clear`
/// of each other, or else, as the rest can be worked out, the first and last
/// of a `sequence`, and every nth between them that's clear of those.
fn choose(
    count: usize,
    sequence: Option<(i128, i128)>,
    clear: impl Fn(&[usize]) -> bool,
) -> Option<Vec<usize>> {
    let all: Vec<_> = (0..count).collect();
    if clear(&all) {
        return Some(all);
    }
    let (number, step) = sequence?;
    let round = ROUND.into_iter().filter_map(|n| {
        let is_round = |i: &usize| (number + *i as i128 * step) % (n as i128 * step) == 0;
        Some(((0..n).find(is_round)?, n))
    });
    let last = count - 1;
    let every = |(first, n): (usize, usize)| -> Vec<usize> {
        let between = (first..last).step_by(n);
        let between = between.filter(|&i| i > 0 && clear(&[0, i, last]));
        [0].into_iter().chain(between).chain([last]).collect()
    };
    round
        .chain((1..count).map(|n| (0, n)))
        .map(every)
        .find(|shown| clear(shown))
}

/// The first number, and the step to the next, of names that differ only by
/// a number that goes up or down evenly, such as `shard-1`, `shard-2`,
/// `shard-3`.
fn sequence(names: &[&str]) -> Option<(i128, i128)> {
    let [first, second, .., last] = names else {
        return None;
    };
    let digit = |c: char| c.is_ascii_digit();
    let starts = (0..first.len()).filter(|&i| {
        first.is_char_boundary(i) && first[i..].starts_with(digit) && !first[..i].ends_with(digit)
    });
    starts.into_iter().find_map(|start| {
        let (before, rest) = first.split_at(start);
        let after = rest.trim_start_matches(digit);
        let number = |name: &str| {
            let digits = name.strip_prefix(before)?.strip_suffix(after)?;
            Some((i128::from(digits.parse::<u64>().ok()?), digits.len()))
        };
        let ((from, a), (next, _), (_, b)) = (number(first)?, number(second)?, number(last)?);
        // Numbers padded with zeros are as long at both ends.
        let (step, pad) = (next - from, a.min(b));
        let even = names.iter().enumerate().all(|(i, name)| {
            let number = from + i as i128 * step;
            *name == format!("{before}{number:0pad$}{after}")
        });
        (step != 0 && even).then_some((from, step))
    })
}

#[cfg(test)]
mod tests {
    use crate::charts::{Plan, Request, barchart, plan};
    use crate::draw::layout::Label;
    use crate::draw::{Height, Style};
    use crate::kit::scene::{Anchor, Scene};
    use crate::plan::Options;

    fn columns(names: &[String]) -> Plan {
        let rows: String = names.iter().map(|name| format!("{name},7\n")).collect();
        let table = crate::input::read(format!("name,runs\n{rows}").as_bytes()).unwrap();
        let request = Request::Columnchart(barchart::ColumnFlags::default());
        plan(table, &request, Options::default()).unwrap_or_else(|e| panic!("{}", e.message))
    }

    /// The names under a chart's columns.
    fn named(scene: &Scene) -> Vec<Label> {
        let mut labels = Label::drawn(scene);
        labels.retain(|label| {
            matches!(label.anchor, Anchor::Top | Anchor::Slanted(_)) && label.text != "name"
        });
        labels
    }

    #[test]
    fn only_names_that_neighbors_give_away_are_left_out() {
        let shown = |name: &dyn Fn(usize) -> String| {
            let names: Vec<_> = (0..60).map(name).collect();
            let (scene, warnings) = columns(&names).scene_with_warnings(&Style::saved());
            let labels = named(&scene);
            let left_out = warnings.iter().any(|w| w.contains("labels do not fit"));
            assert_eq!(labels.is_empty(), left_out, "{warnings:?}");
            labels.into_iter().map(|l| l.text).collect::<Vec<_>>()
        };
        for (name, round) in [
            (
                &(|i| format!("shard-{i}")) as &dyn Fn(usize) -> String,
                "shard-10",
            ),
            (&|i| format!("shard-{:03}", i + 95), "shard-110"),
            (&|i| format!("1.{}.0", i + 7), "1.20.0"),
            (&|i| format!("part {} of 60", i + 1), "part 10 of 60"),
            (&|i| format!("v{}", 90 - i), "v80"),
            (&|i| format!("bucket {}", i * 25), "bucket 250"),
        ] {
            let shown = shown(name);
            assert!(shown.contains(&round.to_string()), "{shown:?}");
            assert_eq!([&shown[0], &shown[shown.len() - 1]], [&name(0), &name(59)]);
            assert!(shown.len() >= 5 && shown.len() < 60, "{shown:?}");
        }
        for name in [
            // A gap, uneven steps, two numbers, uneven padding, and words.
            &(|i: usize| format!("shard-{}", i + i / 30)) as &dyn Fn(usize) -> String,
            &|i| format!("shard-{}", i * i),
            &|i| format!("shard-{i}-of-{}", i + 1),
            &|i| format!("shard-{}{i}", if i == 5 { "0" } else { "" }),
            &|i| format!("{}-{i}", if i % 2 == 0 { "even" } else { "odd" }),
        ] {
            assert_eq!(shown(name), Vec::<String>::new());
        }
    }

    /// Its first and last names are moved in from the image's sides if need
    /// be, and a round one that would touch them is left out.
    #[test]
    fn a_sequence_always_names_its_first_and_last() {
        let long = "integration-tests-shard";
        for (name, numbers, shown) in [
            (long, 0..30, vec![0, 10, 20, 29]),
            (long, 1..31, vec![1, 10, 20, 30]),
            (long, 1..17, vec![1, 5, 10, 16]),
            ("shard", 1..25, vec![1, 4, 6, 8, 10, 12, 14, 16, 18, 20, 24]),
        ] {
            let name = |i| format!("{name}-{i}");
            let names: Vec<_> = numbers.map(name).collect();
            let labels = named(&columns(&names).scene(&Style::saved()));
            let labels: Vec<_> = labels.into_iter().map(|l| l.text).collect();
            assert_eq!(labels, shown.into_iter().map(name).collect::<Vec<_>>());
        }
    }

    #[test]
    fn names_slant_only_as_steeply_as_they_need_to() {
        let angle = |count: usize, name: &dyn Fn(usize) -> String| {
            let names: Vec<_> = (0..count).map(name).collect();
            let labels = named(&columns(&names).scene(&Style::saved()));
            let mut angles = labels.iter().map(|label| match label.anchor {
                Anchor::Slanted(degrees) => degrees,
                _ => 0,
            });
            let first = angles.next().unwrap();
            assert!(angles.all(|angle| angle == first), "{labels:?}");
            first
        };
        let service = |i: usize| format!("service-{}-api", i * i);
        let angles = [4, 14, 26, 34, 37].map(|count| angle(count, &service));
        assert_eq!(angles[..2], [0, 20]);
        assert!(angles.is_sorted_by(|a, b| a < b), "{angles:?}");
        assert!(angles[4] <= 45, "{angles:?}");

        // Where some of a sequence are left out, the rest have the room.
        let long = |i| format!("integration-test-deployment-environment-shard-{i}");
        assert_eq!(angle(60, &long), 20);
    }

    /// The first name has the least room, as it reaches past its column's
    /// left.
    #[test]
    fn a_steeper_angle_is_better_than_a_shortened_first_name() {
        let names: Vec<_> = (0..90).map(|i| format!("service-{i}")).collect();
        let style = Style {
            width: 240,
            ..Style::saved()
        };
        let labels = named(&columns(&names).scene(&style));
        assert_eq!(labels[0].text, "service-0");
        assert_ne!(labels[0].anchor, Anchor::Slanted(super::SHALLOWEST));
    }

    #[test]
    fn a_sequence_leaves_no_names_out_if_they_all_fit() {
        let whole = |i| format!("integration-test-{i}-deployment-environment-alpha");
        let names: Vec<_> = (0..31).map(whole).collect();
        assert_eq!(named(&columns(&names).scene(&Style::saved())).len(), 31);

        let shortened = |i| format!("integration-test-deployment-environment-{i}");
        let names: Vec<_> = (0..32).map(shortened).collect();
        let style = Style {
            height: Height::Fill(384),
            ..Style::saved()
        };
        assert_eq!(named(&columns(&names).scene(&style)).len(), 32);
    }

    #[test]
    fn names_that_shorten_to_the_same_text_warn() {
        let end = "-was-using-when-they-first-signed-in-to-any-of-our-apps";
        for differ in ["middle", "end"] {
            let names: Vec<_> = ["ios", "android", "web", "tv", "watch"]
                .iter()
                .map(|name| match differ {
                    "middle" => format!("the-platform-that-each-user-of{end}-{name}{end}{end}"),
                    _ => format!("the-platform-that-each-user-of{end}-{name}"),
                })
                .collect();
            let (scene, warnings) = columns(&names).scene_with_warnings(&Style::saved());
            let labels = named(&scene);
            assert_eq!(labels.len(), 5);
            let repeat = warnings
                .iter()
                .any(|w| w.contains("repeat after shortening"));
            assert_eq!(repeat, differ == "middle", "{warnings:?}: {labels:?}");
        }
    }

    /// Whatever the size, names are inside the image and clear of each
    /// other, and each shows unless a warning says they don't, or it's one
    /// of a sequence. A set height is kept to.
    #[test]
    fn names_fit_any_width_and_height() {
        let long = "the-platform-that-each-user-was-using-when-they-first-signed-in";
        let words = |i: usize| {
            let word = ["api", "checkout-web", "identity-provider", long][i % 4];
            format!("{word}-{}", i * i)
        };
        let shards = |i: usize| format!("integration-tests-shard-{i}");
        let versions = |i: usize| format!("{long}-{}", i + 1);
        let kinds: [(&dyn Fn(usize) -> String, bool); 3] =
            [(&words, false), (&shards, true), (&versions, true)];
        let heights = [Height::Auto, Height::Fill(240), Height::AtMost(320)];
        for (name, sequence) in kinds {
            for count in [1, 3, 8, 20, 37, 60] {
                let plan = columns(&(0..count).map(name).collect::<Vec<_>>());
                for (width, height) in [240, 500, 800]
                    .into_iter()
                    .flat_map(|width| heights.map(|height| (width, height)))
                {
                    let style = Style {
                        width,
                        height,
                        ..Style::saved()
                    };
                    let (scene, warnings) = plan.scene_with_warnings(&style);
                    let labels = named(&scene);
                    let about = format!("{count} of {} at {width}, {height:?}", name(0));
                    let fit = !warnings.iter().any(|w| w.contains("labels do not fit"));
                    let least = match (fit, sequence) {
                        (false, _) => 0,
                        (true, true) => count.min(2),
                        (true, false) => count,
                    };
                    assert!(labels.len() >= least, "{} named: {about}", labels.len());
                    assert!(fit || !sequence, "{warnings:?}: {about}");
                    match height {
                        Height::Fill(h) => assert_eq!(scene.height, f64::from(h), "{about}"),
                        Height::AtMost(h) => assert!(scene.height <= f64::from(h), "{about}"),
                        Height::Auto => {}
                    }
                    let all = Label::drawn(&scene);
                    for (i, label) in all.iter().enumerate() {
                        let b = label.bounds();
                        let inside = label.inside(scene.width) && b.bottom <= scene.height;
                        assert!(inside, "{:?} is cut off: {about}", label.text);
                        for other in &all[..i] {
                            let (a, b) = (&label.text, &other.text);
                            assert!(!label.overlaps(other), "{a:?} overlaps {b:?}: {about}");
                        }
                    }
                }
            }
        }
    }
}
