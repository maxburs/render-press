//! The time zone charts show times in: the local one, from `TZ` or the
//! system, or a named one. Times stay instants; the zone only decides how
//! they're read and labeled.

use std::fmt;

use jiff::Timestamp;
use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

/// A time zone that can be named, so a plan can carry it through JSON.
#[derive(Clone, Serialize, Deserialize)]
#[serde(into = "Saved", try_from = "Saved")]
pub struct Zone {
    /// `UTC`, an IANA name such as `America/Los_Angeles`, or a POSIX rule.
    name: String,
    tz: TimeZone,
    /// Why this is UTC instead of the zone asked for.
    fallback: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fallback: Option<String>,
}

impl From<Zone> for Saved {
    fn from(zone: Zone) -> Saved {
        Saved {
            name: zone.name,
            fallback: zone.fallback,
        }
    }
}

impl TryFrom<Saved> for Zone {
    type Error = String;

    fn try_from(saved: Saved) -> Result<Zone, String> {
        let mut zone =
            Zone::named(&saved.name).ok_or_else(|| format!("unknown time zone {}", saved.name))?;
        zone.fallback = saved.fallback;
        Ok(zone)
    }
}

impl Zone {
    pub fn utc() -> Zone {
        Zone {
            name: "UTC".to_owned(),
            tz: TimeZone::UTC,
            fallback: None,
        }
    }

    /// `UTC`, an IANA name such as `America/Los_Angeles`, or a POSIX rule
    /// such as `EST5EDT,M3.2.0,M11.1.0`.
    pub fn named(name: &str) -> Option<Zone> {
        if name == "UTC" {
            return Some(Zone::utc());
        }
        let tz = TimeZone::get(name)
            .or_else(|_| TimeZone::posix(name))
            .ok()?;
        Some(Zone {
            name: name.to_owned(),
            tz,
            fallback: None,
        })
    }

    /// The zone `TZ` names, else the system's; UTC, with a note saying why,
    /// if it can't be found or named.
    pub fn local() -> Zone {
        let tz = std::env::var("TZ").ok();
        Zone::from_tz(tz.as_deref())
    }

    /// The local zone for a value of `TZ`, or `None` when it isn't set.
    pub fn from_tz(tz_env: Option<&str>) -> Zone {
        let fallback = |why: String| Zone {
            fallback: Some(format!("{why}; times are drawn in UTC")),
            ..Zone::utc()
        };
        let tz_env = tz_env.filter(|v| !v.is_empty());
        let Ok(tz) = TimeZone::try_system_with_tz_env(tz_env.map(str::as_bytes)) else {
            return fallback(match tz_env {
                Some(value) => format!("TZ={value} isn't a known time zone"),
                None => "can't find the system's time zone".to_owned(),
            });
        };
        let name = match (tz.iana_name(), tz_env) {
            (Some(name), _) => name.to_owned(),
            (None, Some(rule)) if TimeZone::posix(rule).is_ok() => rule.to_owned(),
            (None, Some(value)) => return fallback(format!("TZ={value} has no zone name")),
            (None, None) => return fallback("the system's time zone has no name".to_owned()),
        };
        Zone {
            name,
            tz,
            fallback: None,
        }
    }

    /// Today's date in this zone.
    pub fn today(&self) -> Date {
        self.tz.to_datetime(Timestamp::now()).date()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// A warning, when this is UTC because the zone asked for wasn't found.
    pub(crate) fn fallback(&self) -> Option<&str> {
        self.fallback.as_deref()
    }

    pub(crate) fn tz(&self) -> &TimeZone {
        &self.tz
    }

    /// The instant of a local time, both in microseconds since 1970, the
    /// local time read as if it were UTC. A time that occurs twice reads as
    /// the earlier instant, and one skipped by a change moves forward by the
    /// length of the gap.
    pub(crate) fn instant(&self, wall_micros: i64) -> i64 {
        Timestamp::from_microsecond(wall_micros)
            .and_then(|t| {
                let wall = TimeZone::UTC.to_datetime(t);
                self.tz.to_ambiguous_timestamp(wall).compatible()
            })
            .map_or(wall_micros, Timestamp::as_microsecond)
    }

    /// The local time of an instant, both in microseconds since 1970, the
    /// local time read as if it were UTC.
    pub(crate) fn wall(&self, micros: i64) -> i64 {
        Timestamp::from_microsecond(micros).map_or(micros, |t| {
            micros + i64::from(self.tz.to_offset(t).seconds()) * 1_000_000
        })
    }

    /// The local date and time of an instant in milliseconds. Past jiff's
    /// last instant, 9999-12-30T22:00Z, as for a 9999-12-31 placeholder, it's
    /// the time as written.
    pub(crate) fn datetime(&self, ms: i64) -> Option<DateTime> {
        match Timestamp::from_millisecond(ms) {
            Ok(t) => Some(self.tz.to_datetime(t)),
            Err(_) => jiff::civil::date(1970, 1, 1)
                .at(0, 0, 0, 0)
                .checked_add(jiff::SignedDuration::from_millis(ms))
                .ok(),
        }
    }

    /// The instant in milliseconds a local day starts: its first midnight,
    /// or the end of a gap that skips midnight. `None` for a day a change
    /// skips, as Samoa skipped 2011-12-30.
    pub(crate) fn day_start(&self, date: jiff::civil::Date) -> Option<i64> {
        let start = date.to_zoned_datetime(self.tz.clone()).ok()?;
        (start.date() == date).then(|| start.timestamp().as_millisecond())
    }

    /// Whether an instant in milliseconds is a local midnight, either one
    /// where midnight occurs twice, or the start of a day that skips it.
    pub(crate) fn starts_day(&self, ms: f64) -> bool {
        let Some(t) = self.datetime(ms as i64).filter(|_| ms.fract() == 0.0) else {
            return false;
        };
        t.time() == jiff::civil::Time::midnight() || self.day_start(t.date()) == Some(ms as i64)
    }

    /// An instant in milliseconds as a local time, in a strftime format.
    pub(crate) fn label(&self, ms: i64, format: &str) -> String {
        self.datetime(ms)
            .and_then(|t| jiff::fmt::strtime::format(format, t).ok())
            .unwrap_or_default()
    }

    /// An instant in microseconds as a local time, in a strftime format.
    pub(crate) fn label_microseconds(&self, micros: i64, format: &str) -> String {
        let datetime = Timestamp::from_microsecond(micros)
            .map(|t| self.tz.to_datetime(t))
            .ok()
            .or_else(|| self.datetime(micros.div_euclid(1000)));
        datetime
            .and_then(|t| jiff::fmt::strtime::format(format, t).ok())
            .unwrap_or_default()
    }

    /// The zone's abbreviations between two instants in milliseconds, in
    /// order and without repeats: `PST`, or `PDT/PST` from summer into
    /// winter. A zone with none gets its offset, as in `UTC-03`.
    pub(crate) fn abbreviations(&self, low: f64, high: f64) -> String {
        let Ok(low) = Timestamp::from_millisecond(low as i64) else {
            return self.name.clone();
        };
        let named = |abbreviation: &str| {
            if abbreviation.starts_with(['+', '-']) {
                format!("UTC{abbreviation}")
            } else {
                abbreviation.to_owned()
            }
        };
        let mut names = vec![named(self.tz.to_offset_info(low).abbreviation())];
        for change in self.tz.following(low) {
            if change.timestamp().as_millisecond() as f64 > high {
                break;
            }
            let name = named(change.abbreviation());
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.join("/")
    }
}

impl Default for Zone {
    fn default() -> Zone {
        Zone::utc()
    }
}

impl PartialEq for Zone {
    fn eq(&self, other: &Zone) -> bool {
        self.name == other.name && self.fallback == other.fallback
    }
}

impl fmt::Debug for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Zone").field(&self.name).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LA: &str = "America/Los_Angeles";

    /// Microseconds since the epoch, reading a time without an offset as UTC.
    fn micros(s: &str) -> i64 {
        let at = s.parse::<Timestamp>().unwrap_or_else(|_| {
            let wall: DateTime = s.parse().unwrap();
            TimeZone::UTC
                .to_ambiguous_timestamp(wall)
                .compatible()
                .unwrap()
        });
        at.as_microsecond()
    }

    #[test]
    fn tz_names_a_zone_or_a_rule() {
        assert_eq!(Zone::from_tz(Some(LA)).name(), LA);
        assert_eq!(
            Zone::from_tz(Some(":America/Denver")).name(),
            "America/Denver"
        );
        let rule = "EST5EDT,M3.2.0,M11.1.0";
        assert_eq!(Zone::from_tz(Some(rule)).name(), rule);
        assert_eq!(Zone::from_tz(Some("")), Zone::from_tz(None));
        assert_eq!(Zone::from_tz(Some(LA)).fallback(), None);
    }

    #[test]
    fn an_unknown_tz_falls_back_to_utc_with_a_note() {
        let zone = Zone::from_tz(Some("America/Los_Angels"));
        assert_eq!(zone.name(), "UTC");
        assert_eq!(
            zone.fallback(),
            Some("TZ=America/Los_Angels isn't a known time zone; times are drawn in UTC")
        );
    }

    #[test]
    fn zones_round_trip_through_json() {
        for zone in [
            Zone::named(LA).unwrap(),
            Zone::named("EST5EDT,M3.2.0,M11.1.0").unwrap(),
            Zone::from_tz(Some("Nowhere/Special")),
        ] {
            let json = serde_json::to_string(&zone).unwrap();
            assert_eq!(serde_json::from_str::<Zone>(&json).unwrap(), zone);
        }
    }

    #[test]
    fn local_times_that_repeat_or_are_skipped() {
        let la = Zone::named(LA).unwrap();
        let repeated = la.instant(micros("2026-11-01T01:30:00"));
        assert_eq!(repeated, micros("2026-11-01T01:30:00-07:00"));
        let skipped = la.instant(micros("2026-03-08T02:30:00"));
        assert_eq!(skipped, micros("2026-03-08T03:30:00-07:00"));
        assert_eq!(la.wall(repeated), micros("2026-11-01T01:30:00"));
    }

    #[test]
    fn days_start_at_local_midnight_or_after_a_gap() {
        let la = Zone::named(LA).unwrap();
        let ms = |s: &str| micros(s) as f64 / 1000.0;
        assert!(la.starts_day(ms("2026-11-01T00:00:00-07:00")));
        assert!(la.starts_day(ms("2026-11-02T00:00:00-08:00")));
        assert!(!la.starts_day(ms("2026-11-02T00:00:00Z")));
        // Like Cuba's rules, which differ between copies of the zone data:
        // clocks go from 00:00 to 01:00 on 2026-03-08, and from 01:00 back to
        // 00:00 on 2026-11-01.
        let midnights = Zone::named("CST5CDT,M3.2.0/0,M11.1.0/1").unwrap();
        assert!(midnights.starts_day(ms("2026-03-08T01:00:00-04:00")));
        assert!(midnights.starts_day(ms("2026-11-01T00:00:00-04:00")));
        assert!(midnights.starts_day(ms("2026-11-01T00:00:00-05:00")));
    }

    #[test]
    fn abbreviations_in_order_without_repeats() {
        let ms = |s: &str| micros(s) as f64 / 1000.0;
        let la = Zone::named(LA).unwrap();
        let summer = ms("2026-07-01T00:00:00Z");
        assert_eq!(la.abbreviations(summer, summer + 1.0), "PDT");
        let next_summer = ms("2027-07-01T00:00:00Z");
        assert_eq!(la.abbreviations(summer, next_summer), "PDT/PST");
        let sao_paulo = Zone::named("America/Sao_Paulo").unwrap();
        assert_eq!(sao_paulo.abbreviations(summer, next_summer), "UTC-03");
        assert_eq!(Zone::utc().abbreviations(summer, next_summer), "UTC");
    }
}
