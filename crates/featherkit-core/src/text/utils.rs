//! Text case conversions, line operations, character transforms, and live statistics.

use std::cmp::Ordering;
use std::collections::HashSet;

use heck::{
    ToKebabCase, ToLowerCamelCase, ToPascalCase, ToShoutySnakeCase, ToSnakeCase, ToTitleCase,
};
use rand::seq::SliceRandom;

/// Available text transformations in the Text Utilities tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTransform {
    // Case
    Upper,
    Lower,
    Title,
    Sentence,
    Camel,
    Pascal,
    Snake,
    Constant,
    Kebab,
    Dot,
    // Lines
    SortAsc,
    SortDesc,
    SortNatural,
    ReverseLines,
    DedupLines,
    RemoveEmptyLines,
    TrimLines,
    ShuffleLines,
    NumberLines,
    // Other
    ReverseText,
    ToHalfwidth,
    ToFullwidth,
}

/// Live text metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextStats {
    pub chars: usize,
    pub non_whitespace: usize,
    pub utf8_bytes: usize,
    pub words: usize,
    pub lines: usize,
    pub paragraphs: usize,
    pub cjk_chars: usize,
    pub read_seconds: usize,
}

/// Computes live statistics for `input`.
pub fn compute_stats(input: &str) -> TextStats {
    if input.is_empty() {
        return TextStats::default();
    }

    let mut chars = 0usize;
    let mut non_whitespace = 0usize;
    let mut cjk_chars = 0usize;
    for ch in input.chars() {
        chars += 1;
        if !ch.is_whitespace() {
            non_whitespace += 1;
        }
        if is_cjk(ch) {
            cjk_chars += 1;
        }
    }

    let latin_words = input.split_whitespace().count();
    let words = if cjk_chars > 0 && latin_words < cjk_chars {
        // Blend CJK characters + whitespace-delimited non-CJK tokens for realistic count
        let non_cjk_words = input
            .split(|c: char| c.is_whitespace() || is_cjk(c))
            .filter(|s| !s.is_empty())
            .count();
        cjk_chars + non_cjk_words
    } else {
        latin_words
    };

    let lines = input.lines().count();
    let mut paragraphs = 0usize;
    let mut in_para = false;
    for line in input.lines() {
        if line.trim().is_empty() {
            in_para = false;
        } else if !in_para {
            paragraphs += 1;
            in_para = true;
        }
    }

    // Estimate reading time: ~220 words/min (~3.67 words/sec)
    let read_seconds = if words == 0 {
        0
    } else {
        ((words as f64 / 220.0) * 60.0).ceil() as usize
    };

    TextStats {
        chars,
        non_whitespace,
        utf8_bytes: input.len(),
        words,
        lines,
        paragraphs,
        cjk_chars,
        read_seconds,
    }
}

/// Applies `transform` to `input` and returns the transformed string.
pub fn apply_transform(input: &str, transform: TextTransform) -> String {
    if input.is_empty() {
        return String::new();
    }

    match transform {
        TextTransform::Upper => input.to_uppercase(),
        TextTransform::Lower => input.to_lowercase(),
        TextTransform::Title => map_lines(input, |line| line.to_title_case()),
        TextTransform::Sentence => map_lines(input, to_sentence_case),
        TextTransform::Camel => map_lines(input, |line| line.to_lower_camel_case()),
        TextTransform::Pascal => map_lines(input, |line| line.to_pascal_case()),
        TextTransform::Snake => map_lines(input, |line| line.to_snake_case()),
        TextTransform::Constant => map_lines(input, |line| line.to_shouty_snake_case()),
        TextTransform::Kebab => map_lines(input, |line| line.to_kebab_case()),
        TextTransform::Dot => map_lines(input, |line| line.to_snake_case().replace('_', ".")),
        TextTransform::SortAsc => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.sort();
            lines.join("\n")
        }
        TextTransform::SortDesc => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.sort();
            lines.reverse();
            lines.join("\n")
        }
        TextTransform::SortNatural => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.sort_by(|a, b| natural_cmp(a, b));
            lines.join("\n")
        }
        TextTransform::ReverseLines => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.reverse();
            lines.join("\n")
        }
        TextTransform::DedupLines => {
            let mut seen = HashSet::new();
            let lines: Vec<&str> = input.lines().filter(|line| seen.insert(*line)).collect();
            lines.join("\n")
        }
        TextTransform::RemoveEmptyLines => input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        TextTransform::TrimLines => input.lines().map(str::trim).collect::<Vec<_>>().join("\n"),
        TextTransform::ShuffleLines => {
            let mut lines: Vec<&str> = input.lines().collect();
            let mut rng = rand::rng();
            lines.shuffle(&mut rng);
            lines.join("\n")
        }
        TextTransform::NumberLines => {
            let lines: Vec<&str> = input.lines().collect();
            let width = lines.len().max(1).to_string().len();
            lines
                .iter()
                .enumerate()
                .map(|(i, line)| format!("{:>width$}. {line}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        }
        TextTransform::ReverseText => input.chars().rev().collect(),
        TextTransform::ToHalfwidth => input.chars().map(fullwidth_to_halfwidth).collect(),
        TextTransform::ToFullwidth => input.chars().map(halfwidth_to_fullwidth).collect(),
    }
}

fn map_lines(input: &str, f: impl Fn(&str) -> String) -> String {
    input
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                f(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn to_sentence_case(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut capitalize_next = true;
    for ch in line.chars() {
        if capitalize_next && ch.is_alphabetic() {
            for upper in ch.to_uppercase() {
                out.push(upper);
            }
            capitalize_next = false;
        } else {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            if matches!(ch, '.' | '!' | '?' | '。' | '！' | '？') {
                capitalize_next = true;
            }
        }
    }
    out
}

fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();
    loop {
        match (ia.peek().copied(), ib.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) if ca.is_ascii_digit() && cb.is_ascii_digit() => {
                let na = take_digits(&mut ia);
                let nb = take_digits(&mut ib);
                let ord = na
                    .trim_start_matches('0')
                    .len()
                    .cmp(&nb.trim_start_matches('0').len())
                    .then_with(|| na.trim_start_matches('0').cmp(nb.trim_start_matches('0')))
                    .then_with(|| na.len().cmp(&nb.len()));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(ca), Some(cb)) => {
                ia.next();
                ib.next();
                let ord = ca
                    .to_ascii_lowercase()
                    .cmp(&cb.to_ascii_lowercase())
                    .then_with(|| ca.cmp(&cb));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

fn take_digits(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut out = String::new();
    while let Some(&c) = it.peek() {
        if c.is_ascii_digit() {
            out.push(c);
            it.next();
        } else {
            break;
        }
    }
    out
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x20000..=0x2A6DF | 0xF900..=0xFAFF
    )
}

fn fullwidth_to_halfwidth(ch: char) -> char {
    match ch as u32 {
        0x3000 => ' ',
        c @ 0xFF01..=0xFF5E => char::from_u32(c - 0xFEE0).unwrap_or(ch),
        _ => ch,
    }
}

fn halfwidth_to_fullwidth(ch: char) -> char {
    match ch as u32 {
        0x20 => '\u{3000}',
        c @ 0x21..=0x7E => char::from_u32(c + 0xFEE0).unwrap_or(ch),
        _ => ch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_line_transforms() {
        assert_eq!(
            apply_transform("hello world", TextTransform::Camel),
            "helloWorld"
        );
        assert_eq!(
            apply_transform("hello world", TextTransform::Snake),
            "hello_world"
        );
        assert_eq!(
            apply_transform("hello world", TextTransform::Kebab),
            "hello-world"
        );
        assert_eq!(
            apply_transform("hello world", TextTransform::Dot),
            "hello.world"
        );
        assert_eq!(
            apply_transform("item10\nitem2\nitem1", TextTransform::SortNatural),
            "item1\nitem2\nitem10"
        );
        assert_eq!(
            apply_transform("a\nb\na\nc", TextTransform::DedupLines),
            "a\nb\nc"
        );
    }

    #[test]
    fn fullwidth_halfwidth_and_stats() {
        let fw = apply_transform("Hello 123!", TextTransform::ToFullwidth);
        assert_eq!(
            apply_transform(&fw, TextTransform::ToHalfwidth),
            "Hello 123!"
        );

        let stats = compute_stats("Hello world\n\n你好世界");
        assert_eq!(stats.lines, 3);
        assert_eq!(stats.paragraphs, 2);
        assert_eq!(stats.cjk_chars, 4);
        assert_eq!(stats.words, 6);
    }
}
