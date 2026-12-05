//! Regular expression matching, capture group extraction, highlight spans, and replacement.

use regex::RegexBuilder;

use crate::{CoreError, CoreResult};

/// Maximum characters included in the highlighted preview text.
pub const PREVIEW_CHAR_LIMIT: usize = 5000;
/// Maximum number of matches collected into the UI table/preview.
pub const MAX_MATCHES: usize = 500;

/// A curated regular expression template with sample test text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegexPreset {
    pub id: &'static str,
    pub label_id: &'static str,
    pub pattern: &'static str,
    pub sample: &'static str,
}

/// Built-in common regular expression presets (localized via `label_id`).
pub const REGEX_PRESETS: &[RegexPreset] = &[
    RegexPreset {
        id: "email",
        label_id: "regex-preset-email",
        pattern: r"(?P<user>[A-Za-z0-9._%+-]+)@(?P<domain>[A-Za-z0-9.-]+\.[A-Za-z]{2,})",
        sample: "Contact ada@example.com or dev-team@featherkit.dev",
    },
    RegexPreset {
        id: "url",
        label_id: "regex-preset-url",
        pattern: r"https?://[^\s/$.?#].[^\s]*",
        sample: "Docs: https://cpui.io and https://github.com/Mystic-Stars/FeatherKit",
    },
    RegexPreset {
        id: "ipv4",
        label_id: "regex-preset-ipv4",
        pattern: r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b",
        sample: "Hosts: 192.168.1.1, 10.0.0.42, invalid 999.1.2.3",
    },
    RegexPreset {
        id: "iso-date",
        label_id: "regex-preset-iso-date",
        pattern: r"\b(?P<year>\d{4})-(?P<month>0[1-9]|1[0-2])-(?P<day>0[1-9]|[12]\d|3[01])\b",
        sample: "Released 2026-12-05, next milestone 2027-01-15",
    },
    RegexPreset {
        id: "semver",
        label_id: "regex-preset-semver",
        pattern: r"\bv?(?P<major>0|[1-9]\d*)\.(?P<minor>0|[1-9]\d*)\.(?P<patch>0|[1-9]\d*)(?:-(?P<pre>[0-9A-Za-z.-]+))?",
        sample: "Versions: v0.2.1, 1.0.0-rc.1, 2.14.3",
    },
    RegexPreset {
        id: "uuid",
        label_id: "regex-preset-uuid",
        pattern: r"\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\b",
        sample: "id=550e8400-e29b-41d4-a716-446655440000",
    },
    RegexPreset {
        id: "hex-color",
        label_id: "regex-preset-hex-color",
        pattern: r"#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})\b",
        sample: "Palette: #2563EB, #0d9488, #fff",
    },
    RegexPreset {
        id: "cn-phone",
        label_id: "regex-preset-cn-phone",
        pattern: r"\b1[3-9]\d{9}\b",
        sample: "Phone: 13800138000, backup 18612345678",
    },
];

/// Supported Rust `regex` flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RegexFlags {
    pub case_insensitive: bool,
    pub multi_line: bool,
    pub dot_matches_new_line: bool,
    pub ignore_whitespace: bool,
    pub swap_greed: bool,
}

/// One regex match entry with byte/char range and capture groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegexMatchItem {
    pub index: usize,
    pub text: String,
    pub byte_start: usize,
    pub byte_end: usize,
    pub groups: Vec<String>,
}

/// A highlighted or plain slice for `rich_text` rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightSpan {
    pub text: String,
    pub matched: bool,
}

/// Complete regex evaluation output.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegexResult {
    pub total_matches: usize,
    pub matches: Vec<RegexMatchItem>,
    pub preview_spans: Vec<HighlightSpan>,
    pub preview_truncated: bool,
    pub replaced: String,
}

/// Compiles `pattern` with `flags` and runs matching + replacement on `text`.
pub fn evaluate_regex(
    pattern: &str,
    flags: RegexFlags,
    text: &str,
    replacement: &str,
) -> CoreResult<RegexResult> {
    if pattern.is_empty() {
        return Ok(RegexResult::default());
    }

    let re = RegexBuilder::new(pattern)
        .case_insensitive(flags.case_insensitive)
        .multi_line(flags.multi_line)
        .dot_matches_new_line(flags.dot_matches_new_line)
        .ignore_whitespace(flags.ignore_whitespace)
        .swap_greed(flags.swap_greed)
        .build()
        .map_err(|err| CoreError::invalid_input(err.to_string()))?;

    let group_names: Vec<Option<&str>> = re.capture_names().collect();
    let mut matches = Vec::new();
    let mut total_matches = 0usize;

    for caps in re.captures_iter(text) {
        total_matches += 1;
        if matches.len() < MAX_MATCHES
            && let Some(whole) = caps.get(0)
        {
            let mut groups = Vec::new();
            for (idx, name_opt) in group_names.iter().enumerate().skip(1) {
                let val = caps.get(idx).map(|m| m.as_str()).unwrap_or("");
                if let Some(name) = name_opt {
                    groups.push(format!("{name}={val}"));
                } else {
                    groups.push(format!("${idx}={val}"));
                }
            }
            matches.push(RegexMatchItem {
                index: total_matches,
                text: whole.as_str().to_owned(),
                byte_start: whole.start(),
                byte_end: whole.end(),
                groups,
            });
        }
    }

    let (preview_text, char_truncated) = truncate_chars(text, PREVIEW_CHAR_LIMIT);
    let mut preview_spans = Vec::new();
    let mut cursor = 0usize;
    let mut match_count = 0usize;
    let mut match_truncated = false;

    for m in re.find_iter(preview_text) {
        if match_count >= MAX_MATCHES {
            match_truncated = true;
            break;
        }
        if m.start() > cursor {
            preview_spans.push(HighlightSpan {
                text: preview_text[cursor..m.start()].to_owned(),
                matched: false,
            });
        }
        if !m.as_str().is_empty() {
            preview_spans.push(HighlightSpan {
                text: m.as_str().to_owned(),
                matched: true,
            });
            match_count += 1;
        }
        cursor = m.end();
    }
    if cursor < preview_text.len() {
        preview_spans.push(HighlightSpan {
            text: preview_text[cursor..].to_owned(),
            matched: false,
        });
    }

    let replaced = if replacement.is_empty() {
        String::new()
    } else {
        re.replace_all(text, replacement).into_owned()
    };

    Ok(RegexResult {
        total_matches,
        matches,
        preview_spans,
        preview_truncated: char_truncated || match_truncated || total_matches > MAX_MATCHES,
        replaced,
    })
}

fn truncate_chars(s: &str, max_chars: usize) -> (&str, bool) {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => (&s[..byte_idx], true),
        None => (s, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_groups_and_replacement() {
        let res = evaluate_regex(
            r"(?P<user>\w+)@(?P<host>[\w.-]+)",
            RegexFlags::default(),
            "Contact ada@example.com or bob@rust.org!",
            "${user}[at]${host}",
        )
        .unwrap();
        assert_eq!(res.total_matches, 2);
        assert_eq!(res.matches[0].text, "ada@example.com");
        assert_eq!(res.matches[0].groups, vec!["user=ada", "host=example.com"]);
        assert_eq!(
            res.replaced,
            "Contact ada[at]example.com or bob[at]rust.org!"
        );
        assert!(res.preview_spans.iter().any(|s| s.matched));
    }

    #[test]
    fn case_insensitive_and_invalid_pattern() {
        let res = evaluate_regex(
            "hello",
            RegexFlags {
                case_insensitive: true,
                ..Default::default()
            },
            "HELLO world",
            "",
        )
        .unwrap();
        assert_eq!(res.total_matches, 1);
        assert!(evaluate_regex("[unclosed", RegexFlags::default(), "abc", "").is_err());
    }

    #[test]
    fn all_presets_compile_and_match_their_samples() {
        for preset in REGEX_PRESETS {
            let res = evaluate_regex(preset.pattern, RegexFlags::default(), preset.sample, "")
                .unwrap_or_else(|e| panic!("preset {} failed: {e}", preset.id));
            assert!(
                res.total_matches >= 1,
                "preset {} did not match its own sample",
                preset.id
            );
        }
    }
}
