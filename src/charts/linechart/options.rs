//! The options only a line chart takes: the y axis's title and range, and
//! log scales.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::plan::Error;
use crate::plan::typed::Kind;
use crate::plan::units::{Quantity, Unit};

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
const KINDS: [(Kind, &str); 3] = [
    (Kind::Number, "numbers"),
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
    fn new(flag: &str, values: &[Quantity]) -> Result<Ends, Error> {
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
        y_title: Option<&str>,
        (y_min, y_max): (&[Quantity], &[Quantity]),
        y_log: bool,
        x_log: bool,
    ) -> Result<Axes, Error> {
        let axes = Axes {
            y_title: y_title.map(str::to_owned),
            y_min: Ends::new("--y-min", y_min)?,
            y_max: Ends::new("--y-max", y_max)?,
            y_log,
            x_log,
        };
        // A range given for one kind is checked now. One that only bare
        // zeros give is checked once the chart's kinds are known.
        let given = |kind| axes.y_min.own(kind).is_some() || axes.y_max.own(kind).is_some();
        axes.check(given)?;
        Ok(axes)
    }

    /// Checks the range of each kind `drawn` picks goes up and can be
    /// drawn.
    pub(crate) fn check(&self, drawn: impl Fn(Kind) -> bool) -> Result<(), Error> {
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

    /// Whether every number shares a panel: a number `--y-max` sets each
    /// one's top, and a log scale shows each one's size, which is what
    /// splitting them by size gave them.
    pub(crate) fn one_number_panel(&self) -> bool {
        self.y_log || self.y_max.get(Kind::Number).is_some()
    }

    /// Warnings about options that have nothing to apply to: a range end
    /// for a kind of measure no panel shows, a log scale for a chart of
    /// only bools, and a y title for more than one panel.
    pub(crate) fn warnings(&self, kinds: &[Kind], panels: usize) -> Vec<String> {
        let mut notes = Vec::new();
        for (flag, ends) in [("--y-min", &self.y_min), ("--y-max", &self.y_max)] {
            for (kind, name) in KINDS {
                if let Some(v) = ends.own(kind)
                    && !kinds.contains(&kind)
                {
                    notes.push(format!(
                        "{flag} {} matches no panel: the chart has no {name}",
                        text(kind, v)
                    ));
                }
            }
        }
        if self.y_log && !kinds.is_empty() && kinds.iter().all(|&k| k == Kind::Bool) {
            notes.push("--y-log matches no panel: the chart has only bools".to_owned());
        }
        if self.y_title.is_some() && panels > 1 {
            notes.push(format!(
                "left out --y-title, which names the y axis of a chart with one panel, not {panels}"
            ));
        }
        notes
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

/// A value of a kind of measure, in the unit that suits it, such as `100`,
/// `1.5 s` or `10 MB`.
pub(crate) fn text(kind: Kind, v: f64) -> String {
    let [text] = texts(kind, [v]);
    text
}

/// Values of a kind of measure, in the one unit that suits the largest.
fn texts<const N: usize>(kind: Kind, values: [f64; N]) -> [String; N] {
    let top = values.iter().map(|v| v.abs()).fold(0.0, f64::max);
    let unit = match kind {
        Kind::Duration => Some(Unit::for_duration(top)),
        Kind::Filesize => Some(Unit::for_filesize(top)),
        _ => None,
    };
    values.map(|v| in_unit(v / unit.map_or(1.0, Unit::size), unit))
}

/// A value already in `unit`, with its unit's name.
pub(crate) fn in_unit(v: f64, unit: Option<Unit>) -> String {
    match unit {
        Some(unit) => format!("{v} {}", unit.name()),
        None => format!("{v}"),
    }
}

fn plural(kind: Kind) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("values", |(_, name)| name)
}

fn error(message: String) -> Error {
    Error {
        chart: "linechart",
        message,
        help: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Quantity::{Duration, Filesize, Number};

    #[test]
    fn a_bare_zero_sets_the_kinds_without_a_value_of_their_own() {
        let axes = Axes::new(None, (&[Number(0.0), Duration(1e9)], &[]), false, false).unwrap();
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
            let axes = Axes::new(None, (&values, &[]), false, false).unwrap();
            assert_eq!(axes.y_min.get(Kind::Number), Some(5.0));
        }
        // And never warns of kinds the chart doesn't have.
        let zero = Axes::new(None, (&[Number(0.0)], &[]), false, false).unwrap();
        assert_eq!(zero.warnings(&[Kind::Bool], 1), [] as [String; 0]);
        let five = Axes::new(None, (&[Number(5.0)], &[]), false, false).unwrap();
        assert_eq!(
            five.warnings(&[Kind::Bool], 1),
            ["--y-min 5 matches no panel: the chart has no numbers"]
        );
    }

    #[test]
    fn a_log_scale_on_a_chart_of_only_bools_warns() {
        let log = Axes::new(None, (&[], &[]), true, false).unwrap();
        assert_eq!(
            log.warnings(&[Kind::Bool, Kind::Bool], 1),
            ["--y-log matches no panel: the chart has only bools"]
        );
        assert_eq!(
            log.warnings(&[Kind::Bool, Kind::Number], 2),
            [] as [String; 0]
        );
    }

    #[test]
    fn each_kind_takes_one_value_and_a_range_that_goes_up() {
        let fails = |min: &[Quantity], max: &[Quantity]| {
            Axes::new(None, (min, max), false, false).unwrap_err()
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
            None,
            (&[Number(0.0), Number(-5.0)], &[Number(0.0), Duration(2e9)]),
            false,
            false,
        );
        let axes = axes.unwrap();
        assert!(axes.check(|kind| kind != Kind::Filesize).is_ok());
        let sizes = axes.check(|kind| kind == Kind::Filesize).unwrap_err();
        assert_eq!(sizes.message, "--y-min 0 B isn't below --y-max 0 B");
    }

    #[test]
    fn a_log_scale_needs_given_ends_above_0() {
        let log = |min: &[Quantity], max: &[Quantity]| Axes::new(None, (min, max), true, false);
        let below = log(&[Duration(-1e9)], &[]).unwrap_err();
        assert_eq!(
            below.message,
            "--y-min -1 s isn't above 0, as a log scale needs"
        );
        // A bare 0 fails only for a kind drawn, as it does without a log
        // scale.
        let zero = log(&[Number(0.0), Duration(1e6)], &[]).unwrap();
        assert!(zero.check(|kind| kind == Kind::Duration).is_ok());
        let numbers = zero.check(|kind| kind == Kind::Number).unwrap_err();
        assert_eq!(
            numbers.message,
            "--y-min 0 isn't above 0, as a log scale needs"
        );
        assert!(log(&[Number(0.5)], &[Number(2.0)]).is_ok());
        // Numbers then share one panel.
        assert!(log(&[], &[]).unwrap().one_number_panel());
    }
}
