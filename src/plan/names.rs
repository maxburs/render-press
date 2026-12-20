//! What column names say about a column, for more than one chart.

/// Named like an identifier: `id`, `uuid`, `guid`, `*_id`, `*_uuid` or
/// `runId`. Identifiers are never plotted as values.
pub(crate) fn is_id(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(lower.as_str(), "id" | "uuid" | "guid")
        || lower.ends_with("_id")
        || lower.ends_with("_uuid")
        || name.strip_suffix("Id").is_some_and(|rest| {
            rest.ends_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Named like a time: `time`, `timestamp`, `date`, `datetime`, `ts`, or
/// ending in `_at`, `_time`, `_date` or `_ts`.
pub(crate) fn is_time(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "time" | "timestamp" | "date" | "datetime" | "ts"
    ) || ["_at", "_time", "_date", "_ts"]
        .iter()
        .any(|end| lower.ends_with(end))
}

/// The lowercase words of a name, split at `_`, `-`, `.`, spaces and
/// camelCase humps: `finishedAt` and `finished_at` are both `finished`, `at`.
pub(crate) fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut previous_lower = false;
    for c in name.chars() {
        if !c.is_alphanumeric() {
            out.extend((!word.is_empty()).then(|| std::mem::take(&mut word)));
            previous_lower = false;
            continue;
        }
        if c.is_uppercase() && previous_lower {
            out.push(std::mem::take(&mut word));
        }
        previous_lower = c.is_lowercase() || c.is_ascii_digit();
        word.extend(c.to_lowercase());
    }
    out.extend((!word.is_empty()).then_some(word));
    out
}

pub(crate) fn has_word(name: &str, any: &[&str]) -> bool {
    words(name).iter().any(|w| any.contains(&w.as_str()))
}

/// Named like when something ends: `end`, `ended_at`, `finishedAt`,
/// `stop_time`, `until`, `completed_at`, `closed_at` or `resolved_at`.
pub(crate) fn is_end(name: &str) -> bool {
    has_word(
        name,
        &[
            "end",
            "ends",
            "ended",
            "ending",
            "finish",
            "finished",
            "stop",
            "stopped",
            "until",
            "complete",
            "completed",
            "done",
            "closed",
            "resolved",
        ],
    )
}

/// Named like when something starts: `start`, `started_at`, `beginTime`,
/// `since`, `created_at` or `opened_at`.
pub(crate) fn is_start(name: &str) -> bool {
    has_word(
        name,
        &[
            "start", "starts", "started", "starting", "begin", "began", "begins", "from", "since",
            "created", "opened",
        ],
    )
}

/// Named like when a state changed: `last_changed` or `changedAt`.
pub(crate) fn is_change(name: &str) -> bool {
    has_word(name, &["change", "changed", "changes"])
}

/// Named like a state: `state`, `status`, `result`, `outcome`, `conclusion`
/// or `health`, alone or in a longer name such as `build_status`.
pub(crate) fn is_state(name: &str) -> bool {
    has_word(
        name,
        &[
            "state",
            "status",
            "result",
            "outcome",
            "conclusion",
            "health",
        ],
    )
}

/// Nanoseconds in the unit a number column's name ends with, if it's named
/// like a duration: `duration_s`, `took_ms`, `elapsedSeconds` or `minutes`.
/// Units of one letter need a word before them, so `s` alone isn't one.
pub(crate) fn duration_unit(name: &str) -> Option<f64> {
    let words = words(name);
    let last = words.last()?.as_str();
    let short = matches!(last, "s" | "h");
    if short && words.len() < 2 {
        return None;
    }
    Some(match last {
        "ns" | "nanos" | "nanosecond" | "nanoseconds" => 1.0,
        "us" | "µs" | "micros" | "microsecond" | "microseconds" => 1e3,
        "ms" | "millis" | "millisecond" | "milliseconds" => 1e6,
        "s" | "sec" | "secs" | "second" | "seconds" => 1e9,
        "min" | "mins" | "minute" | "minutes" => 60e9,
        "h" | "hr" | "hrs" | "hour" | "hours" => 3600e9,
        "day" | "days" => 86_400e9,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_at_separators_and_humps() {
        assert_eq!(words("finishedAt"), ["finished", "at"]);
        assert_eq!(words("last_changed"), ["last", "changed"]);
        assert_eq!(words("run2Id"), ["run2", "id"]);
    }

    #[test]
    fn end_start_and_state_names() {
        for name in ["end", "finished_at", "endTime", "stopped", "closed_at"] {
            assert!(is_end(name), "{name}");
        }
        for name in ["backend", "last_updated", "last_changed", "sender"] {
            assert!(!is_end(name), "{name}");
        }
        for name in ["started_at", "startTime", "created_at", "since"] {
            assert!(is_start(name), "{name}");
        }
        for name in ["state", "build_status", "jobResult", "conclusion"] {
            assert!(is_state(name), "{name}");
        }
        for name in ["statement", "stats", "restated"] {
            assert!(!is_state(name), "{name}");
        }
    }

    #[test]
    fn duration_units() {
        assert_eq!(duration_unit("duration_s"), Some(1e9));
        assert_eq!(duration_unit("tookMs"), Some(1e6));
        assert_eq!(duration_unit("elapsed_minutes"), Some(60e9));
        assert_eq!(duration_unit("ms"), Some(1e6));
        for name in ["s", "duration", "items", "status"] {
            assert_eq!(duration_unit(name), None, "{name}");
        }
    }

    #[test]
    fn id_names() {
        for name in [
            "id",
            "UUID",
            "run_id",
            "run_ID",
            "event_uuid",
            "runId",
            "run2Id",
        ] {
            assert!(is_id(name), "{name}");
        }
        for name in ["valid", "idle", "RUNID", "paid"] {
            assert!(!is_id(name), "{name}");
        }
    }

    #[test]
    fn time_names() {
        for name in [
            "date",
            "Timestamp",
            "started_at",
            "last_changed_ts",
            "run_date",
        ] {
            assert!(is_time(name), "{name}");
        }
        for name in ["dates", "format", "update"] {
            assert!(!is_time(name), "{name}");
        }
    }
}
