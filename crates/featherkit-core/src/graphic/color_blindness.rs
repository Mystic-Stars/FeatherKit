//! Color vision deficiency (color blindness) simulator using linear sRGB matrices.
//!
//! Uses standard Viénot (1999) / Machado (2009) 3x3 simulation matrices in linear light space
//! for accurate color and PNG image simulation with zero extra external dependencies.

use std::io::Cursor;

use crate::graphic::color::Rgba8;
use crate::{CoreError, CoreResult};

/// Maximum image dimension accepted for fast CPU-side simulation.
const MAX_SIM_DIM: u32 = 1600;

/// Supported color vision deficiency simulation modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorBlindnessKind {
    /// Red-blind (missing L-cones).
    #[default]
    Protanopia,
    /// Red-weak (anomalous L-cones).
    Protanomaly,
    /// Green-blind (missing M-cones).
    Deuteranopia,
    /// Green-weak (anomalous M-cones).
    Deuteranomaly,
    /// Blue-blind (missing S-cones).
    Tritanopia,
    /// Blue-weak (anomalous S-cones).
    Tritanomaly,
    /// Complete color blindness (monochromacy).
    Achromatopsia,
}

impl ColorBlindnessKind {
    /// All simulation modes in display order.
    pub const ALL: &'static [ColorBlindnessKind] = &[
        Self::Protanopia,
        Self::Protanomaly,
        Self::Deuteranopia,
        Self::Deuteranomaly,
        Self::Tritanopia,
        Self::Tritanomaly,
        Self::Achromatopsia,
    ];

    /// Stable kebab-case key used for i18n lookup (`cb-kind-<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Protanopia => "protanopia",
            Self::Protanomaly => "protanomaly",
            Self::Deuteranopia => "deuteranopia",
            Self::Deuteranomaly => "deuteranomaly",
            Self::Tritanopia => "tritanopia",
            Self::Tritanomaly => "tritanomaly",
            Self::Achromatopsia => "achromatopsia",
        }
    }

    /// Returns the 3x3 linear-RGB transformation matrix for this deficiency.
    const fn matrix(self) -> [[f32; 3]; 3] {
        match self {
            Self::Protanopia => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
            Self::Protanomaly => [
                [0.458_064, 0.679_578, -0.137_642],
                [0.092_785, 0.846_313, 0.060_902],
                [-0.007_494, -0.016_807, 1.024_301],
            ],
            Self::Deuteranopia => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
            Self::Deuteranomaly => [
                [0.547_494, 0.607_765, -0.155_259],
                [0.181_692, 0.781_742, 0.036_566],
                [-0.010_410, 0.027_275, 0.983_136],
            ],
            Self::Tritanopia => [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
            Self::Tritanomaly => [
                [1.017_277, 0.027_029, -0.044_306],
                [-0.006_113, 0.958_479, 0.047_634],
                [0.006_379, 0.248_708, 0.744_913],
            ],
            Self::Achromatopsia => [
                [0.212_6, 0.715_2, 0.072_2],
                [0.212_6, 0.715_2, 0.072_2],
                [0.212_6, 0.715_2, 0.072_2],
            ],
        }
    }
}

/// Decoded RGBA image buffer ready for simulation and bitmap display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Simulates how `color` appears under `kind` color vision deficiency.
pub fn simulate_color(color: Rgba8, kind: ColorBlindnessKind) -> Rgba8 {
    let m = kind.matrix();
    let r = srgb_to_linear(color.r);
    let g = srgb_to_linear(color.g);
    let b = srgb_to_linear(color.b);

    let nr = (m[0][0] * r + m[0][1] * g + m[0][2] * b).clamp(0.0, 1.0);
    let ng = (m[1][0] * r + m[1][1] * g + m[1][2] * b).clamp(0.0, 1.0);
    let nb = (m[2][0] * r + m[2][1] * g + m[2][2] * b).clamp(0.0, 1.0);

    Rgba8::new(
        linear_to_srgb(nr),
        linear_to_srgb(ng),
        linear_to_srgb(nb),
        color.a,
    )
}

/// Simulates an entire RGBA image under `kind`.
pub fn simulate_image(src: &RgbaImage, kind: ColorBlindnessKind) -> RgbaImage {
    let m = kind.matrix();
    let mut out = Vec::with_capacity(src.rgba.len());
    for px in src.rgba.as_chunks::<4>().0 {
        let r = srgb_to_linear(px[0]);
        let g = srgb_to_linear(px[1]);
        let b = srgb_to_linear(px[2]);
        let nr = (m[0][0] * r + m[0][1] * g + m[0][2] * b).clamp(0.0, 1.0);
        let ng = (m[1][0] * r + m[1][1] * g + m[1][2] * b).clamp(0.0, 1.0);
        let nb = (m[2][0] * r + m[2][1] * g + m[2][2] * b).clamp(0.0, 1.0);
        out.push(linear_to_srgb(nr));
        out.push(linear_to_srgb(ng));
        out.push(linear_to_srgb(nb));
        out.push(px[3]);
    }
    RgbaImage {
        width: src.width,
        height: src.height,
        rgba: out,
    }
}

/// Decodes a PNG byte slice into an RGBA image (downscaling if larger than [`MAX_SIM_DIM`]).
pub fn decode_png_rgba(bytes: &[u8]) -> CoreResult<RgbaImage> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|err| CoreError::invalid_input(format!("Invalid PNG image: {err}")))?;
    let buf_len = reader
        .output_buffer_size()
        .ok_or_else(|| CoreError::invalid_input("PNG image dimensions overflow"))?;
    let mut buf = vec![0u8; buf_len];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|err| CoreError::invalid_input(format!("Failed to decode PNG frame: {err}")))?;
    let raw = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for px in raw.as_chunks::<3>().0 {
                out.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for px in raw.as_chunks::<2>().0 {
                out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        png::ColorType::Indexed => {
            return Err(CoreError::invalid_input(
                "Unexpected indexed PNG after expand",
            ));
        }
    };

    let img = RgbaImage {
        width: info.width,
        height: info.height,
        rgba,
    };
    Ok(downscale_if_needed(img, MAX_SIM_DIM))
}

/// Generates a crisp built-in color test chart so users can immediately inspect differences.
pub fn sample_test_chart(width: u32, height: u32) -> RgbaImage {
    let mut rgba = vec![255u8; (width * height * 4) as usize];
    const PALETTE: [(u8, u8, u8); 8] = [
        (220, 38, 38),  // Red
        (234, 88, 12),  // Orange
        (234, 179, 8),  // Yellow
        (22, 163, 74),  // Green
        (13, 148, 136), // Teal
        (37, 99, 235),  // Blue
        (124, 58, 237), // Purple
        (219, 39, 119), // Pink
    ];

    let cols = PALETTE.len() as u32;
    let bar_h = (height * 55) / 100;
    for y in 0..height {
        for x in 0..width {
            let (r, g, b) = if y < bar_h {
                let idx = ((x * cols) / width).min(cols - 1) as usize;
                let (pr, pg, pb) = PALETTE[idx];
                // Embed contrasting inner circles to mimic Ishihara/badge contrast tests.
                let col_w = (width / cols).max(1);
                let cx = idx as f32 * col_w as f32 + col_w as f32 * 0.5;
                let cy = bar_h as f32 * 0.5;
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let radius = (col_w as f32 * 0.28).min(bar_h as f32 * 0.28);
                if dx * dx + dy * dy <= radius * radius {
                    PALETTE[(idx + 3) % PALETTE.len()]
                } else {
                    (pr, pg, pb)
                }
            } else {
                // Smooth hue spectrum strip below the swatches.
                let hue = (x as f32 / width.max(1) as f32) * 360.0;
                let t = (y - bar_h) as f32 / (height - bar_h).max(1) as f32;
                let light = 0.25 + 0.55 * t;
                hsl_to_rgb(hue, 0.85, light)
            };
            let offset = ((y * width + x) * 4) as usize;
            rgba[offset] = r;
            rgba[offset + 1] = g;
            rgba[offset + 2] = b;
            rgba[offset + 3] = 255;
        }
    }
    RgbaImage {
        width,
        height,
        rgba,
    }
}

fn downscale_if_needed(img: RgbaImage, max_dim: u32) -> RgbaImage {
    let largest = img.width.max(img.height);
    if largest <= max_dim || img.width == 0 || img.height == 0 {
        return img;
    }
    let scale = max_dim as f32 / largest as f32;
    let new_w = ((img.width as f32 * scale).round() as u32).max(1);
    let new_h = ((img.height as f32 * scale).round() as u32).max(1);
    let mut out = vec![0u8; (new_w * new_h * 4) as usize];
    for y in 0..new_h {
        let sy = ((y as u64 * img.height as u64) / new_h as u64) as u32;
        for x in 0..new_w {
            let sx = ((x as u64 * img.width as u64) / new_w as u64) as u32;
            let src_i = ((sy * img.width + sx) * 4) as usize;
            let dst_i = ((y * new_w + x) * 4) as usize;
            out[dst_i..dst_i + 4].copy_from_slice(&img.rgba[src_i..src_i + 4]);
        }
    }
    RgbaImage {
        width: new_w,
        height: new_h,
        rgba: out,
    }
}

fn srgb_to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> u8 {
    let s = if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h % 360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    (
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::qr::encode_rgba_png;

    #[test]
    fn simulates_achromatopsia_and_dichromacy() {
        let red = Rgba8::new(220, 38, 38, 255);
        let mono = simulate_color(red, ColorBlindnessKind::Achromatopsia);
        assert_eq!(mono.r, mono.g);
        assert_eq!(mono.g, mono.b);

        let protan = simulate_color(red, ColorBlindnessKind::Protanopia);
        assert_ne!(protan, red);
        assert_eq!(protan.a, 255);
    }

    #[test]
    fn sample_chart_and_png_roundtrip() {
        let chart = sample_test_chart(160, 80);
        assert_eq!(chart.rgba.len(), 160 * 80 * 4);
        let sim = simulate_image(&chart, ColorBlindnessKind::Deuteranopia);
        assert_eq!(sim.rgba.len(), chart.rgba.len());
        assert_ne!(sim.rgba, chart.rgba);

        let png_bytes = encode_rgba_png(chart.width, chart.height, &chart.rgba).unwrap();
        let decoded = decode_png_rgba(&png_bytes).unwrap();
        assert_eq!(decoded, chart);
    }
}
