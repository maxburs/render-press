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

/// Named so that clocks in it are times of day: its last word is one for a
/// time, as in `start_time`, `Start Time` and `createdAt`, or its only word is
/// `start` or `end`, and it isn't named like a length of time.
pub(crate) fn has_times_of_day(name: &str) -> bool {
    let words = words(name);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let time = match words.as_slice() {
        ["start" | "end"] | [.., "time", "stamp"] | [_, .., "at"] => true,
        [.., last] => matches!(*last, "time" | "timestamp" | "date" | "datetime" | "ts"),
        [] => false,
    };
    time && !is_length(name)
}

/// Named like a length of time, so clocks in it are durations rather than
/// times of day: `took`, `elapsed`, `latency_p99`, `uptime`,
/// `response_time` or `time_to_merge`, but not `event_time` or
/// `wait_started`.
pub(crate) fn is_length(name: &str) -> bool {
    const LENGTHS: [&str; 22] = [
        "took",
        "elapsed",
        "duration",
        "durations",
        "dur",
        "latency",
        "lag",
        "delay",
        "wait",
        "waited",
        "uptime",
        "runtime",
        "ttl",
        "timeout",
        "interval",
        "period",
        "age",
        "lap",
        "spent",
        "length",
        "rtt",
        "ttfb",
    ];
    // What's timed in `<word>_time`: `cpu_time`, but not `start_time`.
    const TIMED: [&str; 24] = [
        "response",
        "run",
        "cpu",
        "wall",
        "exec",
        "execution",
        "build",
        "load",
        "query",
        "process",
        "processing",
        "compile",
        "render",
        "boot",
        "idle",
        "busy",
        "real",
        "user",
        "sys",
        "system",
        "total",
        "travel",
        "lead",
        "cycle",
    ];
    let words = words(name);
    // `time_to_complete` is a length, but `start_time_to_merge` isn't.
    if let Some(i) = words
        .windows(3)
        .position(|w| w[0] == "time" && w[1] == "to")
    {
        let before = words[..i].join("_");
        return !is_start(&before) && !is_end(&before);
    }
    if is_start(name) || is_end(name) {
        return false;
    }
    words.iter().any(|w| LENGTHS.contains(&w.as_str()))
        || matches!(words.as_slice(), [.., timed, time]
            if time == "time" && TIMED.contains(&timed.as_str()))
}

/// Named like what holds file sizes, so a bare `B` in it is bytes:
/// `size`, `bytes`, `mem`, `rss` or `disk_used`.
pub(crate) fn is_size(name: &str) -> bool {
    has_word(
        name,
        &[
            "size",
            "sizes",
            "bytes",
            "mem",
            "memory",
            "ram",
            "rss",
            "vsz",
            "heap",
            "disk",
            "storage",
            "swap",
            "capacity",
            "used",
            "free",
            "avail",
            "available",
        ],
    )
}

/// The words for when something starts.
const STARTS: [&str; 14] = [
    "start", "starts", "started", "starting", "begin", "began", "begins", "from", "since",
    "created", "open", "opens", "opened", "opening",
];
/// The words for when something ends.
const ENDS: [&str; 18] = [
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
    "completion",
    "done",
    "close",
    "closes",
    "closed",
    "closing",
    "resolved",
];

/// The lowercase words of a name, split at `_`, `-`, `.`, spaces and
/// camelCase humps: `finishedAt` and `finished_at` are both `finished`, `at`.
/// A start or end run together with its `time`, `date` or `datetime` is two
/// words: `enddate` is `end`, `date`.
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
    out.into_iter().flat_map(split_time).collect()
}

fn split_time(mut word: String) -> Vec<String> {
    // The longest first, as `datetime` ends in `time`.
    for time in ["datetime", "date", "time"] {
        if let Some(before) = word.strip_suffix(time)
            && (STARTS.contains(&before) || ENDS.contains(&before))
        {
            let time = word.split_off(before.len());
            return vec![word, time];
        }
    }
    vec![word]
}

pub(crate) fn has_word(name: &str, any: &[&str]) -> bool {
    words(name).iter().any(|w| any.contains(&w.as_str()))
}

/// Named like when something ends: `end`, `ended_at`, `enddate`,
/// `finishedAt`, `stop_time`, `until`, `completionTime`, `closing_time` or
/// `resolved_at`.
pub(crate) fn is_end(name: &str) -> bool {
    has_word(name, &ENDS)
}

/// Named like when something starts: `start`, `started_at`, `starttime`,
/// `beginTime`, `since`, `created_at` or `opening_time`.
pub(crate) fn is_start(name: &str) -> bool {
    has_word(name, &STARTS)
}

/// What a name says besides that it's a start, an end or a time: `fwd` for
/// both `fwd_start` and `fwd_ended_at`.
pub(crate) fn besides_start_or_end(name: &str) -> Vec<String> {
    const TIMES: [&str; 7] = ["at", "time", "date", "datetime", "ts", "timestamp", "stamp"];
    let says = |word: &String| {
        let word = word.as_str();
        !(STARTS.contains(&word) || ENDS.contains(&word) || TIMES.contains(&word))
    };
    words(name).into_iter().filter(says).collect()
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
        assert_eq!(words("startdate"), ["start", "date"]);
        assert_eq!(words("CLOSEDATETIME"), ["close", "datetime"]);
        assert_eq!(words("update_runtime"), ["update", "runtime"]);
    }

    #[test]
    fn end_start_and_state_names() {
        for name in [
            "end",
            "finished_at",
            "endTime",
            "endtime",
            "stopped",
            "closed_at",
            "completionTime",
        ] {
            assert!(is_end(name), "{name}");
        }
        for name in ["backend", "last_updated", "last_changed", "sender"] {
            assert!(!is_end(name), "{name}");
        }
        for name in [
            "started_at",
            "startTime",
            "starttime",
            "created_at",
            "since",
        ] {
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

    #[test]
    fn names_that_have_times_of_day() {
        for name in [
            "start",
            "End",
            "start_time",
            "Start Time",
            "opentime",
            "createdAt",
            "timeStamp",
        ] {
            assert!(has_times_of_day(name), "{name}");
        }
        for name in ["cold_start", "response_time", "at", "time_zone"] {
            assert!(!has_times_of_day(name), "{name}");
        }
    }

    #[test]
    fn length_names() {
        for name in [
            "took",
            "elapsed_at",
            "latency_p99",
            "response_time",
            "cpuTime",
            "lead_time",
            "cycle_time",
            "time_to_merge",
            "timeToFirstByte",
            "time_to_complete",
        ] {
            assert!(is_length(name), "{name}");
        }
        let moments = [
            "time",
            "event_time",
            "start",
            "wait_started",
            "created_at",
            "time_to",
            "start_time_to_merge",
        ];
        for name in moments {
            assert!(!is_length(name), "{name}");
        }
    }
}
