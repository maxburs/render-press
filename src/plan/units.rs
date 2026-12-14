//! Units for durations and file sizes, chosen from the largest value so tick
//! labels stay short.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Unit {
    #[serde(rename = "ms")]
    Milliseconds,
    #[serde(rename = "s")]
    Seconds,
    #[serde(rename = "min")]
    Minutes,
    #[serde(rename = "h")]
    Hours,
    #[serde(rename = "B")]
    Bytes,
    #[serde(rename = "kB")]
    Kilobytes,
    #[serde(rename = "MB")]
    Megabytes,
    #[serde(rename = "GB")]
    Gigabytes,
    #[serde(rename = "TB")]
    Terabytes,
    #[serde(rename = "PB")]
    Petabytes,
}

impl Unit {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Unit::Milliseconds => "ms",
            Unit::Seconds => "s",
            Unit::Minutes => "min",
            Unit::Hours => "h",
            Unit::Bytes => "B",
            Unit::Kilobytes => "kB",
            Unit::Megabytes => "MB",
            Unit::Gigabytes => "GB",
            Unit::Terabytes => "TB",
            Unit::Petabytes => "PB",
        }
    }

    /// Nanoseconds or bytes in one of this unit.
    pub(crate) fn size(self) -> f64 {
        match self {
            Unit::Milliseconds => 1e6,
            Unit::Seconds => 1e9,
            Unit::Minutes => 60e9,
            Unit::Hours => 3600e9,
            Unit::Bytes => 1.0,
            Unit::Kilobytes => 1e3,
            Unit::Megabytes => 1e6,
            Unit::Gigabytes => 1e9,
            Unit::Terabytes => 1e12,
            Unit::Petabytes => 1e15,
        }
    }

    /// The unit for durations whose largest is `nanos`: ms under a second,
    /// s under 2 minutes, min under 2 hours, and h beyond.
    pub(crate) fn for_duration(nanos: f64) -> Unit {
        if nanos < 1e9 {
            Unit::Milliseconds
        } else if nanos < 120e9 {
            Unit::Seconds
        } else if nanos < 7200e9 {
            Unit::Minutes
        } else {
            Unit::Hours
        }
    }

    /// The largest decimal unit, as Nushell shows file sizes, that the
    /// largest size `bytes` reaches.
    pub(crate) fn for_filesize(bytes: f64) -> Unit {
        [
            Unit::Petabytes,
            Unit::Terabytes,
            Unit::Gigabytes,
            Unit::Megabytes,
            Unit::Kilobytes,
        ]
        .into_iter()
        .find(|u| bytes >= u.size())
        .unwrap_or(Unit::Bytes)
    }
}
