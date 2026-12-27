//! The options of a chart on the x–y plane's axes: the y axis's title and
//! range, and log scales.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::plan::Error;
use crate::plan::types::Kind;
use crate::plan::units::{Quantity, Scale, Unit};
use crate::plan::xy::Measure;

/// The axes' options, as the plan keeps them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Axes {
    /// Names the y axis in place of its measures; empty leaves the title
    /// out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) y_title: Option<String>,
    #[serde(default, skip_serializing_if = "Ends::is_empty")]
    pub(crate) y_min: Ends,
    #[serde(default, skip_serializing_if = "Ends::is_empty")]
    pub(crate) y_max: Ends,
    /// Draw y on a log scale, except in bool panels.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) y_log: bool,
    /// Draw x on a log scale.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) x_log: bool,
}

/// The kinds of measure a range can be given for, as named in messages.
const KINDS: [(Kind, &str); 4] = [
    (Kind::Number, "numbers"),
    (Kind::Percent, "percents"),
    (Kind::Duration, "durations"),
    (Kind::Filesize, "file sizes"),
];

/// One end of the y range, given for each kind of measure: a number, a
/// duration in nanoseconds and a file size in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Ends {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) number: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) percent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) filesize: Option<f64>,
    /// A bare 0 was given, for every kind without a value of its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) zero: bool,
}

impl Ends {
    fn is_empty(&self) -> bool {
        *self == Ends::default()
    }

    /// The values of a flag, one for each kind; a bare 0 gives way to
    /// another number.
    fn new(chart: &'static str, flag: &str, values: &[Quantity]) -> Result<Ends, Error> {
        let error = |message: String| error(chart, message);
        let mut ends = Ends::default();
        for &value in values {
            if !value.value().is_finite() {
                return Err(error(format!(
                    "{flag} takes finite values, not {}",
                    value.value()
                )));
            }
            if value == Quantity::Number(0.0) {
                ends.zero = true;
                continue;
            }
            let (kind, v) = match value {
                Quantity::Number(v) => (Kind::Number, v),
                Quantity::Percent(v) => (Kind::Percent, v),
                Quantity::Duration(v) => (Kind::Duration, v),
                Quantity::Filesize(v) => (Kind::Filesize, v),
            };
            let slot = ends.slot(kind);
            if let Some(first) = *slot {
                let [first, v] = texts(kind, [first, v]);
                return Err(error(format!(
                    "{flag} takes one value for each kind of measure, but was given two {}: \
                     {first} and {v}",
                    plural(kind),
                )));
            }
            *slot = Some(v);
        }
        Ok(ends)
    }

    fn slot(&mut self, kind: Kind) -> &mut Option<f64> {
        match kind {
            Kind::Duration => &mut self.duration,
            Kind::Percent => &mut self.percent,
            Kind::Filesize => &mut self.filesize,
            _ => &mut self.number,
        }
    }

    /// The value given for a kind of measure, its own or a bare 0's. Bools
    /// keep false to true.
    pub(crate) fn get(&self, kind: Kind) -> Option<f64> {
        let ranged = KINDS.iter().any(|(k, _)| *k == kind);
        self.own(kind).or((ranged && self.zero).then_some(0.0))
    }

    /// The value given for a kind of measure itself, not by a bare 0.
    fn own(&self, kind: Kind) -> Option<f64> {
        match kind {
            Kind::Number => self.number,
            Kind::Percent => self.percent,
            Kind::Duration => self.duration,
            Kind::Filesize => self.filesize,
            _ => None,
        }
    }

    /// The values given, as `--explain` lists them.
    fn texts(&self) -> Vec<String> {
        let zero = self.zero.then(|| "0".to_owned());
        let own = KINDS
            .iter()
            .filter_map(|&(kind, _)| Some(text(kind, self.own(kind)?)));
        zero.into_iter().chain(own).collect()
    }
}

impl Axes {
    pub(crate) fn is_default(&self) -> bool {
        *self == Axes::default()
    }

    pub(crate) fn new(
        chart: &'static str,
        y_title: Option<&str>,
        (y_min, y_max): (&[Quantity], &[Quantity]),
        y_log: bool,
        x_log: bool,
    ) -> Result<Axes, Error> {
        let axes = Axes {
            y_title: y_title.map(str::to_owned),
            y_min: Ends::new(chart, "--y-min", y_min)?,
            y_max: Ends::new(chart, "--y-max", y_max)?,
            y_log,
            x_log,
        };
        // A range given for one kind is checked now. One that only bare
        // zeros give is checked once the chart's kinds are known.
        let given = |kind| axes.y_min.own(kind).is_some() || axes.y_max.own(kind).is_some();
        axes.check(chart, given)?;
        Ok(axes)
    }

    /// Checks the range of each kind `drawn` picks goes up and can be
    /// drawn.
    pub(crate) fn check(
        &self,
        chart: &'static str,
        drawn: impl Fn(Kind) -> bool,
    ) -> Result<(), Error> {
        let error = |message: String| error(chart, message);
        for (kind, _) in KINDS.into_iter().filter(|(kind, _)| drawn(*kind)) {
            for (flag, ends) in [("--y-min", &self.y_min), ("--y-max", &self.y_max)] {
                if let Some(v) = ends.get(kind)
                    && self.y_log
                    && v <= 0.0
                {
                    let v = if ends.own(kind).is_some() {
                        text(kind, v)
                    } else {
                        "0".to_owned()
                    };
                    return Err(error(format!(
                        "{flag} {v} isn't above 0, as a log scale needs"
                    )));
                }
            }
            let (Some(low), Some(high)) = (self.y_min.get(kind), self.y_max.get(kind)) else {
                continue;
            };
            let [min, max] = texts(kind, [low, high]);
            if low >= high {
                return Err(error(format!("--y-min {min} isn't below --y-max {max}")));
            }
            if !(high - low).is_finite() {
                return Err(error(format!(
                    "--y-min {min} and --y-max {max} are too far apart to draw"
                )));
            }
        }
        Ok(())
    }

    /// The range given for a kind of measure's panel, in `unit` if it has
    /// one.
    pub(crate) fn y_range(&self, kind: Kind, unit: Option<Unit>) -> (Option<f64>, Option<f64>) {
        let size = unit.map_or(1.0, Unit::size);
        let end = |ends: &Ends| ends.get(kind).map(|v| v / size);
        (end(&self.y_min), end(&self.y_max))
    }

    /// Whether every measure of a kind shares a panel: a `--y-max` for the
    /// kind sets each one's top, and a log scale shows each one's size, which
    /// is what splitting them by size gave them.
    pub(crate) fn one_panel(&self, kind: Kind) -> bool {
        self.y_log || self.y_max.get(kind).is_some()
    }

    /// Warnings about options that have nothing to apply to: a range end
    /// for a kind of measure no panel shows, a log scale for a chart of
    /// only bools, and a y title for more than one panel.
    pub(crate) fn warnings(&self, y: &[Measure], panels: usize) -> Vec<String> {
        let mut notes = Vec::new();
        for (flag, ends) in [("--y-min", &self.y_min), ("--y-max", &self.y_max)] {
            for (kind, name) in KINDS {
                if let Some(v) = ends.own(kind)
                    && y.iter().all(|m| m.kind() != kind)
                {
                    let v = text(kind, v);
                    let meant = (kind == Kind::Number).then(|| self.meant(ends, y));
                    notes.push(match meant.flatten() {
                        Some((column, words, unit)) => format!(
                            "{flag} {v} matches no panel; {column} is in {words}, so try \
                             {flag} {v}{unit}"
                        ),
                        None => format!("{flag} {v} matches no panel: the chart has no {name}"),
                    });
                }
            }
        }
        if self.y_log && !y.is_empty() && y.iter().all(|m| m.kind == Kind::Bool) {
            notes.push("--y-log matches no panel: the chart has only bools".to_owned());
        }
        if self.y_title.is_some() && panels > 1 {
            notes.push(format!(
                "left out --y-title, which names the y axis of a chart with one panel, not {panels}"
            ));
        }
        notes
    }

    /// The measure a bare number was likely meant for, and its unit in words
    /// and as written after a number, in a chart where it sets no
    /// duration's, file size's or percent's range: one named with its unit,
    /// else one drawn in the panel's, else a percent.
    fn meant<'a>(
        &self,
        ends: &Ends,
        y: &'a [Measure],
    ) -> Option<(&'a str, &'static str, &'static str)> {
        let mut open = y.iter().filter(|m| ends.own(m.kind()).is_none());
        let named = open.clone().find_map(named_unit);
        let scaled = named.or_else(|| {
            // A log scale's labels are each in their own unit.
            let unit = |m: &Measure| m.unit.filter(|_| !self.y_log);
            open.clone()
                .find_map(|m| Some((m.column.as_str(), Scale::named(unit(m)?.name())?)))
        });
        let scaled = scaled.map(|(column, unit)| (column, unit.words(), unit.name));
        scaled.or_else(|| {
            let percent = open.find(|m| m.kind() == Kind::Percent)?;
            Some((percent.column.as_str(), "percent", "%"))
        })
    }

    /// For a range that sets the numbers' panel, how to set that of a
    /// measure whose name has a unit, in case it was meant.
    pub(crate) fn hints(&self, y: &[Measure]) -> Vec<String> {
        if y.iter().all(|m| m.kind() != Kind::Number) {
            return Vec::new();
        }
        let hint = |(flag, ends): (&str, &Ends)| {
            let v = text(Kind::Number, ends.number?);
            let mut open = y.iter().filter(|m| ends.own(m.kind()).is_none());
            let (column, unit) = open.find_map(named_unit)?;
            Some(format!(
                "{flag} {v} is for the numbers; {column} is in {}, so for it, add {flag} {v}{}",
                unit.words(),
                unit.name
            ))
        };
        let flags = [("--y-min", &self.y_min), ("--y-max", &self.y_max)];
        flags.into_iter().filter_map(hint).collect()
    }

    /// The options given, as `--explain` lists them.
    pub(crate) fn explain(&self, out: &mut Map<String, Value>) {
        if let Some(title) = &self.y_title {
            out.insert("y_title".into(), json!(title));
        }
        for (name, ends) in [("y_min", &self.y_min), ("y_max", &self.y_max)] {
            if !ends.is_empty() {
                out.insert(name.into(), json!(ends.texts().join(", ")));
            }
        }
        for (name, log) in [("y_log", self.y_log), ("x_log", self.x_log)] {
            if log {
                out.insert(name.into(), json!(true));
            }
        }
    }
}

/// A measure's column and the unit in its name, if its values were read in
/// it.
fn named_unit(m: &Measure) -> Option<(&str, Scale)> {
    Some((&m.column, Scale::named(m.named.as_ref()?)?))
}

/// A value of a kind of measure, in the unit that suits it, such as `100`,
/// `1.5 s` or `10 MB`.
pub(crate) fn text(kind: Kind, v: f64) -> String {
    let [text] = texts(kind, [v]);
    text
}

/// Values of a kind of measure, in the one unit that suits the largest, or
/// a smaller one where that would take more than 3 decimals: `130 s`, not
/// `2.1666666666666665 min`. A value no unit writes in 3 decimals is exact
/// in the smallest. Numbers are as given.
fn texts<const N: usize>(kind: Kind, values: [f64; N]) -> [String; N] {
    if kind == Kind::Percent {
        return values.map(|v| format!("{}%", exact(v)));
    }
    let top = values.iter().map(|v| v.abs()).fold(0.0, f64::max);
    let (largest, units) = match kind {
        Kind::Duration => (Unit::for_duration(top), &Unit::DURATIONS[..]),
        Kind::Filesize => (Unit::for_filesize(top), &Unit::FILESIZES[..]),
        _ => return values.map(exact),
    };
    // `v` in `unit` to 3 decimals, if that reads back as `v`.
    let short = |v: f64, unit: Unit| {
        let rounded = exact((v / unit.size() * 1000.0).round() / 1000.0);
        let read = Quantity::parse(&format!("{rounded} {}", unit.name()));
        read.is_ok_and(|q| q.value() == v).then_some(rounded)
    };
    let smallest = units[units.len() - 1];
    units
        .iter()
        .skip_while(|&&u| u != largest)
        .find(|&&u| values.iter().all(|&v| short(v, u).is_some()))
        .map_or_else(
            || values.map(|v| format!("{} {}", exact(v / smallest.size()), smallest.name())),
            |&u| values.map(|v| format!("{} {}", short(v, u).unwrap_or_default(), u.name())),
        )
}

/// `v` as exactly as a float can say, with an exponent where it's very
/// large or small: `0.1`, `1e-323`.
fn exact(v: f64) -> String {
    if v == 0.0 || (1e-6..1e15).contains(&v.abs()) {
        format!("{v}")
    } else {
        format!("{v:e}")
    }
}

/// A panel's given ends, `min` and `max`, already in `unit`, for saying how
/// many of its points, `ys`, are past them. They have 4 significant digits,
/// keeping the integer part, or more where fewer would put a point on the
/// other side of an end or bring the ends together: `2.083 min`, but
/// `1.0001 s` and `1.0002 s` beside points at 1 s. Numbers without a unit
/// are exact.
pub(crate) fn ends_in_unit(
    ends: [Option<f64>; 2],
    ys: &[f64],
    unit: Option<Unit>,
) -> [Option<String>; 2] {
    match unit {
        Some(unit) => ends_in(ends, ys, unit, [unit, unit]),
        None => ends.map(|end| end.map(exact)),
    }
}

/// As `ends_in_unit`, for a log axis, which has no one unit: each end is in
/// the unit that suits it, as a linear axis would pick for it, such as
/// `4.722 min` for `283333333333` nanoseconds.
pub(crate) fn ends_in_own_units(
    ends: [Option<f64>; 2],
    ys: &[f64],
    unit: Option<Unit>,
) -> [Option<String>; 2] {
    let Some(unit) = unit else {
        return ends.map(|end| end.map(exact));
    };
    let own = |end: Option<f64>| {
        end.map_or(unit, |v| {
            let base = v.abs() * unit.size();
            if Unit::DURATIONS.contains(&unit) {
                Unit::for_duration(base)
            } else {
                Unit::for_filesize(base)
            }
        })
    };
    ends_in(ends, ys, unit, ends.map(own))
}

/// `ends` and `ys`, in `unit`, with each end written in its own unit in
/// `to`. The written ends are checked against `ys` and each other in
/// `unit`, and are written exactly in it where no rounding holds.
fn ends_in(ends: [Option<f64>; 2], ys: &[f64], unit: Unit, to: [Unit; 2]) -> [Option<String>; 2] {
    // The points nearest each end: below `min` and not, then above `max`
    // and not.
    let mut nearest = [None::<f64>; 4];
    let mut keep = |i: usize, v: f64, pick: fn(f64, f64) -> f64| {
        nearest[i] = Some(nearest[i].map_or(v, |n| pick(n, v)));
    };
    for &v in ys {
        if let Some(min) = ends[0] {
            if v < min {
                keep(0, v, f64::max);
            } else {
                keep(1, v, f64::min);
            }
        }
        if let Some(max) = ends[1] {
            if v > max {
                keep(2, v, f64::min);
            } else {
                keep(3, v, f64::max);
            }
        }
    }
    let [below, from_min, above, to_max] = nearest;
    // How many of `unit` each end's unit is.
    let scale = to.map(|to| to.size() / unit.size());
    let digits = |v: f64, digits: i32| {
        if v == 0.0 || !(1e-6..1e15).contains(&v.abs()) {
            return exact(v);
        }
        let decimals = (digits - 1 - v.abs().log10().floor() as i32).max(0) as usize;
        let fixed = format!("{v:.decimals$}");
        if fixed.contains('.') {
            fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            fixed
        }
    };
    // A written end read back in `unit`, by `Quantity::parse` where it's in
    // another, as a flag's value would be.
    let read = |i: usize, t: &str| -> Option<f64> {
        if to[i] == unit {
            return t.parse().ok();
        }
        let q = Quantity::parse(&format!("{t} {}", to[i].name())).ok()?;
        Some(q.value() / unit.size())
    };
    let true_of = |texts: &[Option<String>; 2]| {
        let mut back = [None::<f64>; 2];
        for i in 0..2 {
            if let (Some(text), Some(end)) = (&texts[i], ends[i]) {
                // An end that isn't 0 mustn't read as 0, which isn't on a
                // log axis.
                match read(i, text) {
                    Some(v) if v != 0.0 || end == 0.0 => back[i] = Some(v),
                    _ => return false,
                }
            }
        }
        let [low, high] = back;
        let low_holds = low.is_none_or(|end: f64| {
            below.is_none_or(|v| v < end) && from_min.is_none_or(|v| v >= end)
        });
        let high_holds = high.is_none_or(|end: f64| {
            above.is_none_or(|v| v > end) && to_max.is_none_or(|v| v <= end)
        });
        low_holds && high_holds && low.zip(high).is_none_or(|(low, high)| low < high)
    };
    (4..=17)
        .map(|n| std::array::from_fn(|i| ends[i].map(|v| digits(v / scale[i], n))))
        .find(true_of)
        .map_or_else(
            || ends.map(|end| end.map(|v| format!("{} {}", exact(v), unit.name()))),
            |texts: [Option<String>; 2]| {
                std::array::from_fn(|i| texts[i].as_ref().map(|t| format!("{t} {}", to[i].name())))
            },
        )
}

fn plural(kind: Kind) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("values", |(_, name)| name)
}

fn error(chart: &'static str, message: String) -> Error {
    Error {
        chart,
        message,
        help: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Quantity::{Duration, Filesize, Number};
    use serde_json::json;

    fn measures(kinds: &[Kind]) -> Vec<Measure> {
        let measure = |kind| json!({"column": "v", "kind": kind, "unit": null});
        let measures = kinds.iter().map(measure);
        measures
            .map(|m| serde_json::from_value(m).unwrap())
            .collect()
    }

    #[test]
    fn a_bare_zero_sets_the_kinds_without_a_value_of_their_own() {
        let axes = Axes::new(
            "linechart",
            None,
            (&[Number(0.0), Duration(1e9)], &[]),
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            axes.y_range(Kind::Duration, Some(Unit::Seconds)),
            (Some(1.0), None)
        );
        assert_eq!(axes.y_min.get(Kind::Number), Some(0.0));
        assert_eq!(axes.y_min.get(Kind::Duration), Some(1e9));
        assert_eq!(axes.y_min.get(Kind::Filesize), Some(0.0));
        assert_eq!(axes.y_min.get(Kind::Bool), None);
        // It gives way to another number, in either order.
        for values in [[Number(0.0), Number(5.0)], [Number(5.0), Number(0.0)]] {
            let axes = Axes::new("linechart", None, (&values, &[]), false, false).unwrap();
            assert_eq!(axes.y_min.get(Kind::Number), Some(5.0));
        }
        // And never warns of kinds the chart doesn't have.
        let zero = Axes::new("linechart", None, (&[Number(0.0)], &[]), false, false).unwrap();
        assert_eq!(
            zero.warnings(&measures(&[Kind::Bool]), 1),
            [] as [String; 0]
        );
        let five = Axes::new("linechart", None, (&[Number(5.0)], &[]), false, false).unwrap();
        assert_eq!(
            five.warnings(&measures(&[Kind::Bool]), 1),
            ["--y-min 5 matches no panel: the chart has no numbers"]
        );
    }

    #[test]
    fn values_are_written_in_a_unit_that_keeps_them_short() {
        assert_eq!(texts(Kind::Duration, [130e9, 125e9]), ["130 s", "125 s"]);
        assert_eq!(text(Kind::Duration, 150e9), "2.5 min");
        assert_eq!(text(Kind::Duration, 0.1), "0.1 ns");
        assert_eq!(text(Kind::Filesize, 1_500_000.0), "1.5 MB");
        assert_eq!(text(Kind::Filesize, 1_234_567.0), "1234.567 kB");
        assert_eq!(text(Kind::Number, 1.0 / 3.0), "0.3333333333333333");
        // A unit the value isn't in 3 decimals of is passed by, down to
        // the smallest, where it's exact.
        assert_eq!(
            text(Kind::Duration, 86_400_000_000_001.0),
            "86400000000.001 µs"
        );
        assert_eq!(
            texts(Kind::Duration, [2e9, 1e-323]),
            ["2000000000 ns", "1e-323 ns"]
        );
        // Values a few nanoseconds apart stay apart.
        assert_eq!(
            texts(
                Kind::Duration,
                [3_600_000_000_000_001.0, 3_600_000_000_000_002.0]
            ),
            ["3600000000000.001 µs", "3600000000000.002 µs"]
        );
        // An end in its axis's unit is rounded instead, but stays apart
        // from the other end and on its side of every point.
        let end = |v: f64, unit| ends_in_unit([Some(v), None], &[], unit)[0].clone();
        assert_eq!(
            end(2.0833333333333335, Some(Unit::Minutes)).unwrap(),
            "2.083 min"
        );
        assert_eq!(end(12345.678, Some(Unit::Seconds)).unwrap(), "12346 s");
        assert_eq!(
            end(-0.000123456, Some(Unit::Seconds)).unwrap(),
            "-0.0001235 s"
        );
        assert_eq!(end(1.0 / 3.0, None).unwrap(), "0.3333333333333333");
        let ends = [Some(1.0001), Some(1.0002)];
        assert_eq!(
            ends_in_unit(ends, &[1.0, 1.0003], Some(Unit::Seconds)),
            [Some("1.0001 s".to_owned()), Some("1.0002 s".to_owned())]
        );
        assert_eq!(
            ends_in_unit(ends, &[], Some(Unit::Seconds)),
            [Some("1.0001 s".to_owned()), Some("1.0002 s".to_owned())]
        );
        assert_eq!(
            ends_in_unit([Some(2.08334), None], &[2.0833], Some(Unit::Minutes)),
            [Some("2.08334 min".to_owned()), None]
        );
        // 1.235 s would put the point at 1.2347 s below it too.
        assert_eq!(
            ends_in_unit(
                [Some(1.23456), None],
                &[1.2, 1.2347, 1.9],
                Some(Unit::Seconds)
            ),
            [Some("1.2346 s".to_owned()), None]
        );
        assert_eq!(
            ends_in_unit(
                [None, Some(1.23444)],
                &[1.2, 1.2344, 1.9],
                Some(Unit::Seconds)
            ),
            [None, Some("1.2344 s".to_owned())]
        );
        // A log axis has no one unit, so each end gets the one that suits
        // it.
        let ns = Some(Unit::Nanoseconds);
        assert_eq!(
            ends_in_own_units([None, Some(283_333_333_333.0)], &[3e11], ns),
            [None, Some("4.722 min".to_owned())]
        );
        assert_eq!(
            ends_in_own_units([Some(1e5), Some(7.2e12)], &[], ns),
            [Some("100 µs".to_owned()), Some("2 h".to_owned())]
        );
        // Ends in different units still don't read the same, and are checked
        // against the points in nanoseconds.
        assert_eq!(
            ends_in_own_units([Some(999_990_000.0), Some(1_000_100_000.0)], &[], ns),
            [Some("999.99 ms".to_owned()), Some("1.0001 s".to_owned())]
        );
        let (below, min) = (150_000_000_000_001.0, 150_000_000_000_002.0);
        assert_eq!(
            ends_in_own_units([Some(min), None], &[below, min], ns),
            [Some("41.666666666667 h".to_owned()), None]
        );
        // Read back as a flag would be: `1.001 s` is 1,001,000,000 ns, which
        // isn't above it.
        assert_eq!(
            ends_in_own_units([None, Some(1_000_990_000.0)], &[1e9, 1_001_000_000.0], ns),
            [None, Some("1.00099 s".to_owned())]
        );
        assert_eq!(
            ends_in_own_units([None, Some(1e-323)], &[1.0, 2.0], ns),
            [None, Some("1e-323 ns".to_owned())]
        );
    }

    #[test]
    fn a_log_scale_on_a_chart_of_only_bools_warns() {
        let log = Axes::new("linechart", None, (&[], &[]), true, false).unwrap();
        assert_eq!(
            log.warnings(&measures(&[Kind::Bool, Kind::Bool]), 1),
            ["--y-log matches no panel: the chart has only bools"]
        );
        assert_eq!(
            log.warnings(&measures(&[Kind::Bool, Kind::Number]), 2),
            [] as [String; 0]
        );
    }

    #[test]
    fn each_kind_takes_one_value_and_a_range_that_goes_up() {
        let fails = |min: &[Quantity], max: &[Quantity]| {
            Axes::new("linechart", None, (min, max), false, false).unwrap_err()
        };
        let two = fails(&[Filesize(1e6), Filesize(2e6)], &[]);
        assert_eq!(
            two.message,
            "--y-min takes one value for each kind of measure, but was given two file sizes: \
             1 MB and 2 MB"
        );
        // A bare 0 sets the durations' top below their bottom.
        let up = fails(&[Duration(1e9)], &[Number(0.0)]);
        assert_eq!(up.message, "--y-min 1 s isn't below --y-max 0 s");
        assert!(
            Axes::new(
                "linechart",
                None,
                (&[Number(-5.0)], &[Number(-1.0), Duration(1e9)]),
                false,
                false,
            )
            .is_ok()
        );
        let wide = fails(&[Number(-1e308)], &[Number(1e308)]);
        assert!(wide.message.ends_with("are too far apart to draw"));
        let nan = fails(&[], &[Number(f64::NAN)]);
        assert_eq!(nan.message, "--y-max takes finite values, not NaN");
    }

    #[test]
    fn bare_zeros_at_both_ends_fail_only_for_a_kind_drawn() {
        let axes = Axes::new(
            "linechart",
            None,
            (&[Number(0.0), Number(-5.0)], &[Number(0.0), Duration(2e9)]),
            false,
            false,
        );
        let axes = axes.unwrap();
        assert!(
            axes.check("linechart", |kind| matches!(
                kind,
                Kind::Number | Kind::Duration
            ))
            .is_ok()
        );
        let sizes = axes
            .check("linechart", |kind| kind == Kind::Filesize)
            .unwrap_err();
        assert_eq!(sizes.message, "--y-min 0 B isn't below --y-max 0 B");
    }

    #[test]
    fn a_log_scale_needs_given_ends_above_0() {
        let log = |min: &[Quantity], max: &[Quantity]| {
            Axes::new("linechart", None, (min, max), true, false)
        };
        let below = log(&[Duration(-1e9)], &[]).unwrap_err();
        assert_eq!(
            below.message,
            "--y-min -1 s isn't above 0, as a log scale needs"
        );
        // A bare 0 fails only for a kind drawn, as it does without a log
        // scale.
        let zero = log(&[Number(0.0), Duration(1e6)], &[]).unwrap();
        assert!(
            zero.check("linechart", |kind| kind == Kind::Duration)
                .is_ok()
        );
        let numbers = zero
            .check("linechart", |kind| kind == Kind::Number)
            .unwrap_err();
        assert_eq!(
            numbers.message,
            "--y-min 0 isn't above 0, as a log scale needs"
        );
        assert!(log(&[Number(0.5)], &[Number(2.0)]).is_ok());
        // Measures of a kind then share one panel.
        assert!(log(&[], &[]).unwrap().one_panel(Kind::Number));
    }
}
