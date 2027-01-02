//! Units in column names: `took_ms` holds milliseconds, and `created_unix`
//! seconds since 1970. For names such as `ts_ms` and `start_ms`, the size of
//! the numbers says which of the two they are.

use std::collections::HashSet;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::datetime::{set_datetimes, unix_cell};
use super::number::number_cell;
use super::placeholder::is_placeholder;
use super::{Kind, TypedColumn, spelled};
use crate::kit::table::Column;
use crate::plan::Zone;
use crate::plan::names::{besides_start_or_end, is_end, is_length, is_start, words};
use crate::plan::units::Scale;

/// What a column's name says its numbers are, or for some names, their size.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Named {
    pub(crate) unit: Scale,
    /// The type `--type` takes for them, if they count from 1970-01-01 in
    /// UTC, so they're datetimes: `unix-ms`.
    unix: Option<&'static str>,
    /// The name without its unit, for a title that gives another: `took`.
    /// None if the name is only a unit, or a Unix time's.
    pub(crate) title: Option<String>,
    /// What a name with this ending may mean instead: `a minimum`.
    may_be: Option<&'static str>,
    since: Since,
}

/// What says whether a column's numbers count from 1970.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Since {
    /// Its name, whatever they are: `created_unix_ms` and `took_ms`.
    Name,
    /// Their size, or its name if that doesn't settle it: `ts_ms` and
    /// `start_ms`.
    SizeOrName,
    /// Their size, which isn't what its name says.
    Size,
}

/// A unit read from a name whose numbers may be something else, such as
/// `temp_min`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Doubt {
    /// `minutes`.
    read_as: String,
    /// `a minimum`.
    may_be: String,
    /// The type `--type` takes for the unit: `min`.
    unit: String,
    /// The type it takes if they're something else: `number`. Older plans have
    /// none for times of day.
    #[serde(deserialize_with = "other_or_datetime")]
    other: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<String>,
}

fn other_or_datetime<'de, D: Deserializer<'de>>(other: D) -> Result<String, D::Error> {
    let other: Option<String> = Option::deserialize(other)?;
    Ok(other.unwrap_or_else(|| "datetime".to_owned()))
}

impl Doubt {
    pub(super) fn value(
        read_as: &str,
        source: &str,
        may_be: &str,
        unit: &str,
        other: &str,
    ) -> Doubt {
        Doubt {
            read_as: read_as.to_owned(),
            may_be: may_be.to_owned(),
            unit: unit.to_owned(),
            other: other.to_owned(),
            source: Some(source.to_owned()),
        }
    }

    /// `temp_min was read as minutes, from its name, but may be a minimum.`
    /// and on a second line, the flags that settle it.
    pub(crate) fn warning(&self, column: &str) -> String {
        let Doubt {
            read_as,
            may_be,
            unit,
            other,
            source,
        } = self;
        // A name says what the column is, and values what they are.
        let subject = if source.is_some() { "they're" } else { "it's" };
        let source = source.as_deref().unwrap_or("from its name");
        let unit = spelled(column, unit);
        let other = spelled(column, other);
        format!(
            "{column} was read as {read_as}, {source}, but may be {may_be}.\n\
             If {subject} {read_as}, add {unit}; if not, {other}."
        )
    }
}

/// What separates a name's words, besides capitals.
const SEPARATORS: [char; 4] = ['_', '-', '.', ' '];

/// The units that are a whole name. Shorter ones alone may be something
/// else, such as `us`.
const ALONE: [&str; 11] = [
    "ms",
    "ns",
    "bytes",
    "nanoseconds",
    "microseconds",
    "milliseconds",
    "seconds",
    "minutes",
    "hours",
    "days",
    "weeks",
];

/// The words before a unit that make a rate, besides other units, as in
/// `requests_per_s`, `read_mb_s` and `wind_m_s`.
const RATES: [&str; 12] = [
    "per", "d", "week", "b", "mm", "cm", "m", "km", "ft", "mi", "ml", "l",
];

/// What gave a column its kind when its name didn't.
const BY_SIZE: &str = "from the size of its numbers";

/// 1,000 million seconds, in nanoseconds: as a Unix time, September 2001,
/// and as a duration, over 30 years.
const LONG: f64 = 1e18;

/// The Unix times from September 2001 to 2286, in nanoseconds: those with 10
/// digits in seconds.
const UNIX_TIMES: std::ops::Range<f64> = LONG..1e19;

impl Named {
    /// The unit a column's name gives its numbers, if it gives one.
    pub(crate) fn of(name: &str) -> Option<Named> {
        let length = is_length(name);
        let Some((unit, sure)) = unix_time(name) else {
            let mut named = Named::quantity(name)?;
            let moment = !length && (is_start(name) || is_end(name));
            if moment && unix_type(named.unit).is_some() {
                named.since = Since::SizeOrName;
            }
            return Some(named);
        };
        // In a longer unit, they're numbers: `ts_hour` is more often an hour
        // of the day than hours since 1970.
        let unix = Some(unix_type(unit)?);
        Some(Named {
            unit,
            unix,
            title: None,
            may_be: None,
            since: if sure || length {
                Since::Name
            } else {
                Since::SizeOrName
            },
        })
    }

    /// The same, but with the size of a column's numbers saying whether they
    /// count from 1970, if its name leaves that to them.
    ///
    /// Most of the numbers decide: Unix times if they're the size of recent
    /// ones, or durations if they're closer to 0. Any that could stand for a
    /// missing date don't count.
    pub(super) fn sized(self, name: &str, cells: &[Value]) -> Named {
        if self.since != Since::SizeOrName {
            return self;
        }
        let (mut numbers, mut times, mut durations) = (0, 0, 0);
        for cell in cells {
            let Some(nanos) = in_unit(cell, self.unit) else {
                continue;
            };
            if is_placeholder(cell, Some(self.unit)) {
                continue;
            }
            numbers += 1;
            times += usize::from(UNIX_TIMES.contains(&nanos));
            durations += usize::from(nanos.abs() < UNIX_TIMES.start);
        }
        if times * 2 > numbers {
            self.counting(name, true)
        } else if durations * 2 > numbers {
            self.counting(name, false)
        } else {
            self
        }
    }

    /// The same, but counting from 1970 or not as `unix` says.
    pub(super) fn counting(self, name: &str, unix: bool) -> Named {
        if unix == self.unix.is_some() {
            return self;
        }
        Named {
            unix: unix.then(|| unix_type(self.unit)).flatten(),
            title: Named::quantity(name)
                .filter(|_| !unix)
                .and_then(|named| named.title),
            since: Since::Size,
            ..self
        }
    }

    /// The unit of durations or sizes.
    fn quantity(name: &str) -> Option<Named> {
        // A lone `B` is bytes after a number, but not in a name.
        let named = |word| Some((word, Scale::named(word).filter(|_| word != "B")?));
        let (rest, (written, unit)) = match in_brackets(name) {
            Some((rest, word)) => (rest, named(word)?),
            None => last_word(name, named)?,
        };
        let rest = rest.trim_end_matches(SEPARATORS);
        let title = if rest.trim_start_matches(SEPARATORS).is_empty() {
            if !ALONE.iter().any(|word| word.eq_ignore_ascii_case(written)) {
                return None;
            }
            None
        } else {
            Some(without_in(rest).to_owned())
        };
        // `hour_of_day` is an hour, but `number_of_days` a duration.
        let singular = !written.ends_with(['s', 'S']);
        let no_unit = |word: &str| {
            let rate = RATES.iter().any(|rate| rate.eq_ignore_ascii_case(word));
            let part = singular && word.eq_ignore_ascii_case("of");
            (rate || part || Scale::named(word).is_some()).then_some(())
        };
        last_word(rest, no_unit).is_none().then_some(Named {
            unit,
            unix: None,
            title,
            may_be: may_be(written),
            since: Since::Name,
        })
    }

    /// The unit in a name whose numbers `--type` says are in `unit`, if it's
    /// the same.
    pub(super) fn confirmed(name: &str, unit: Scale) -> Option<Named> {
        Named::quantity(name).filter(|named| named.unit == unit)
    }

    /// The type `--type` takes to read numbers the same way: `ms`, or
    /// `unix-ms`.
    pub(super) fn type_name(&self) -> &'static str {
        self.unix.unwrap_or(self.unit.name)
    }

    /// The unit its numbers are Unix times in, if they are.
    pub(super) fn unix_times(&self) -> Option<Scale> {
        self.unix.map(|_| self.unit)
    }

    /// Whether the name leaves it to the numbers to say if they're Unix
    /// times, and they didn't.
    pub(super) fn is_open(&self) -> bool {
        self.since == Since::SizeOrName
    }

    /// How `--explain` says what the numbers are and what says so: `ms since
    /// 1970, from its name`.
    pub(super) fn given(&self, source: &str) -> String {
        let from = self.unix.map_or("", |_| " since 1970");
        format!("{}{from}, {source}", self.unit.name)
    }

    /// Reads the numbers of a column with this name.
    pub(super) fn read(&self, typed: &mut TypedColumn, cells: &[Value], zone: &Zone) {
        let unit = self.unit;
        let source = match self.since {
            Since::Size => BY_SIZE,
            Since::Name | Since::SizeOrName => "from its name",
        };
        typed.given = Some(self.given(source));
        typed.integers = false;
        if self.unix.is_some() {
            typed.kind = Kind::Datetime;
            let parsed = cells.iter().map(|c| unix_cell(c, unit)).collect();
            set_datetimes(typed, parsed, zone);
        } else {
            typed.kind = unit.kind;
            typed.values = cells.iter().map(|c| in_unit(c, unit)).collect();
        }
        if self.since == Since::Size {
            typed.caveats.doubt = self.doubt_size();
            return;
        }
        let is_long = |v: &&f64| **v >= LONG;
        let long = typed.values.iter().flatten().filter(is_long).count();
        let other = match unix_type(unit) {
            Some(unix) if typed.kind == Kind::Duration && long > typed.present / 2 => {
                // `start_s` may hold milliseconds.
                let likelier = unix_unit(cells.iter().filter_map(number_cell).collect());
                Some(("a Unix time", likelier.map_or(unix, |(_, unix)| unix)))
            }
            _ => self.may_be.map(|may_be| (may_be, "number")),
        };
        typed.caveats.doubt = other.map(|(may_be, other)| Doubt {
            read_as: unit.words().to_owned(),
            may_be: may_be.to_owned(),
            unit: self.type_name().to_owned(),
            other: other.to_owned(),
            source: None,
        });
    }

    /// What a column may be when the size of its numbers isn't what its name
    /// says.
    fn doubt_size(&self) -> Option<Doubt> {
        let durations = ("durations", self.unit.name);
        let times = ("Unix times", unix_type(self.unit)?);
        let (read_as, other) = match self.unix {
            Some(_) => (times, durations),
            None => (durations, times),
        };
        Some(Doubt::value(
            read_as.0, BY_SIZE, other.0, read_as.1, other.1,
        ))
    }

    /// If more of a Unix time's numbers are out of a datetime's range than
    /// in it, what they're likelier to be, and the type `--type` takes for
    /// it: another unit, or plain numbers.
    pub(super) fn likelier(
        &self,
        cells: &[Value],
        values: &[Option<f64>],
    ) -> Option<(&'static str, &'static str)> {
        self.unix?;
        let outside = cells.iter().zip(values).filter(|(_, v)| v.is_none());
        let outside: Vec<f64> = outside.filter_map(|(c, _)| number_cell(c)).collect();
        let inside = values.iter().flatten().count();
        (outside.len() > inside).then(|| unix_unit(outside).unwrap_or(("plain numbers", "number")))
    }
}

/// A cell that's a number in `unit`, in nanoseconds or bytes.
fn in_unit(cell: &Value, unit: Scale) -> Option<f64> {
    number_cell(cell)?;
    match cell {
        Value::String(s) => unit.of(s.trim()),
        _ => unit.of(&cell.to_string()),
    }
}

/// The unit each column's name gives its numbers, if it gives one. In a table
/// with `temp_max`, `temp_min` is a minimum, not minutes.
pub(super) fn units(columns: &[Column]) -> Vec<Option<Named>> {
    let names: HashSet<String> = columns.iter().map(|c| c.name.to_lowercase()).collect();
    let has_max = |name: &str| {
        let name = name.to_lowercase();
        let max = name
            .rsplit_once("min")
            .map(|(before, after)| format!("{before}max{after}"));
        max.is_some_and(|max| names.contains(&max))
    };
    let unit =
        |c: &Column| Named::of(&c.name).filter(|n| n.unit.name != "min" || !has_max(&c.name));
    columns.iter().map(unit).collect()
}

impl TypedColumn {
    /// The type that reads a column of plain numbers as Unix times, if most
    /// are the size of one, for a hint.
    pub(crate) fn unix_by_size(&self) -> Option<&'static str> {
        let numbers = (self.kind == Kind::Number).then(|| self.values.iter().flatten().copied());
        let (_, name) = unix_unit(numbers?.collect())?;
        Some(name)
    }

    /// Whether the size of its numbers says if they're Unix times.
    pub(crate) fn sized_by_numbers(&self) -> bool {
        let since = self.named.as_ref().map(|named| named.since);
        matches!(since, Some(Since::SizeOrName | Since::Size))
    }

    /// The type that reads its numbers as Unix times, if it's their size that
    /// says whether they are: `unix-ms`.
    pub(crate) fn unix_if_sized(&self) -> Option<&'static str> {
        let unit = self.named.as_ref()?.unit;
        unix_type(unit).filter(|_| self.sized_by_numbers())
    }

    /// The name without the unit at its end, if it has both: `took`.
    pub(crate) fn name_without_unit(&self) -> &str {
        let title = self.named.as_ref().and_then(|named| named.title.as_deref());
        title.unwrap_or(&self.name)
    }

    /// The unit to suggest for a column of plain numbers that may be
    /// durations: its name's, as in `ts_hour`, or milliseconds.
    pub(crate) fn likely_unit(&self) -> &'static str {
        let unit = stamp(&self.name).and_then(|(_, unit)| unit);
        unit.map_or("ms", |unit| unit.name)
    }
}

/// Whether a start and an end have the same name but for the words that say
/// so, and their units: `fwd_start_ns` and `fwd_end_ns`, but not
/// `cold_start_ms` and `end_to_end_ms`.
pub(crate) fn go_together(start: &str, end: &str) -> bool {
    let rest = |name: &str| {
        let without_unit = Named::quantity(name).and_then(|named| named.title);
        besides_start_or_end(without_unit.as_deref().unwrap_or(name))
    };
    rest(start) == rest(end)
}

/// Named like a time that's counted in a unit, such as `ts_ms`, `timestamp`
/// or `epoch`. Durations in it count from when something started.
pub(crate) fn is_stamp(name: &str) -> bool {
    stamp(name).is_some()
}

/// The unit of a name that says its numbers count from 1970: seconds, or the
/// one at its end. And whether the name is sure of it, as one with `unix` or
/// `epoch` is, but `ts_ms` isn't.
fn unix_time(name: &str) -> Option<(Scale, bool)> {
    match stamp(name)? {
        ("unix", unit) => Some((unit.or_else(|| Scale::named("s"))?, true)),
        (word, unit) => Some((unit?, word == "epoch")),
    }
}

/// The word that says a name is a time's, and the unit after it, if there's
/// one.
fn stamp(name: &str) -> Option<(&'static str, Option<Scale>)> {
    let named = |word: &str| match word.to_ascii_lowercase().as_str() {
        "nano" => Scale::named("ns"),
        _ => Scale::named(word).filter(|unit| unit.kind == Kind::Duration),
    };
    let bracketed = in_brackets(name).and_then(|(rest, word)| Some((rest, named(word)?)));
    let end = bracketed.or_else(|| last_word(name.trim_end_matches([')', ']']), named));
    let (before, unit) = end.map_or((name, None), |(before, unit)| (before, Some(unit)));
    let before = words(before);
    let before: Vec<&str> = before.iter().map(String::as_str).collect();
    let word = match before.as_slice() {
        [.., "unix"] | [.., "unix", "time" | "ts" | "timestamp" | "epoch"] => "unix",
        [.., "epoch"] => "epoch",
        [.., "ts" | "timestamp" | "date" | "at"] => "ts",
        _ => return None,
    };
    Some((word, unit))
}

/// The type `--type` takes for Unix times in a unit, if there's one.
fn unix_type(unit: Scale) -> Option<&'static str> {
    match unit.name {
        "s" => Some("unix"),
        "ms" => Some("unix-ms"),
        "us" => Some("unix-us"),
        "ns" => Some("unix-ns"),
        _ => None,
    }
}

/// The unit that puts most numbers in the years 1973 to 5138, as Unix times,
/// and the type `--type` takes for it.
pub(super) fn unix_unit(mut numbers: Vec<f64>) -> Option<(&'static str, &'static str)> {
    numbers.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    // The middle one, as the largest may be a mistake.
    let unit = Scale::named(match numbers.get(numbers.len() / 2)?.abs() {
        1e8..1e11 => "s",
        1e11..1e14 => "ms",
        1e14..1e17 => "us",
        1e17..1e20 => "ns",
        _ => return None,
    })?;
    Some((unit.words(), unix_type(unit)?))
}

/// What a name that ends in a unit most often means instead, for the units
/// that names end in by chance.
fn may_be(unit: &str) -> Option<&'static str> {
    match unit.to_ascii_lowercase().as_str() {
        "min" => Some("a minimum"),
        "h" => Some("a height"),
        "hr" => Some("a heart rate"),
        _ => None,
    }
}

/// What comes before the brackets at the end of a name, and what's in them:
/// `Duration ` and `ms`.
fn in_brackets(name: &str) -> Option<(&str, &str)> {
    let round = name.strip_suffix(')').map(|name| name.rsplit_once('('));
    round.or_else(|| name.strip_suffix(']').map(|name| name.rsplit_once('[')))?
}

/// The longest end of a name that starts a word and that `find` finds, with
/// what comes before it. This looks before the name is split into words, so
/// `heapMiB` ends in `MiB`, not `b`.
fn last_word<'a, T>(name: &'a str, find: impl Fn(&'a str) -> Option<T>) -> Option<(&'a str, T)> {
    let starts = name.char_indices().map(|(i, _)| i);
    let mut words = starts.filter(|&i| starts_word(name, i));
    words.find_map(|i| Some((&name[..i], find(&name[i..])?)))
}

/// Whether a word of a name starts at `i`: after a separator, or at a
/// capital. After another capital, that takes a longer word in lowercase,
/// so `TTLSeconds` has one, but `STATUS`, `GPUs` and `numVMs` don't.
fn starts_word(name: &str, i: usize) -> bool {
    let Some(before) = name[..i].chars().next_back() else {
        return true;
    };
    let mut word = name[i..].chars();
    let capital = word.next().is_some_and(char::is_uppercase);
    let next_lower = word.next().is_some_and(char::is_lowercase);
    SEPARATORS.contains(&before)
        || capital && (before.is_lowercase() || before.is_numeric())
        || capital && before.is_uppercase() && next_lower && word.next().is_some()
}

/// A name without an `in` at its end that follows another word:
/// `duration_in` is `duration`.
fn without_in(name: &str) -> &str {
    let is_in = |word: &str| word.eq_ignore_ascii_case("in").then_some(());
    let before = last_word(name, is_in).map(|(before, ())| before.trim_end_matches(SEPARATORS));
    before.filter(|before| !before.is_empty()).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name's unit, as `took (ms)`, with a `?` if it may be something else,
    /// or `unix-ms`.
    fn read(name: &str) -> String {
        let Some(named) = Named::of(name) else {
            return "none".to_owned();
        };
        let doubt = if named.may_be.is_some() { "?" } else { "" };
        let unit = named.unit.name;
        if let Some(unix) = named.unix {
            return unix.to_owned();
        }
        match named.title {
            Some(title) => format!("{title} ({unit}){doubt}"),
            None => format!("({unit}){doubt}"),
        }
    }

    #[test]
    fn names_that_end_in_a_unit() {
        for (name, unit) in [
            ("took_ms", "took (ms)"),
            ("took-ms", "took (ms)"),
            ("took.ms", "took (ms)"),
            ("took ms", "took (ms)"),
            ("TOOK_MS", "TOOK (ms)"),
            ("tookMs", "took (ms)"),
            ("p95Ms", "p95 (ms)"),
            ("durationSeconds", "duration (s)"),
            ("TTLSeconds", "TTL (s)"),
            ("wait_nsec", "wait (ns)"),
            ("wait_nanos", "wait (ns)"),
            ("wait_usec", "wait (us)"),
            ("wait_µs", "wait (us)"),
            ("wait_μs", "wait (us)"),
            ("wait_msec", "wait (ms)"),
            ("wait_secs", "wait (s)"),
            ("wait_mins", "wait (min)"),
            ("took_hour", "took (h)"),
            ("wait_hrs", "wait (h)"),
            ("age_days", "age (day)"),
            ("number_of_days", "number_of (day)"),
            ("age_wk", "age (wk)"),
            ("age_weeks", "age (wk)"),
            ("ops_s", "ops (s)"),
            ("size_bytes", "size (B)"),
            ("size_kb", "size (kB)"),
            ("rss_kB", "rss (kB)"),
            ("heapMiB", "heap (MiB)"),
            ("RSSKiB", "RSS (KiB)"),
            ("disk_eib", "disk (EiB)"),
            ("Duration (ms)", "Duration (ms)"),
            ("Size [MB]", "Size (MB)"),
            ("time (s)", "time (s)"),
            ("duration_in_ms", "duration (ms)"),
            ("durationInMs", "duration (ms)"),
            ("Duration in (ms)", "Duration (ms)"),
            ("in_ms", "in (ms)"),
            ("response_time_ms", "response_time (ms)"),
            ("elapsed_time_ms", "elapsed_time (ms)"),
            ("process_start_time_seconds", "process_start_time (s)"),
        ] {
            assert_eq!(read(name), unit, "{name}");
        }
        for name in ALONE {
            assert!(read(name).starts_with('('), "{name}");
        }
    }

    #[test]
    fn names_that_may_end_in_something_else() {
        for (name, unit) in [
            ("temp_min", "temp (min)?"),
            ("took_min", "took (min)?"),
            ("Temp (min)", "Temp (min)?"),
            ("bbox_h", "bbox (h)?"),
            ("avg_hr", "avg (h)?"),
        ] {
            assert_eq!(read(name), unit, "{name}");
        }
    }

    #[test]
    fn names_with_no_unit() {
        for name in [
            // Only the unit.
            "s",
            "us",
            "min",
            "hour",
            "day",
            "kb",
            "h",
            "(s)",
            // Rates.
            "requests_per_s",
            "requestsPerSec",
            "MiBPerSec",
            "read_mb_s",
            "read_bytes_s",
            "read_b_s",
            "wind_m_s",
            "speed_km_h",
            "flow_ml_min",
            "rate_per_day",
            "Read MB (s)",
            // Part of a longer unit.
            "hour_of_day",
            "minuteOfHour",
            // The unit doesn't start a word.
            "rxpck/s",
            "timestamp/s",
            "Speed (m/s)",
            "items",
            "status",
            "STATUS",
            "ITEMS",
            "HOLIDAYS",
            "Monday",
            "GPUs",
            "numVMs",
            "p95ms",
            // These more often mean something else.
            "iso_week",
            "width_m",
            "hole_d",
            "plan_b",
            "plan_B",
            // Units too long for a Unix time.
            "ts_min",
            "ts_hour",
            "timestamp_h",
            "date_day",
            "Date (day)",
            "created_at_weeks",
            "epoch_days",
            "created_unix_min",
            "Created (unix days)",
            // Numbers, and not since 1970.
            "epoch",
            "epoch_time",
            "timestamp",
            "unix_socket_count",
            "duration",
            "",
        ] {
            assert_eq!(read(name), "none", "{name}");
        }
    }

    #[test]
    fn unix_times() {
        for (name, unit) in [
            ("created_unix", "unix"),
            ("unix_time", "unix"),
            ("ts_unix", "unix"),
            ("unixTimestamp", "unix"),
            ("unix_epoch", "unix"),
            ("ts_unix_ms", "unix-ms"),
            ("unix_time_us", "unix-us"),
            ("epoch_ms", "unix-ms"),
            ("epochMillis", "unix-ms"),
            ("timestamp_ms", "unix-ms"),
            ("Timestamp (ms)", "unix-ms"),
            ("Created At [ms]", "unix-ms"),
            ("Created (unix)", "unix"),
            ("Created (unix ms)", "unix-ms"),
            ("@timestamp_ms", "unix-ms"),
            ("TSMillis", "unix-ms"),
            ("ts_ms", "unix-ms"),
            ("created_at_ms", "unix-ms"),
            ("createdAtMs", "unix-ms"),
            ("process_timestamp_seconds", "unix"),
            ("startTimeUnixNano", "unix-ns"),
            ("time_unix_nano", "unix-ns"),
        ] {
            assert_eq!(read(name), unit, "{name}");
        }
    }
}
