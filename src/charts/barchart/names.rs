//! The names under a column chart's columns: level if they fit, and else
//! slanted, which keeps them whole under narrower columns.

use std::collections::HashSet;

use super::draw::{FONT, PAD, TICK};
use crate::draw::axes::apart;
use crate::draw::layout::{EDGE, LABEL_SHARE, Label, SLANT};
use crate::kit::scene::{Anchor, font};

/// How far apart columns must be for their slanted names to stay clear.
const SLANTED_SLOT: f64 = 20.0;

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
        (i, Label::new(names[i], at, Anchor::Top, FONT, room))
    };
    let placed = |labels, warning| Names {
        labels,
        left,
        extra: 0.0,
        warning,
    };
    let sequence = sequence(names);
    let whole: Vec<_> = (0..count).map(|i| level(i, f64::INFINITY).1).collect();
    let longest = whole.iter().map(|label| label.width).fold(0.0, f64::max);

    // Whether a sequence is level depends on how long its names are, not on
    // how many there are.
    let three_fit = apart((right - left) / 3.0, longest, longest);
    let shown = choose(
        count,
        sequence.filter(|_| three_fit),
        |i| whole[i].inside(width),
        |shown| {
            spaced(shown, |a, b| {
                apart((b - a) as f64 * slot(left), whole[a].width, whole[b].width)
            })
        },
    );
    if let Some(shown) = shown {
        let labels = shown.into_iter().map(|i| (i, whole[i].clone()));
        return placed(labels.collect(), None);
    }

    let readable = |room: f64| room >= font::width("M…", FONT);
    let level_room = slot(left) - 2.0;
    let room = ((depth + FONT) / SLANT - FONT).min(width * LABEL_SHARE);
    let slanted =
        |i: usize, at: (f64, f64), room: f64| Label::new(names[i], at, Anchor::Slanted, FONT, room);
    // How far left of its column's center each slanted name reaches.
    let reach = |i| SLANT * (slanted(i, (0.0, 0.0), room).width + FONT / 2.0);
    let reach: Vec<_> = (0..count).map(reach).collect();
    let least_slot = match sequence {
        Some(_) => narrowest,
        None => narrowest.max(SLANTED_SLOT),
    };
    let furthest = (right - count as f64 * least_slot).floor();
    // Where the plots start, to make room on their left for these names.
    let start = |shown: &[usize]| {
        let needed = shown.iter().map(|&i| {
            let along = (i as f64 + 0.5) / count as f64;
            (EDGE + reach[i] - along * right) / (1.0 - along)
        });
        let needed = needed.fold(left, f64::max).ceil();
        needed.min(furthest).max(left)
    };
    let clear = |shown: &[usize]| {
        let slot = slot(start(shown));
        spaced(shown, |a, b| (b - a) as f64 * slot >= SLANTED_SLOT - 0.01)
    };
    if readable(room)
        && room > level_room
        && let Some(shown) = choose(count, sequence, |_| true, clear)
    {
        let left = start(&shown);
        let labels = shown.into_iter().map(|i| {
            let x = center(i, left);
            let at = (x, bottom + TICK + SLANT * FONT / 2.0);
            let room = room.min((x - EDGE) / SLANT - FONT / 2.0);
            (i, slanted(i, at, room))
        });
        let labels: Vec<_> = labels.collect();
        let mut lowest = bottom + TICK + FONT;
        for (_, label) in &labels {
            lowest = lowest.max(label.bounds().bottom);
        }
        return Names {
            left,
            extra: lowest - bottom - TICK - FONT,
            warning: repeats(&labels),
            labels,
        };
    }

    if !readable(level_room) {
        let warning = "category labels do not fit; use render barchart to read them";
        return placed(Vec::new(), Some(warning));
    }
    let labels: Vec<_> = (0..count).map(|i| level(i, level_room)).collect();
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

/// Whether each column of `shown` is `clear` of the next.
fn spaced(shown: &[usize], clear: impl Fn(usize, usize) -> bool) -> bool {
    shown.windows(2).all(|pair| clear(pair[0], pair[1]))
}

/// Which of `count` columns to name: all of them if they're `inside` the
/// image and those shown are `clear` of each other, or else, as the rest can
/// be worked out, every nth of a `sequence`.
fn choose(
    count: usize,
    sequence: Option<(i128, i128)>,
    inside: impl Fn(usize) -> bool,
    clear: impl Fn(&[usize]) -> bool,
) -> Option<Vec<usize>> {
    let every = |(first, n): (usize, usize)| -> Vec<usize> {
        (first..count).step_by(n).filter(|&i| inside(i)).collect()
    };
    let all = every((0, 1));
    if all.len() == count && clear(&all) {
        return Some(all);
    }
    let (number, step) = sequence?;
    let round = ROUND.into_iter().filter_map(|n| {
        let is_round = |i: &usize| (number + *i as i128 * step) % (n as i128 * step) == 0;
        Some(((0..n).find(is_round)?, n))
    });
    let first = *all.first()?;
    round
        .chain((1..count).map(|n| (first, n)))
        .map(every)
        .find(|shown| shown.len() >= 2 && clear(shown))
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
            matches!(label.anchor, Anchor::Top | Anchor::Slanted) && label.text != "name"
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
        for (name, first) in [
            (
                &(|i| format!("shard-{i}")) as &dyn Fn(usize) -> String,
                "shard-0",
            ),
            (&|i| format!("shard-{:03}", i + 95), "shard-100"),
            (&|i| format!("1.{}.0", i + 7), "1.10.0"),
            (&|i| format!("part {} of 60", i + 1), "part 10 of 60"),
            (&|i| format!("v{}", 90 - i), "v90"),
            (&|i| format!("bucket {}", i * 25), "bucket 0"),
        ] {
            let shown = shown(name);
            assert_eq!(shown[0], first, "{shown:?}");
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
