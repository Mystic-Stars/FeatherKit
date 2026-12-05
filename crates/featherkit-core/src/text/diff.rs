//! Text diff engine supporting line, word, and character granularity with inline highlights.

use similar::{ChangeTag, TextDiff};

/// Comparison granularity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffGranularity {
    #[default]
    Line,
    Word,
    Char,
}

/// Diff configuration options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiffOptions {
    pub granularity: DiffGranularity,
    pub ignore_case: bool,
    pub ignore_trim_whitespace: bool,
}

/// Tag for a single diff row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffRowKind {
    Equal,
    Delete,
    Insert,
}

/// A highlighted segment inside a diff line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffSpan {
    pub text: String,
    pub emphasized: bool,
}

/// One visual row in the diff output list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffRow {
    pub kind: DiffRowKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub spans: Vec<DiffSpan>,
}

/// Complete diff result with summary counters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiffResult {
    pub rows: Vec<DiffRow>,
    pub added: usize,
    pub removed: usize,
}

/// Computes a structured diff between `old_text` and `new_text`.
pub fn compute_diff(old_text: &str, new_text: &str, opts: DiffOptions) -> DiffResult {
    if old_text.is_empty() && new_text.is_empty() {
        return DiffResult::default();
    }

    let norm_old = normalize(old_text, opts);
    let norm_new = normalize(new_text, opts);

    match opts.granularity {
        DiffGranularity::Line => diff_lines(&norm_old, &norm_new),
        DiffGranularity::Word => diff_inline_tokens(&norm_old, &norm_new, false),
        DiffGranularity::Char => diff_inline_tokens(&norm_old, &norm_new, true),
    }
}

fn normalize(text: &str, opts: DiffOptions) -> String {
    let mut s = if opts.ignore_trim_whitespace {
        text.lines().map(str::trim).collect::<Vec<_>>().join("\n")
    } else {
        text.replace("\r\n", "\n")
    };
    if opts.ignore_case {
        s = s.to_lowercase();
    }
    s
}

fn diff_lines(old: &str, new: &str) -> DiffResult {
    let old_norm = if old.is_empty() || old.ends_with('\n') {
        old.to_owned()
    } else {
        format!("{old}\n")
    };
    let new_norm = if new.is_empty() || new.ends_with('\n') {
        new.to_owned()
    } else {
        format!("{new}\n")
    };
    let diff = TextDiff::from_lines(&old_norm, &new_norm);
    let mut rows = Vec::new();
    let mut added = 0usize;
    let mut removed = 0usize;

    for op in diff.ops() {
        for change in diff.iter_inline_changes(op) {
            let kind = match change.tag() {
                ChangeTag::Equal => DiffRowKind::Equal,
                ChangeTag::Delete => {
                    removed += 1;
                    DiffRowKind::Delete
                }
                ChangeTag::Insert => {
                    added += 1;
                    DiffRowKind::Insert
                }
            };
            let mut spans: Vec<DiffSpan> = change
                .iter_strings_lossy()
                .map(|(emphasized, val)| DiffSpan {
                    text: val.trim_end_matches('\n').to_owned(),
                    emphasized,
                })
                .filter(|s| !s.text.is_empty())
                .collect();
            if spans.is_empty() {
                spans.push(DiffSpan {
                    text: String::new(),
                    emphasized: false,
                });
            }
            rows.push(DiffRow {
                kind,
                old_line: change.old_index().map(|i| i + 1),
                new_line: change.new_index().map(|i| i + 1),
                spans,
            });
        }
    }

    DiffResult {
        rows,
        added,
        removed,
    }
}

fn diff_inline_tokens(old: &str, new: &str, by_char: bool) -> DiffResult {
    let diff = if by_char {
        TextDiff::from_chars(old, new)
    } else {
        TextDiff::from_words(old, new)
    };
    let mut old_spans = Vec::new();
    let mut new_spans = Vec::new();
    let mut added = 0usize;
    let mut removed = 0usize;

    for change in diff.iter_all_changes() {
        let text = change.value().replace('\n', "↵");
        match change.tag() {
            ChangeTag::Equal => {
                old_spans.push(DiffSpan {
                    text: text.clone(),
                    emphasized: false,
                });
                new_spans.push(DiffSpan {
                    text,
                    emphasized: false,
                });
            }
            ChangeTag::Delete => {
                removed += 1;
                old_spans.push(DiffSpan {
                    text,
                    emphasized: true,
                });
            }
            ChangeTag::Insert => {
                added += 1;
                new_spans.push(DiffSpan {
                    text,
                    emphasized: true,
                });
            }
        }
    }

    let rows = vec![
        DiffRow {
            kind: DiffRowKind::Delete,
            old_line: Some(1),
            new_line: None,
            spans: old_spans,
        },
        DiffRow {
            kind: DiffRowKind::Insert,
            old_line: None,
            new_line: Some(1),
            spans: new_spans,
        },
    ];

    DiffResult {
        rows,
        added,
        removed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_diff_counts_and_inline_emphasis() {
        let res = compute_diff(
            "hello world\nkeep",
            "hello rust\nkeep\nnew",
            DiffOptions::default(),
        );
        assert_eq!(res.removed, 1);
        assert_eq!(res.added, 2);
        assert!(
            res.rows
                .iter()
                .any(|r| r.spans.iter().any(|s| s.emphasized))
        );
    }

    #[test]
    fn ignore_case_and_whitespace() {
        let res = compute_diff(
            "  Hello  ",
            "hello",
            DiffOptions {
                granularity: DiffGranularity::Line,
                ignore_case: true,
                ignore_trim_whitespace: true,
            },
        );
        assert_eq!(res.added, 0);
        assert_eq!(res.removed, 0);
    }
}
