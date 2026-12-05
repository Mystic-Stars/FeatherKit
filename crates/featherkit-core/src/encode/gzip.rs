//! GZip compression (text -> gzip -> Base64) and decompression (Base64 -> gzip -> text).

use std::io::{Read, Write};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::{CoreError, CoreResult};

/// Compression statistics alongside the output payload.
#[derive(Debug, Clone, PartialEq)]
pub struct GzipResult {
    pub output: String,
    pub original_bytes: usize,
    pub compressed_bytes: usize,
}

impl GzipResult {
    /// Percentage reduction (positive = smaller, negative = expanded).
    pub fn savings_percent(&self) -> f64 {
        if self.original_bytes == 0 {
            return 0.0;
        }
        (1.0 - self.compressed_bytes as f64 / self.original_bytes as f64) * 100.0
    }
}

/// Compresses UTF-8 text with GZip (`level` clamped to `0..=9`) and Base64-encodes the bytes.
pub fn compress_text(input: &str, level: u32) -> CoreResult<GzipResult> {
    if input.is_empty() {
        return Ok(GzipResult {
            output: String::new(),
            original_bytes: 0,
            compressed_bytes: 0,
        });
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::new(level.min(9)));
    encoder.write_all(input.as_bytes())?;
    let compressed = encoder.finish()?;
    let compressed_bytes = compressed.len();
    let output = STANDARD.encode(&compressed);
    Ok(GzipResult {
        output,
        original_bytes: input.len(),
        compressed_bytes,
    })
}

/// Decodes a Base64-encoded GZip payload back into UTF-8 text.
pub fn decompress_text(input: &str) -> CoreResult<GzipResult> {
    let cleaned: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if cleaned.is_empty() {
        return Ok(GzipResult {
            output: String::new(),
            original_bytes: 0,
            compressed_bytes: 0,
        });
    }
    let compressed = STANDARD
        .decode(&cleaned)
        .map_err(|e| CoreError::invalid_input(format!("Invalid Base64: {e}")))?;
    let compressed_bytes = compressed.len();

    let mut decoder = GzDecoder::new(compressed.as_slice());
    let mut raw = Vec::new();
    decoder
        .read_to_end(&mut raw)
        .map_err(|e| CoreError::invalid_input(format!("Invalid GZip stream: {e}")))?;
    let original_bytes = raw.len();
    let output = String::from_utf8(raw)
        .map_err(|_| CoreError::invalid_input("Decompressed payload is not valid UTF-8"))?;

    Ok(GzipResult {
        output,
        original_bytes,
        compressed_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_savings() {
        let src = "FeatherKit lightweight developer toolkit! ".repeat(20);
        let c = compress_text(&src, 6).unwrap();
        assert!(c.output.starts_with("H4sI"));
        assert!(c.savings_percent() > 50.0);
        let d = decompress_text(&c.output).unwrap();
        assert_eq!(d.output, src);
    }

    #[test]
    fn invalid_gzip_fails() {
        assert!(decompress_text("SGVsbG8=").is_err());
    }
}
