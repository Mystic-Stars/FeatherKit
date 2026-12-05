//! HTML entity encoding and decoding.

/// Scope of characters encoded by [`encode_html`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HtmlScope {
    /// Encode only HTML special syntax characters (`&`, `<`, `>`, `"`, `'`).
    #[default]
    SpecialOnly,
    /// Encode HTML special characters plus all non-ASCII characters as decimal numeric entities.
    AllNonAscii,
}

/// Encodes text into HTML entities according to `scope`.
pub fn encode_html(input: &str, scope: HtmlScope) -> String {
    if input.is_empty() {
        return String::new();
    }
    match scope {
        HtmlScope::SpecialOnly => html_escape::encode_safe(input).into_owned(),
        HtmlScope::AllNonAscii => {
            use std::fmt::Write as _;
            let mut out = String::with_capacity(input.len() * 2);
            for ch in input.chars() {
                match ch {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '"' => out.push_str("&quot;"),
                    '\'' => out.push_str("&#x27;"),
                    c if !c.is_ascii() => {
                        let _ = write!(out, "&#{};", c as u32);
                    }
                    c => out.push(c),
                }
            }
            out
        }
    }
}

/// Decodes named and numeric HTML entities back to UTF-8 text.
pub fn decode_html(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    html_escape::decode_html_entities(input).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_and_non_ascii_roundtrip() {
        let src = r#"<div class="a">'Hello' & 世界</div>"#;
        let special = encode_html(src, HtmlScope::SpecialOnly);
        assert!(special.contains("&lt;div") && special.contains("世界"));
        assert_eq!(decode_html(&special), src);

        let all = encode_html(src, HtmlScope::AllNonAscii);
        assert!(!all.contains('世'));
        assert!(all.contains("&#19990;"));
        assert_eq!(decode_html(&all), src);
    }

    #[test]
    fn empty_input() {
        assert_eq!(encode_html("", HtmlScope::SpecialOnly), "");
        assert_eq!(decode_html(""), "");
    }
}
