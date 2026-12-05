//! String escape and unescape for JSON, C/JavaScript, Unicode, and SQL styles.

use std::fmt::Write as _;

use crate::{CoreError, CoreResult};

/// Escaping style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EscapeStyle {
    #[default]
    Json,
    CJavaScript,
    Unicode,
    Sql,
}

/// Escapes `input` according to `style`.
pub fn escape_string(input: &str, style: EscapeStyle) -> String {
    if input.is_empty() {
        return String::new();
    }
    match style {
        EscapeStyle::Json => {
            let quoted = serde_json::to_string(input).unwrap_or_default();
            quoted
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(&quoted)
                .to_owned()
        }
        EscapeStyle::CJavaScript => {
            let mut out = String::with_capacity(input.len() + 16);
            for ch in input.chars() {
                match ch {
                    '\\' => out.push_str("\\\\"),
                    '"' => out.push_str("\\\""),
                    '\'' => out.push_str("\\'"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    '\0' => out.push_str("\\0"),
                    '\x08' => out.push_str("\\b"),
                    '\x0c' => out.push_str("\\f"),
                    c if (c as u32) < 0x20 => {
                        let _ = write!(out, "\\x{:02x}", c as u32);
                    }
                    c => out.push(c),
                }
            }
            out
        }
        EscapeStyle::Unicode => {
            let mut out = String::with_capacity(input.len() * 2);
            for ch in input.chars() {
                if ch.is_ascii() && !ch.is_ascii_control() && ch != '\\' {
                    out.push(ch);
                } else {
                    let mut buf = [0u16; 2];
                    for unit in ch.encode_utf16(&mut buf) {
                        let _ = write!(out, "\\u{unit:04X}");
                    }
                }
            }
            out
        }
        EscapeStyle::Sql => input.replace('\'', "''"),
    }
}

/// Unescapes `input` according to `style`.
pub fn unescape_string(input: &str, style: EscapeStyle) -> CoreResult<String> {
    if input.is_empty() {
        return Ok(String::new());
    }
    match style {
        EscapeStyle::Json => {
            let wrapped = format!("\"{input}\"");
            serde_json::from_str::<String>(&wrapped)
                .map_err(|e| CoreError::invalid_input(format!("Invalid JSON escape sequence: {e}")))
        }
        EscapeStyle::CJavaScript | EscapeStyle::Unicode => unescape_c_unicode(input),
        EscapeStyle::Sql => Ok(input.replace("''", "'")),
    }
}

fn unescape_c_unicode(input: &str) -> CoreResult<String> {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(next) = chars.next() else {
            return Err(CoreError::invalid_input(
                "Trailing backslash in escape sequence",
            ));
        };
        match next {
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            '/' => out.push('/'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'b' => out.push('\x08'),
            'f' => out.push('\x0c'),
            '0' => out.push('\0'),
            'x' => {
                let hex = take_hex(&mut chars, 2)?;
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| CoreError::invalid_input(format!("Invalid \\x{hex}")))?;
                let c = char::from_u32(code)
                    .ok_or_else(|| CoreError::invalid_input("Invalid Unicode scalar"))?;
                out.push(c);
            }
            'u' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    let mut hex = String::new();
                    let mut closed = false;
                    for c in chars.by_ref() {
                        if c == '}' {
                            closed = true;
                            break;
                        }
                        hex.push(c);
                    }
                    if !closed || hex.is_empty() {
                        return Err(CoreError::invalid_input("Malformed \\u{...} escape"));
                    }
                    let code = u32::from_str_radix(&hex, 16)
                        .map_err(|_| CoreError::invalid_input(format!("Invalid \\u{{{hex}}}")))?;
                    let c = char::from_u32(code)
                        .ok_or_else(|| CoreError::invalid_input("Invalid Unicode scalar"))?;
                    out.push(c);
                } else {
                    let hex = take_hex(&mut chars, 4)?;
                    let unit = u16::from_str_radix(&hex, 16)
                        .map_err(|_| CoreError::invalid_input(format!("Invalid \\u{hex}")))?;
                    if (0xD800..=0xDBFF).contains(&unit) {
                        // Surrogate pair
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err(CoreError::invalid_input("Unpaired high surrogate"));
                        }
                        let low_hex = take_hex(&mut chars, 4)?;
                        let low = u16::from_str_radix(&low_hex, 16).map_err(|_| {
                            CoreError::invalid_input(format!("Invalid low surrogate \\u{low_hex}"))
                        })?;
                        let decoded: String = char::decode_utf16([unit, low])
                            .collect::<Result<_, _>>()
                            .map_err(|_| {
                                CoreError::invalid_input("Invalid UTF-16 surrogate pair")
                            })?;
                        out.push_str(&decoded);
                    } else {
                        let c = char::from_u32(u32::from(unit))
                            .ok_or_else(|| CoreError::invalid_input("Invalid UTF-16 unit"))?;
                        out.push(c);
                    }
                }
            }
            other => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    Ok(out)
}

fn take_hex(it: &mut std::iter::Peekable<std::str::Chars<'_>>, len: usize) -> CoreResult<String> {
    let mut s = String::with_capacity(len);
    for _ in 0..len {
        match it.next() {
            Some(c) if c.is_ascii_hexdigit() => s.push(c),
            _ => {
                return Err(CoreError::invalid_input(
                    "Expected hex digits in escape sequence",
                ));
            }
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_styles() {
        let sample = "Line 1\n\"quoted\" 'single' \\ 你好 🪶";
        for style in [
            EscapeStyle::Json,
            EscapeStyle::CJavaScript,
            EscapeStyle::Unicode,
            EscapeStyle::Sql,
        ] {
            let esc = escape_string(sample, style);
            let back = unescape_string(&esc, style).unwrap();
            assert_eq!(back, sample, "failed for {style:?}");
        }
    }

    #[test]
    fn invalid_escape_fails() {
        assert!(unescape_string("abc\\", EscapeStyle::CJavaScript).is_err());
        assert!(unescape_string("\\u12", EscapeStyle::Unicode).is_err());
    }
}
