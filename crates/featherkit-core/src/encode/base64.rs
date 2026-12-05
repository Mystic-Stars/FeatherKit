//! Base64 text encoding and decoding with URL-safe, no-padding, and binary hex preview support.

use base64::Engine as _;
use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};

use crate::{CoreError, CoreResult};

/// Maximum number of binary bytes rendered in the hexadecimal preview.
const HEX_PREVIEW_LIMIT: usize = 4096;

/// Configuration for Base64 text encoding and decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Base64Options {
    /// Use the URL- and filename-safe alphabet (`-` and `_` instead of `+` and `/`).
    pub url_safe: bool,
    /// Omit trailing `=` padding characters when encoding.
    pub no_pad: bool,
}

/// Result of decoding a Base64 payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Base64Decoded {
    /// Raw decoded bytes.
    pub bytes: Vec<u8>,
    /// UTF-8 text if `bytes` is valid UTF-8, or `None` for binary payloads.
    pub text: Option<String>,
    /// Formatted hexadecimal dump (populated when `text` is `None`).
    pub hex_preview: String,
}

fn build_engine(opts: Base64Options) -> GeneralPurpose {
    let alpha = if opts.url_safe {
        alphabet::URL_SAFE
    } else {
        alphabet::STANDARD
    };
    let config = GeneralPurposeConfig::new()
        .with_encode_padding(!opts.no_pad)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent);
    GeneralPurpose::new(&alpha, config)
}

/// Encodes raw bytes into Base64 according to `opts`.
pub fn encode_bytes(bytes: &[u8], opts: Base64Options) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    build_engine(opts).encode(bytes)
}

/// Encodes UTF-8 text into Base64 according to `opts`.
pub fn encode_text(input: &str, opts: Base64Options) -> String {
    encode_bytes(input.as_bytes(), opts)
}

/// Decodes a Base64 string (ignoring ASCII whitespace) into raw bytes and optional UTF-8 text.
pub fn decode_text(input: &str, opts: Base64Options) -> CoreResult<Base64Decoded> {
    let cleaned: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if cleaned.is_empty() {
        return Ok(Base64Decoded {
            bytes: Vec::new(),
            text: Some(String::new()),
            hex_preview: String::new(),
        });
    }

    let bytes = build_engine(opts)
        .decode(&cleaned)
        .map_err(|err| CoreError::invalid_input(err.to_string()))?;

    match String::from_utf8(bytes.clone()) {
        Ok(text) => Ok(Base64Decoded {
            bytes,
            text: Some(text),
            hex_preview: String::new(),
        }),
        Err(_) => {
            let hex_preview = format_hex_dump(&bytes, HEX_PREVIEW_LIMIT);
            Ok(Base64Decoded {
                bytes,
                text: None,
                hex_preview,
            })
        }
    }
}

/// Formats binary bytes into a readable offset + hex + ASCII dump up to `max_bytes`.
pub fn format_hex_dump(bytes: &[u8], max_bytes: usize) -> String {
    use std::fmt::Write as _;

    let shown = bytes.len().min(max_bytes);
    let mut out = String::with_capacity(shown * 4 + 64);
    for (row, chunk) in bytes[..shown].chunks(16).enumerate() {
        let _ = write!(out, "{:08x}: ", row * 16);
        for i in 0..16 {
            if let Some(b) = chunk.get(i) {
                let _ = write!(out, "{b:02x} ");
            } else {
                out.push_str("   ");
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push(' ');
        for &b in chunk {
            let ch = if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                '.'
            };
            out.push(ch);
        }
        out.push('\n');
    }
    if bytes.len() > max_bytes {
        let _ = writeln!(
            out,
            "... ({} bytes total, showing first {} bytes)",
            bytes.len(),
            max_bytes
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_standard_and_unicode() {
        let opts = Base64Options::default();
        let text = "Hello, FeatherKit! 轻量化工具箱 🪶\nLine 2";
        let encoded = encode_text(text, opts);
        let decoded = decode_text(&encoded, opts).unwrap();
        assert_eq!(decoded.text.as_deref(), Some(text));
        assert!(decoded.hex_preview.is_empty());
    }

    #[test]
    fn empty_input_returns_empty() {
        let opts = Base64Options::default();
        assert_eq!(encode_text("", opts), "");
        let decoded = decode_text("   \r\n\t ", opts).unwrap();
        assert_eq!(decoded.text.as_deref(), Some(""));
        assert!(decoded.bytes.is_empty());
    }

    #[test]
    fn url_safe_and_no_padding() {
        let opts = Base64Options {
            url_safe: true,
            no_pad: true,
        };
        let raw = [0xfb, 0xff, 0xfe, 0x01];
        let encoded = encode_bytes(&raw, opts);
        assert!(!encoded.contains('+'));
        assert!(!encoded.contains('/'));
        assert!(!encoded.contains('='));
        let decoded = decode_text(&encoded, opts).unwrap();
        assert_eq!(decoded.bytes, raw);
        assert!(decoded.text.is_none());
        assert!(decoded.hex_preview.contains("fb ff fe 01"));
    }

    #[test]
    fn decode_ignores_whitespace() {
        let opts = Base64Options::default();
        let decoded = decode_text("SGVs\r\nbG8g\tV29ybGQ=", opts).unwrap();
        assert_eq!(decoded.text.as_deref(), Some("Hello World"));
    }

    #[test]
    fn invalid_base64_returns_error() {
        let opts = Base64Options::default();
        let err = decode_text("!!!not-valid-base64!!!", opts).unwrap_err();
        assert!(!err.to_string().is_empty());
    }
}
