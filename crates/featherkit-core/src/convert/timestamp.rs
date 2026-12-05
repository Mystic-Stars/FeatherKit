//! Bidirectional Unix timestamp and date/time converter across IANA time zones.

use jiff::civil::DateTime;
use jiff::fmt::rfc2822;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::{CoreError, CoreResult};

/// Curated list of ~40 common IANA time zones (plus `"Local"` and `"UTC"`).
pub const COMMON_TIMEZONES: &[&str] = &[
    "Local",
    "UTC",
    "Asia/Shanghai",
    "Asia/Hong_Kong",
    "Asia/Taipei",
    "Asia/Tokyo",
    "Asia/Seoul",
    "Asia/Singapore",
    "Asia/Bangkok",
    "Asia/Kolkata",
    "Asia/Dubai",
    "Asia/Jakarta",
    "Asia/Manila",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Europe/Amsterdam",
    "Europe/Madrid",
    "Europe/Rome",
    "Europe/Zurich",
    "Europe/Stockholm",
    "Europe/Warsaw",
    "Europe/Istanbul",
    "Europe/Moscow",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "America/Toronto",
    "America/Vancouver",
    "America/Mexico_City",
    "America/Sao_Paulo",
    "America/Argentina/Buenos_Aires",
    "Pacific/Auckland",
    "Australia/Sydney",
    "Australia/Melbourne",
    "Australia/Perth",
    "Pacific/Honolulu",
    "Africa/Cairo",
    "Africa/Johannesburg",
];

/// Unit interpretation for numeric Unix timestamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimestampUnit {
    #[default]
    Auto,
    Seconds,
    Milliseconds,
    Microseconds,
    Nanoseconds,
}

/// Complete formatted representations of a single instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimestampBreakdown {
    pub local: String,
    pub selected_tz: String,
    pub utc_iso: String,
    pub rfc3339: String,
    pub rfc2822: String,
    pub unix_seconds: String,
    pub unix_millis: String,
    pub relative: String,
    pub weekday: String,
    pub day_of_year: String,
    pub iso_week: String,
}

/// Resolves a time zone identifier (`"Local"`, `"UTC"`, or an IANA zone name).
pub fn resolve_tz(name: &str) -> CoreResult<TimeZone> {
    if name.eq_ignore_ascii_case("local") {
        Ok(TimeZone::system())
    } else if name.eq_ignore_ascii_case("utc") {
        Ok(TimeZone::UTC)
    } else {
        TimeZone::get(name).map_err(|err| CoreError::invalid_option(format!("Unknown TZ: {err}")))
    }
}

/// Parses a Unix timestamp string with auto-detected or explicit unit.
pub fn parse_unix_timestamp(input: &str, unit: TimestampUnit) -> CoreResult<Timestamp> {
    let cleaned = input.trim().replace(['_', ',', ' '], "");
    if cleaned.is_empty() {
        return Err(CoreError::invalid_input("Empty timestamp"));
    }

    // Allow fractional seconds such as 1700000000.123
    if cleaned.contains('.') {
        let secs: f64 = cleaned
            .parse()
            .map_err(|_| CoreError::invalid_input("Invalid decimal Unix timestamp"))?;
        let ns = (secs * 1_000_000_000.0).round() as i128;
        return Timestamp::from_nanosecond(ns).map_err(|e| CoreError::invalid_input(e.to_string()));
    }

    let raw: i128 = cleaned
        .parse()
        .map_err(|_| CoreError::invalid_input("Expected an integer Unix timestamp"))?;

    let effective = match unit {
        TimestampUnit::Auto => {
            let abs = raw.unsigned_abs();
            if abs >= 100_000_000_000_000_000 {
                TimestampUnit::Nanoseconds
            } else if abs >= 100_000_000_000_000 {
                TimestampUnit::Microseconds
            } else if abs >= 100_000_000_000 {
                TimestampUnit::Milliseconds
            } else {
                TimestampUnit::Seconds
            }
        }
        other => other,
    };

    let ts = match effective {
        TimestampUnit::Seconds | TimestampUnit::Auto => {
            let s = i64::try_from(raw)
                .map_err(|_| CoreError::invalid_input("Timestamp seconds out of range"))?;
            Timestamp::from_second(s)
        }
        TimestampUnit::Milliseconds => {
            let ms = i64::try_from(raw)
                .map_err(|_| CoreError::invalid_input("Timestamp milliseconds out of range"))?;
            Timestamp::from_millisecond(ms)
        }
        TimestampUnit::Microseconds => {
            let us = i64::try_from(raw)
                .map_err(|_| CoreError::invalid_input("Timestamp microseconds out of range"))?;
            Timestamp::from_microsecond(us)
        }
        TimestampUnit::Nanoseconds => Timestamp::from_nanosecond(raw),
    };
    ts.map_err(|err| CoreError::invalid_input(err.to_string()))
}

/// Parses ISO 8601 / RFC 3339 / RFC 2822 / `YYYY-MM-DD HH:MM:SS` date strings.
/// Naive datetimes without an offset are interpreted in `default_tz_name`.
pub fn parse_date_string(input: &str, default_tz_name: &str) -> CoreResult<Timestamp> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("Empty date string"));
    }

    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts);
    }
    if let Ok(zdt) = trimmed.parse::<ZonedDateTime>() {
        return Ok(zdt.timestamp());
    }
    if let Ok(zdt) = rfc2822::parse(trimmed) {
        return Ok(zdt.timestamp());
    }

    // Normalize common slash date separators and space separator
    let normalized = trimmed.replace('/', "-");
    if let Ok(dt) = normalized.parse::<DateTime>() {
        let tz = resolve_tz(default_tz_name)?;
        let zdt = tz
            .to_ambiguous_zoned_datetime(dt)
            .compatible()
            .map_err(|e| CoreError::invalid_input(e.to_string()))?;
        return Ok(zdt.timestamp());
    }
    if let Ok(date) = normalized.parse::<jiff::civil::Date>() {
        let dt = date.at(0, 0, 0, 0);
        let tz = resolve_tz(default_tz_name)?;
        let zdt = tz
            .to_ambiguous_zoned_datetime(dt)
            .compatible()
            .map_err(|e| CoreError::invalid_input(e.to_string()))?;
        return Ok(zdt.timestamp());
    }

    Err(CoreError::invalid_input(
        "Unrecognized date format (try ISO 8601, YYYY-MM-DD HH:MM:SS, or RFC 2822)",
    ))
}

/// Returns the current Unix timestamp in seconds.
pub fn now_seconds() -> i64 {
    Timestamp::now().as_second()
}

/// Converts a Unix timestamp string into a breakdown plus canonical local date string.
pub fn convert_from_unix(
    input: &str,
    unit: TimestampUnit,
    tz_name: &str,
) -> CoreResult<TimestampBreakdown> {
    let ts = parse_unix_timestamp(input, unit)?;
    format_timestamp(ts, Timestamp::now(), tz_name)
}

/// Converts a date/time string into a breakdown using `tz_name` for naive inputs and target output.
pub fn convert_from_date(input: &str, tz_name: &str) -> CoreResult<TimestampBreakdown> {
    let ts = parse_date_string(input, tz_name)?;
    format_timestamp(ts, Timestamp::now(), tz_name)
}

/// Formats `ts` into all fields of [`TimestampBreakdown`] relative to `now` and `tz_name`.
pub fn format_timestamp(
    ts: Timestamp,
    now: Timestamp,
    tz_name: &str,
) -> CoreResult<TimestampBreakdown> {
    let local_zdt = ZonedDateTime::new(ts, TimeZone::system());
    let target_tz = resolve_tz(tz_name)?;
    let target_zdt = ZonedDateTime::new(ts, target_tz);
    let utc_zdt = ZonedDateTime::new(ts, TimeZone::UTC);

    let iso_week = target_zdt.iso_week_date();
    let rfc2822_str = rfc2822::to_string(&target_zdt).unwrap_or_else(|_| target_zdt.to_string());

    Ok(TimestampBreakdown {
        local: local_zdt.strftime("%Y-%m-%d %H:%M:%S %:z").to_string(),
        selected_tz: target_zdt.strftime("%Y-%m-%d %H:%M:%S %:z").to_string(),
        utc_iso: utc_zdt.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        rfc3339: ts.to_string(),
        rfc2822: rfc2822_str,
        unix_seconds: ts.as_second().to_string(),
        unix_millis: ts.as_millisecond().to_string(),
        relative: format_relative(ts.as_second() - now.as_second()),
        weekday: format!("{:?}", target_zdt.weekday()),
        day_of_year: format!(
            "{} / {}",
            target_zdt.day_of_year(),
            if target_zdt.in_leap_year() { 366 } else { 365 }
        ),
        iso_week: format!("{}-W{:02}", iso_week.year(), iso_week.week()),
    })
}

/// Formats a signed second delta into a concise human-readable relative string.
pub fn format_relative(delta_seconds: i64) -> String {
    if delta_seconds == 0 {
        return "just now".to_owned();
    }
    let future = delta_seconds > 0;
    let mut rem = delta_seconds.unsigned_abs();
    let units = [
        (31_536_000u64, "y"),
        (2_592_000, "mo"),
        (86_400, "d"),
        (3_600, "h"),
        (60, "m"),
        (1, "s"),
    ];
    let mut parts = Vec::new();
    for (unit_secs, suffix) in units {
        if rem >= unit_secs {
            let count = rem / unit_secs;
            rem %= unit_secs;
            parts.push(format!("{count}{suffix}"));
            if parts.len() == 2 {
                break;
            }
        }
    }
    let joined = parts.join(" ");
    if future {
        format!("in {joined}")
    } else {
        format!("{joined} ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_auto_units_and_formats_utc() {
        let ts_s = parse_unix_timestamp("1700000000", TimestampUnit::Auto).unwrap();
        let ts_ms = parse_unix_timestamp("1700000000000", TimestampUnit::Auto).unwrap();
        assert_eq!(ts_s.as_second(), 1_700_000_000);
        assert_eq!(ts_ms.as_second(), 1_700_000_000);

        let b = format_timestamp(ts_s, ts_s, "UTC").unwrap();
        assert_eq!(b.utc_iso, "2023-11-14T22:13:20Z");
        assert_eq!(b.relative, "just now");
    }

    #[test]
    fn parses_iso_and_naive_date_strings() {
        let ts = parse_date_string("2026-12-05 14:30:00", "UTC").unwrap();
        let b = format_timestamp(ts, ts, "UTC").unwrap();
        assert_eq!(b.utc_iso, "2026-12-05T14:30:00Z");

        let ts2 = parse_date_string("2026-12-05T14:30:00Z", "Local").unwrap();
        assert_eq!(ts, ts2);
    }

    #[test]
    fn relative_time_formatting() {
        assert_eq!(format_relative(-90), "1m 30s ago");
        assert_eq!(format_relative(3660), "in 1h 1m");
    }
}
