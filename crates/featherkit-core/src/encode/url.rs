//! URL percent-encoding/decoding and component/query parsing.

use percent_encoding::{
    AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode,
};
use url::Url;

use crate::{CoreError, CoreResult};

/// Unreserved RFC 3986 characters left intact by `encodeURIComponent` (`A-Z a-z 0-9 - _ . ! ~ * ' ( )`).
const COMPONENT_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// Reserved URI characters left intact by `encodeURI`.
const FULL_URI_SET: &AsciiSet = &COMPONENT_SET
    .remove(b';')
    .remove(b',')
    .remove(b'/')
    .remove(b'?')
    .remove(b':')
    .remove(b'@')
    .remove(b'&')
    .remove(b'=')
    .remove(b'+')
    .remove(b'$')
    .remove(b'#');

/// Percent-encoding profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UrlMode {
    /// Like JavaScript `encodeURIComponent`.
    #[default]
    Component,
    /// Like JavaScript `encodeURI` (preserves URI delimiters).
    FullUri,
    /// `application/x-www-form-urlencoded` (spaces encoded as `+`).
    Form,
}

/// Structured components extracted from a valid URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    pub scheme: String,
    pub host: String,
    pub port: Option<u16>,
    pub path: String,
    pub fragment: Option<String>,
    pub query_params: Vec<(String, String)>,
}

/// Encodes `input` using the selected [`UrlMode`].
pub fn encode_url(input: &str, mode: UrlMode) -> String {
    if input.is_empty() {
        return String::new();
    }
    match mode {
        UrlMode::Component => utf8_percent_encode(input, COMPONENT_SET).to_string(),
        UrlMode::FullUri => {
            let _ = CONTROLS;
            utf8_percent_encode(input, FULL_URI_SET).to_string()
        }
        UrlMode::Form => url::form_urlencoded::byte_serialize(input.as_bytes()).collect(),
    }
}

/// Decodes a percent-encoded string using the selected [`UrlMode`].
pub fn decode_url(input: &str, mode: UrlMode) -> CoreResult<String> {
    if input.is_empty() {
        return Ok(String::new());
    }
    let normalized = if mode == UrlMode::Form {
        input.replace('+', " ")
    } else {
        input.to_owned()
    };
    percent_decode_str(&normalized)
        .decode_utf8()
        .map(|cow| cow.into_owned())
        .map_err(|err| CoreError::invalid_input(err.to_string()))
}

/// Parses `input` as a full URL if valid, extracting parts and decoded query parameters.
pub fn parse_url(input: &str) -> Option<ParsedUrl> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed = Url::parse(trimmed).ok()?;
    let query_params = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    Some(ParsedUrl {
        scheme: parsed.scheme().to_owned(),
        host: parsed.host_str().unwrap_or_default().to_owned(),
        port: parsed.port(),
        path: parsed.path().to_owned(),
        fragment: parsed.fragment().map(ToOwned::to_owned),
        query_params,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_encode_and_decode() {
        let s = "hello world/中文?a=1&b=2";
        let comp = encode_url(s, UrlMode::Component);
        assert!(comp.contains("%20") && comp.contains("%2F"));
        assert_eq!(decode_url(&comp, UrlMode::Component).unwrap(), s);

        let form = encode_url("a b+c", UrlMode::Form);
        assert_eq!(form, "a+b%2Bc");
        assert_eq!(decode_url(&form, UrlMode::Form).unwrap(), "a b+c");

        let full = encode_url("https://example.com/path 1?q=中文", UrlMode::FullUri);
        assert!(full.starts_with("https://example.com/path%201?q="));
        assert_eq!(
            decode_url(&full, UrlMode::FullUri).unwrap(),
            "https://example.com/path 1?q=中文"
        );
    }

    #[test]
    fn parses_url_and_query_params() {
        let p =
            parse_url("https://api.example.com:8443/v1/items?tag=rust&q=%E4%B8%AD%E6%96%87#top")
                .unwrap();
        assert_eq!(p.scheme, "https");
        assert_eq!(p.host, "api.example.com");
        assert_eq!(p.port, Some(8443));
        assert_eq!(p.path, "/v1/items");
        assert_eq!(p.fragment.as_deref(), Some("top"));
        assert_eq!(
            p.query_params,
            vec![
                ("tag".to_owned(), "rust".to_owned()),
                ("q".to_owned(), "中文".to_owned()),
            ]
        );
    }
}
