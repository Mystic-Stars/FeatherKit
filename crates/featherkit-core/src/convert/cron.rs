//! Cron expression parsing, human description, field breakdown, and next occurrences.

use croner::parser::{CronParser, Seconds};
use jiff::ZonedDateTime;

use crate::convert::timestamp::format_relative;
use crate::{CoreError, CoreResult};

/// One upcoming scheduled trigger row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronOccurrence {
    pub index: usize,
    pub local_time: String,
    pub relative: String,
}

/// Explanation of a single cron field token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronFieldInfo {
    pub field: &'static str,
    pub value: String,
    pub meaning: String,
}

/// Complete parsed Cron output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronAnalysis {
    pub description: String,
    pub fields: Vec<CronFieldInfo>,
    pub occurrences: Vec<CronOccurrence>,
}

/// Parses a 5-field (or 6-field when `with_seconds` is true) cron expression and computes
/// the next `count` (clamped to `5..=50`) execution times in the local time zone.
pub fn parse_cron(expr: &str, with_seconds: bool, count: usize) -> CoreResult<CronAnalysis> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("Empty cron expression"));
    }

    let seconds_mode = if with_seconds {
        Seconds::Required
    } else {
        Seconds::Disallowed
    };
    let cron = CronParser::builder()
        .seconds(seconds_mode)
        .build()
        .parse(trimmed)
        .map_err(|e| CoreError::invalid_input(e.to_string()))?;

    let now = ZonedDateTime::now();
    let now_sec = now.timestamp().as_second();
    let description = cron.describe();

    let limit = count.clamp(5, 50);
    let occurrences: Vec<CronOccurrence> = cron
        .iter_after(now)
        .take(limit)
        .enumerate()
        .map(|(i, zdt)| {
            let delta = zdt.timestamp().as_second() - now_sec;
            CronOccurrence {
                index: i + 1,
                local_time: zdt.strftime("%Y-%m-%d %H:%M:%S (%a)").to_string(),
                relative: format_relative(delta),
            }
        })
        .collect();

    let fields = explain_fields(trimmed, with_seconds);

    Ok(CronAnalysis {
        description,
        fields,
        occurrences,
    })
}

fn explain_fields(expr: &str, with_seconds: bool) -> Vec<CronFieldInfo> {
    let tokens: Vec<&str> = expr.split_whitespace().collect();
    let names: &[(&str, &str)] = if with_seconds {
        &[
            ("Second", "0-59"),
            ("Minute", "0-59"),
            ("Hour", "0-23"),
            ("Day of Month", "1-31"),
            ("Month", "1-12"),
            ("Day of Week", "0-7 (Sun-Sat)"),
        ]
    } else {
        &[
            ("Minute", "0-59"),
            ("Hour", "0-23"),
            ("Day of Month", "1-31"),
            ("Month", "1-12"),
            ("Day of Week", "0-7 (Sun-Sat)"),
        ]
    };

    tokens
        .into_iter()
        .zip(names.iter())
        .map(|(tok, &(field, range))| CronFieldInfo {
            field,
            value: tok.to_owned(),
            meaning: explain_token(tok, range),
        })
        .collect()
}

fn explain_token(tok: &str, range: &str) -> String {
    if tok == "*" || tok == "?" {
        format!("Every value ({range})")
    } else if let Some(step) = tok.strip_prefix("*/") {
        format!("Every {step} step(s) in {range}")
    } else if tok.contains('/') {
        format!("Stepped range: {tok}")
    } else if tok.contains(',') {
        format!("Specific list: {tok}")
    } else if tok.contains('-') {
        format!("Inclusive range: {tok}")
    } else {
        format!("At {tok} (valid: {range})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_five_and_six_field_cron() {
        let a = parse_cron("*/15 * * * *", false, 5).unwrap();
        assert_eq!(a.occurrences.len(), 5);
        assert_eq!(a.fields.len(), 5);
        assert!(!a.description.is_empty());

        let b = parse_cron("0 30 9 * * MON-FRI", true, 5).unwrap();
        assert_eq!(b.occurrences.len(), 5);
        assert_eq!(b.fields.len(), 6);
    }

    #[test]
    fn invalid_cron_returns_error() {
        assert!(parse_cron("99 * * * *", false, 5).is_err());
    }
}
