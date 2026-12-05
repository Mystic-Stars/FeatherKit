//! QR code generation to crisp monochrome RGBA buffers and PNG bytes.

use qrcode::{Color as QrColor, EcLevel, QrCode};

use crate::{CoreError, CoreResult};

/// QR error correction level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QrEcLevel {
    Low,
    #[default]
    Medium,
    Quartile,
    High,
}

impl From<QrEcLevel> for EcLevel {
    fn from(level: QrEcLevel) -> Self {
        match level {
            QrEcLevel::Low => EcLevel::L,
            QrEcLevel::Medium => EcLevel::M,
            QrEcLevel::Quartile => EcLevel::Q,
            QrEcLevel::High => EcLevel::H,
        }
    }
}

/// Generated QR code image data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrImage {
    /// Image width and height in pixels (square).
    pub size: u32,
    /// Number of QR modules per side (excluding margin).
    pub modules: usize,
    /// Non-premultiplied RGBA8 pixels (`size * size * 4`).
    pub rgba: Vec<u8>,
}

/// Generates a monochrome (black on white) QR code image.
pub fn generate_qr(
    text: &str,
    ec_level: QrEcLevel,
    target_px: u32,
    quiet_modules: u32,
) -> CoreResult<QrImage> {
    if text.is_empty() {
        return Err(CoreError::invalid_input("QR content cannot be empty"));
    }
    let code = QrCode::with_error_correction_level(text.as_bytes(), ec_level.into())
        .map_err(|e| CoreError::invalid_input(format!("Failed to encode QR code: {e}")))?;

    let modules = code.width();
    let colors = code.to_colors();
    let margin = quiet_modules.min(16) as usize;
    let total_modules = modules + margin * 2;
    let clamped_target = target_px.clamp(128, 1024) as usize;
    let scale = (clamped_target / total_modules).max(1);
    let size = (total_modules * scale) as u32;

    let mut rgba = vec![255u8; (size as usize) * (size as usize) * 4];
    for my in 0..modules {
        for mx in 0..modules {
            if colors[my * modules + mx] == QrColor::Dark {
                let px_start = (mx + margin) * scale;
                let py_start = (my + margin) * scale;
                for dy in 0..scale {
                    let row_offset = (py_start + dy) * (size as usize);
                    for dx in 0..scale {
                        let idx = (row_offset + px_start + dx) * 4;
                        rgba[idx] = 0;
                        rgba[idx + 1] = 0;
                        rgba[idx + 2] = 0;
                        rgba[idx + 3] = 255;
                    }
                }
            }
        }
    }

    Ok(QrImage {
        size,
        modules,
        rgba,
    })
}

/// Encodes an RGBA8 image into PNG bytes suitable for saving to disk.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> CoreResult<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| CoreError::Io(e.to_string()))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| CoreError::Io(e.to_string()))?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_qr_and_encodes_png() {
        let img = generate_qr("https://cpui.io", QrEcLevel::Medium, 256, 2).unwrap();
        assert!(img.size >= 128);
        assert_eq!(
            img.rgba.len(),
            (img.size as usize) * (img.size as usize) * 4
        );
        let png_bytes = encode_rgba_png(img.size, img.size, &img.rgba).unwrap();
        assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn empty_qr_rejected() {
        assert!(generate_qr("", QrEcLevel::Low, 256, 2).is_err());
    }
}
