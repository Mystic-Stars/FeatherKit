//! Base64 Image encoder/decoder with magic-byte MIME detection and dimension inspection.

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE};

use crate::{CoreError, CoreResult};

/// Supported detected image formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    Webp,
    Bmp,
    Svg,
    Ico,
    Unknown,
}

impl ImageFormat {
    /// Standard MIME type.
    pub const fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
            Self::Bmp => "image/bmp",
            Self::Svg => "image/svg+xml",
            Self::Ico => "image/x-icon",
            Self::Unknown => "application/octet-stream",
        }
    }

    /// Suggested file extension without leading dot.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Gif => "gif",
            Self::Webp => "webp",
            Self::Bmp => "bmp",
            Self::Svg => "svg",
            Self::Ico => "ico",
            Self::Unknown => "bin",
        }
    }

    /// Whether CPUI (`png` + `jpeg` features) can natively preview this format.
    pub const fn previewable_in_cpui(self) -> bool {
        matches!(self, Self::Png | Self::Jpeg)
    }
}

/// Decoded image payload and metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub bytes: Vec<u8>,
    pub format: ImageFormat,
    pub mime: String,
    pub dimensions: Option<(u32, u32)>,
}

/// Detects the image format from leading magic bytes.
pub fn detect_image_format(bytes: &[u8]) -> ImageFormat {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        ImageFormat::Png
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        ImageFormat::Jpeg
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        ImageFormat::Gif
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        ImageFormat::Webp
    } else if bytes.starts_with(b"BM") {
        ImageFormat::Bmp
    } else if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        ImageFormat::Ico
    } else if let Ok(text) = std::str::from_utf8(&bytes[..bytes.len().min(512)])
        && (text.trim_start().starts_with("<svg") || text.contains("<svg"))
    {
        ImageFormat::Svg
    } else {
        ImageFormat::Unknown
    }
}

/// Encodes raw image bytes into Base64, optionally prepending a `data:<mime>;base64,` URI header.
pub fn encode_image_base64(bytes: &[u8], with_data_uri: bool) -> (String, ImageFormat) {
    let format = detect_image_format(bytes);
    let b64 = STANDARD.encode(bytes);
    let output = if with_data_uri {
        format!("data:{};base64,{b64}", format.mime())
    } else {
        b64
    };
    (output, format)
}

/// Decodes a Base64 string (or `data:image/...;base64,...` URI) into image bytes + metadata.
pub fn decode_image_base64(input: &str) -> CoreResult<DecodedImage> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("Empty Base64 input"));
    }

    let (header_mime, payload) = if let Some(rest) = trimmed.strip_prefix("data:") {
        if let Some((meta, data)) = rest.split_once(',') {
            let mime = meta.split(';').next().unwrap_or("").trim();
            (Some(mime.to_owned()), data)
        } else {
            (None, trimmed)
        }
    } else {
        (None, trimmed)
    };

    let cleaned: String = payload
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    let bytes = STANDARD
        .decode(&cleaned)
        .or_else(|_| URL_SAFE.decode(&cleaned))
        .map_err(|e| CoreError::invalid_input(format!("Invalid Base64 image data: {e}")))?;

    let format = detect_image_format(&bytes);
    let mime = if format != ImageFormat::Unknown {
        format.mime().to_owned()
    } else {
        header_mime.unwrap_or_else(|| format.mime().to_owned())
    };
    let dimensions = inspect_dimensions(&bytes, format);

    Ok(DecodedImage {
        bytes,
        format,
        mime,
        dimensions,
    })
}

fn inspect_dimensions(bytes: &[u8], format: ImageFormat) -> Option<(u32, u32)> {
    match format {
        ImageFormat::Png if bytes.len() >= 24 => {
            let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            Some((w, h))
        }
        ImageFormat::Gif if bytes.len() >= 10 => {
            let w = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
            let h = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
            Some((w, h))
        }
        ImageFormat::Bmp if bytes.len() >= 26 => {
            let w = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]).unsigned_abs();
            let h = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]).unsigned_abs();
            Some((w, h))
        }
        ImageFormat::Jpeg => parse_jpeg_dimensions(bytes),
        _ => None,
    }
}

fn parse_jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2usize;
    while i + 9 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }
        if matches!(
            marker,
            0xC0 | 0xC1
                | 0xC2
                | 0xC3
                | 0xC5
                | 0xC6
                | 0xC7
                | 0xC9
                | 0xCA
                | 0xCB
                | 0xCD
                | 0xCE
                | 0xCF
        ) && i + 7 <= bytes.len()
        {
            let h = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let w = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            return Some((w, h));
        }
        i += seg_len;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::qr::encode_rgba_png;

    #[test]
    fn roundtrip_png_data_uri() {
        let png = encode_rgba_png(2, 3, &[255u8; 2 * 3 * 4]).unwrap();
        let (b64, fmt) = encode_image_base64(&png, true);
        assert_eq!(fmt, ImageFormat::Png);
        assert!(b64.starts_with("data:image/png;base64,"));

        let dec = decode_image_base64(&b64).unwrap();
        assert_eq!(dec.format, ImageFormat::Png);
        assert_eq!(dec.dimensions, Some((2, 3)));
        assert_eq!(dec.bytes, png);
    }
}
