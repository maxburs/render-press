//! What column names say about a column, for every chart kind.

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

#[cfg(test)]
mod tests {
    use super::*;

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
