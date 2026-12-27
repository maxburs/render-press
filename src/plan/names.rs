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

/// Named like when something happened, so clocks in it may be times of day:
/// `time`, `timestamp`, `ts`, `at`, `created_at`, `createdAt` or
/// `start_time`, but not `response_time`, which holds durations.
pub(crate) fn is_moment(name: &str) -> bool {
    match words(name).as_slice() {
        [one] => matches!(
            one.as_str(),
            "time" | "timestamp" | "ts" | "datetime" | "at"
        ),
        [first, time] if time == "time" => {
            matches!(first.as_str(), "start" | "end" | "stop" | "finish")
        }
        [_, .., at] => at == "at",
        [] => false,
    }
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
