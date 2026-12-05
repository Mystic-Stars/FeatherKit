//! Cron expression parsing, human description, field breakdown, and next occurrences.

use croner::parser::{CronParser, Seconds};
use jiff::ZonedDateTime;

use crate::convert::cron_zh;
use crate::{CoreError, CoreResult};

/// Language of the natural-language schedule description.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DescribeLang {
    #[default]
    English,
    Chinese,
}

/// One upcoming scheduled trigger row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronOccurrence {
    pub index: usize,
    /// Local wall-clock time, `YYYY-MM-DD HH:MM:SS`.
    pub local_time: String,
    /// ISO weekday: 1 = Monday … 7 = Sunday.
    pub weekday: u8,
    /// Seconds from now until this trigger (localize with `timestamp::relative_parts`).
    pub delta_secs: i64,
}

/// Which position of the expression a token occupies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CronField {
    Second,
    Minute,
    Hour,
    DayOfMonth,
    Month,
    DayOfWeek,
}

/// Structural meaning of one field token; the UI turns it into a localized sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenMeaning {
    /// `*` or `?`.
    Any,
    /// `*/n`, carrying `n`.
    Step(String),
    /// `a-b/n` or `a/n`.
    SteppedRange,
    /// `a,b,c`.
    List,
    /// `a-b`.
    Range,
    /// A single value.
    Exact,
}

/// Explanation of a single cron field token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronFieldInfo {
    pub field: CronField,
    /// Raw token as written.
    pub value: String,
    /// Valid numeric range for the field, e.g. `0-59`.
    pub range: &'static str,
    pub meaning: TokenMeaning,
}

/// Complete parsed Cron output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronAnalysis {
    pub description: String,
    pub fields: Vec<CronFieldInfo>,
    pub occurrences: Vec<CronOccurrence>,
}

/// Parses a 5-field (or 6-field when `with_seconds` is true) cron expression and computes
/// the next `count` (clamped to `5..=50`) execution times in the local time zone, describing
/// the schedule in `lang`.
pub fn parse_cron(
    expr: &str,
    with_seconds: bool,
    count: usize,
    lang: DescribeLang,
) -> CoreResult<CronAnalysis> {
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
    let description = match lang {
        DescribeLang::English => cron.describe(),
        DescribeLang::Chinese => cron_zh::polish(&cron.describe_lang(cron_zh::Chinese)),
    };

    let limit = count.clamp(5, 50);
    let occurrences: Vec<CronOccurrence> = cron
        .iter_after(now)
        .take(limit)
        .enumerate()
        .map(|(i, zdt)| CronOccurrence {
            index: i + 1,
            local_time: zdt.strftime("%Y-%m-%d %H:%M:%S").to_string(),
            weekday: zdt.weekday().to_monday_one_offset() as u8,
            delta_secs: zdt.timestamp().as_second() - now_sec,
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
    const WITH_SECONDS: [(CronField, &str); 6] = [
        (CronField::Second, "0-59"),
        (CronField::Minute, "0-59"),
        (CronField::Hour, "0-23"),
        (CronField::DayOfMonth, "1-31"),
        (CronField::Month, "1-12"),
        (CronField::DayOfWeek, "0-7"),
    ];
    let layout = if with_seconds {
        &WITH_SECONDS[..]
    } else {
        &WITH_SECONDS[1..]
    };

    expr.split_whitespace()
        .zip(layout)
        .map(|(tok, &(field, range))| CronFieldInfo {
            field,
            value: tok.to_owned(),
            range,
            meaning: classify_token(tok),
        })
        .collect()
}

fn classify_token(tok: &str) -> TokenMeaning {
    if tok == "*" || tok == "?" {
        TokenMeaning::Any
    } else if let Some(step) = tok.strip_prefix("*/") {
        TokenMeaning::Step(step.to_owned())
    } else if tok.contains('/') {
        TokenMeaning::SteppedRange
    } else if tok.contains(',') {
        TokenMeaning::List
    } else if tok.contains('-') {
        TokenMeaning::Range
    } else {
        TokenMeaning::Exact
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_five_and_six_field_cron() {
        let a = parse_cron("*/15 * * * *", false, 5, DescribeLang::English).unwrap();
        assert_eq!(a.occurrences.len(), 5);
        assert_eq!(a.fields.len(), 5);
        assert!(!a.description.is_empty());
        assert!(
            a.occurrences
                .iter()
                .all(|o| o.delta_secs > 0 && (1..=7).contains(&o.weekday))
        );
        assert!(
            a.occurrences
                .windows(2)
                .all(|w| w[0].delta_secs < w[1].delta_secs)
        );

        let b = parse_cron("0 30 9 * * MON-FRI", true, 5, DescribeLang::English).unwrap();
        assert_eq!(b.occurrences.len(), 5);
        assert_eq!(b.fields.len(), 6);
        assert_eq!(b.fields[0].field, CronField::Second);
        assert_eq!(b.fields[5].meaning, TokenMeaning::Range);
        assert!(b.occurrences.iter().all(|o| o.weekday <= 5));
    }

    #[test]
    fn classifies_field_tokens() {
        assert_eq!(classify_token("*"), TokenMeaning::Any);
        assert_eq!(classify_token("*/15"), TokenMeaning::Step("15".into()));
        assert_eq!(classify_token("1-30/5"), TokenMeaning::SteppedRange);
        assert_eq!(classify_token("1,3,5"), TokenMeaning::List);
        assert_eq!(classify_token("MON-FRI"), TokenMeaning::Range);
        assert_eq!(classify_token("9"), TokenMeaning::Exact);
    }

    #[test]
    fn describes_in_chinese() {
        let zh = |e: &str| {
            parse_cron(e, false, 5, DescribeLang::Chinese)
                .unwrap()
                .description
        };
        assert_eq!(zh("*/15 * * * *"), "每 15 分钟。");
        assert_eq!(zh("* * * * *"), "每分钟。");
        assert_eq!(zh("0 9 * * *"), "在 09:00。");
        assert_eq!(zh("0 */2 * * *"), "每 2 小时的第 0 分钟。");
        assert_eq!(zh("0 9,18 * * *"), "9 和 18 时的第 0 分钟。");
        assert_eq!(zh("0 0 L * *"), "在 00:00，每月最后一天。");
        assert_eq!(zh("0 0 1 1 *"), "在 00:00，每月 1 日，仅限 1 月。");
        assert_eq!(
            zh("0 9 * * 1-5"),
            "在 09:00，每逢周一，周二，周三，周四和周五。"
        );
    }

    #[test]
    fn invalid_cron_returns_error() {
        assert!(parse_cron("99 * * * *", false, 5, DescribeLang::English).is_err());
        assert!(parse_cron("   ", false, 5, DescribeLang::Chinese).is_err());
    }
}
