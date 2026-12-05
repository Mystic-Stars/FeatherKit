//! Color parsing, space conversions (HEX/RGB/HSL/HSV/CMYK), WCAG contrast, and tint/shade ramps.

use crate::{CoreError, CoreResult};

/// Non-premultiplied sRGB color with 8-bit channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_f32(r: f32, g: f32, b: f32, a: f32) -> Self {
        let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        Self {
            r: to_u8(r),
            g: to_u8(g),
            b: to_u8(b),
            a: to_u8(a),
        }
    }

    pub fn to_f32(self) -> (f32, f32, f32, f32) {
        (
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        )
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn hex8(self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
    }

    pub fn argb_hex(self) -> String {
        format!("0x{:02X}{:02X}{:02X}{:02X}", self.a, self.r, self.g, self.b)
    }

    pub fn rgb_css(self) -> String {
        if self.a == 255 {
            format!("rgb({}, {}, {})", self.r, self.g, self.b)
        } else {
            format!(
                "rgba({}, {}, {}, {:.2})",
                self.r,
                self.g,
                self.b,
                self.a as f64 / 255.0
            )
        }
    }

    pub fn to_hsl(self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d.abs() < f64::EPSILON {
            return (0.0, 0.0, l * 100.0);
        }
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let mut h = if (max - r).abs() < f64::EPSILON {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() < f64::EPSILON {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
        (h, s * 100.0, l * 100.0)
    }

    pub fn hsl_css(self) -> String {
        let (h, s, l) = self.to_hsl();
        if self.a == 255 {
            format!("hsl({h:.0}, {s:.1}%, {l:.1}%)")
        } else {
            format!(
                "hsla({h:.0}, {s:.1}%, {l:.1}%, {:.2})",
                self.a as f64 / 255.0
            )
        }
    }

    pub fn to_hsv(self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let v = max;
        let s = if max == 0.0 { 0.0 } else { d / max };
        let h = if d.abs() < f64::EPSILON {
            0.0
        } else if (max - r).abs() < f64::EPSILON {
            60.0 * (((g - b) / d) % 6.0)
        } else if (max - g).abs() < f64::EPSILON {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        let h = if h < 0.0 { h + 360.0 } else { h };
        (h, s * 100.0, v * 100.0)
    }

    pub fn hsv_string(self) -> String {
        let (h, s, v) = self.to_hsv();
        format!("hsv({h:.0}, {s:.1}%, {v:.1}%)")
    }

    pub fn to_cmyk(self) -> (f64, f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let k = 1.0 - r.max(g).max(b);
        if (1.0 - k).abs() < f64::EPSILON {
            return (0.0, 0.0, 0.0, 100.0);
        }
        let c = (1.0 - r - k) / (1.0 - k);
        let m = (1.0 - g - k) / (1.0 - k);
        let y = (1.0 - b - k) / (1.0 - k);
        (c * 100.0, m * 100.0, y * 100.0, k * 100.0)
    }

    pub fn cmyk_string(self) -> String {
        let (c, m, y, k) = self.to_cmyk();
        format!("cmyk({c:.0}%, {m:.0}%, {y:.0}%, {k:.0}%)")
    }

    /// Relative luminance per WCAG 2.1.
    pub fn relative_luminance(self) -> f64 {
        let lin = |u: u8| {
            let s = u as f64 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG contrast ratio against `other` (`1.0..=21.0`).
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Generates a 10-step palette from light tints to dark shades.
    pub fn shade_ramp(self) -> [Rgba8; 10] {
        let weights = [0.85, 0.7, 0.5, 0.25, 0.0, -0.15, -0.32, -0.5, -0.68, -0.82];
        weights.map(|w| {
            if w >= 0.0 {
                mix_rgb(self, Rgba8::new(255, 255, 255, self.a), w)
            } else {
                mix_rgb(self, Rgba8::new(0, 0, 0, self.a), -w)
            }
        })
    }
}

fn mix_rgb(a: Rgba8, b: Rgba8, t: f64) -> Rgba8 {
    let lerp = |x: u8, y: u8| ((x as f64) + ((y as f64) - (x as f64)) * t).round() as u8;
    Rgba8::new(lerp(a.r, b.r), lerp(a.g, b.g), lerp(a.b, b.b), a.a)
}

/// Parses `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `0xAARRGGBB`, `rgb(...)`, `hsl(...)`, or CSS color names.
pub fn parse_color(input: &str) -> CoreResult<Rgba8> {
    let s = input.trim();
    if s.is_empty() {
        return Err(CoreError::invalid_input("Empty color string"));
    }
    let lower = s.to_ascii_lowercase();

    if let Some(hex) = lower.strip_prefix('#') {
        return parse_hex(hex);
    }
    if let Some(argb) = lower.strip_prefix("0x")
        && argb.len() == 8
    {
        let a = u8::from_str_radix(&argb[0..2], 16)
            .map_err(|_| CoreError::invalid_input("Invalid 0xAARRGGBB hex"))?;
        let r = u8::from_str_radix(&argb[2..4], 16)
            .map_err(|_| CoreError::invalid_input("Invalid 0xAARRGGBB hex"))?;
        let g = u8::from_str_radix(&argb[4..6], 16)
            .map_err(|_| CoreError::invalid_input("Invalid 0xAARRGGBB hex"))?;
        let b = u8::from_str_radix(&argb[6..8], 16)
            .map_err(|_| CoreError::invalid_input("Invalid 0xAARRGGBB hex"))?;
        return Ok(Rgba8::new(r, g, b, a));
    }
    if let Some(inner) = lower
        .strip_prefix("rgb(")
        .or_else(|| lower.strip_prefix("rgba("))
        .and_then(|r| r.strip_suffix(')'))
    {
        return parse_rgb_fn(inner);
    }
    if let Some(inner) = lower
        .strip_prefix("hsl(")
        .or_else(|| lower.strip_prefix("hsla("))
        .and_then(|r| r.strip_suffix(')'))
    {
        return parse_hsl_fn(inner);
    }
    if let Some(rgb) = lookup_css_name(&lower) {
        return Ok(Rgba8::new(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
            255,
        ));
    }

    // Bare 6-digit hex fallback
    if lower.len() == 6 && lower.chars().all(|c| c.is_ascii_hexdigit()) {
        return parse_hex(&lower);
    }

    Err(CoreError::invalid_input(
        "Unrecognized color (try #4F46E5, rgb(79, 70, 229), hsl(243, 75%, 59%), or CSS color name)",
    ))
}

fn parse_hex(hex: &str) -> CoreResult<Rgba8> {
    let expand = |b: u8| b * 17;
    match hex.len() {
        3 => {
            let r = expand(
                u8::from_str_radix(&hex[0..1], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            let g = expand(
                u8::from_str_radix(&hex[1..2], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            let b = expand(
                u8::from_str_radix(&hex[2..3], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            Ok(Rgba8::new(r, g, b, 255))
        }
        4 => {
            let r = expand(
                u8::from_str_radix(&hex[0..1], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            let g = expand(
                u8::from_str_radix(&hex[1..2], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            let b = expand(
                u8::from_str_radix(&hex[2..3], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            let a = expand(
                u8::from_str_radix(&hex[3..4], 16)
                    .map_err(|_| CoreError::invalid_input("Invalid hex color"))?,
            );
            Ok(Rgba8::new(r, g, b, a))
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            let g = u8::from_str_radix(&hex[2..4], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            let b = u8::from_str_radix(&hex[4..6], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            Ok(Rgba8::new(r, g, b, 255))
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            let g = u8::from_str_radix(&hex[2..4], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            let b = u8::from_str_radix(&hex[4..6], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            let a = u8::from_str_radix(&hex[6..8], 16)
                .map_err(|_| CoreError::invalid_input("Invalid hex color"))?;
            Ok(Rgba8::new(r, g, b, a))
        }
        _ => Err(CoreError::invalid_input(
            "Hex color must have 3, 4, 6, or 8 hex digits",
        )),
    }
}

fn split_css_args(inner: &str) -> Vec<&str> {
    inner
        .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_rgb_fn(inner: &str) -> CoreResult<Rgba8> {
    let parts = split_css_args(inner);
    if parts.len() != 3 && parts.len() != 4 {
        return Err(CoreError::invalid_input("rgb() expects 3 or 4 components"));
    }
    let parse_chan = |s: &str| -> CoreResult<u8> {
        if let Some(pct) = s.strip_suffix('%') {
            let v: f64 = pct
                .parse()
                .map_err(|_| CoreError::invalid_input("Invalid rgb% value"))?;
            Ok(((v.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8)
        } else {
            let v: f64 = s
                .parse()
                .map_err(|_| CoreError::invalid_input("Invalid rgb value"))?;
            Ok(v.clamp(0.0, 255.0).round() as u8)
        }
    };
    let r = parse_chan(parts[0])?;
    let g = parse_chan(parts[1])?;
    let b = parse_chan(parts[2])?;
    let a = if let Some(a_str) = parts.get(3) {
        parse_alpha(a_str)?
    } else {
        255
    };
    Ok(Rgba8::new(r, g, b, a))
}

fn parse_hsl_fn(inner: &str) -> CoreResult<Rgba8> {
    let parts = split_css_args(inner);
    if parts.len() != 3 && parts.len() != 4 {
        return Err(CoreError::invalid_input("hsl() expects 3 or 4 components"));
    }
    let h: f64 = parts[0]
        .trim_end_matches("deg")
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid hue"))?;
    let s: f64 = parts[1]
        .trim_end_matches('%')
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid saturation"))?;
    let l: f64 = parts[2]
        .trim_end_matches('%')
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid lightness"))?;
    let a = if let Some(a_str) = parts.get(3) {
        parse_alpha(a_str)?
    } else {
        255
    };
    let (r, g, b) = hsl_to_rgb(h, s.clamp(0.0, 100.0) / 100.0, l.clamp(0.0, 100.0) / 100.0);
    Ok(Rgba8::new(r, g, b, a))
}

fn parse_alpha(s: &str) -> CoreResult<u8> {
    if let Some(pct) = s.strip_suffix('%') {
        let v: f64 = pct
            .parse()
            .map_err(|_| CoreError::invalid_input("Invalid alpha%"))?;
        Ok(((v.clamp(0.0, 100.0) / 100.0) * 255.0).round() as u8)
    } else {
        let v: f64 = s
            .parse()
            .map_err(|_| CoreError::invalid_input("Invalid alpha"))?;
        Ok((v.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

fn hsl_to_rgb(h_deg: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = ((h_deg % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}

fn lookup_css_name(name: &str) -> Option<u32> {
    const NAMES: &[(&str, u32)] = &[
        ("aliceblue", 0xf0f8ff),
        ("aqua", 0x00ffff),
        ("aquamarine", 0x7fffd4),
        ("beige", 0xf5f5dc),
        ("black", 0x000000),
        ("blue", 0x0000ff),
        ("blueviolet", 0x8a2be2),
        ("brown", 0xa52a2a),
        ("cadetblue", 0x5f9ea0),
        ("chartreuse", 0x7fff00),
        ("chocolate", 0xd2691e),
        ("coral", 0xff7f50),
        ("cornflowerblue", 0x6495ed),
        ("crimson", 0xdc143c),
        ("cyan", 0x00ffff),
        ("darkblue", 0x00008b),
        ("darkcyan", 0x008b8b),
        ("darkgray", 0xa9a9a9),
        ("darkgreen", 0x006400),
        ("darkorange", 0xff8c00),
        ("darkred", 0x8b0000),
        ("deeppink", 0xff1493),
        ("deepskyblue", 0x00bfff),
        ("dimgray", 0x696969),
        ("dodgerblue", 0x1e90ff),
        ("firebrick", 0xb22222),
        ("forestgreen", 0x228b22),
        ("fuchsia", 0xff00ff),
        ("gold", 0xffd700),
        ("gray", 0x808080),
        ("green", 0x008000),
        ("greenyellow", 0xadff2f),
        ("grey", 0x808080),
        ("hotpink", 0xff69b4),
        ("indianred", 0xcd5c5c),
        ("indigo", 0x4b0082),
        ("ivory", 0xfffff0),
        ("khaki", 0xf0e68c),
        ("lavender", 0xe6e6fa),
        ("lightblue", 0xadd8e6),
        ("lightgray", 0xd3d3d3),
        ("lightgreen", 0x90ee90),
        ("lime", 0x00ff00),
        ("limegreen", 0x32cd32),
        ("magenta", 0xff00ff),
        ("maroon", 0x800000),
        ("midnightblue", 0x191970),
        ("mintcream", 0xf5fffa),
        ("navy", 0x000080),
        ("olive", 0x808000),
        ("orange", 0xffa500),
        ("orangered", 0xff4500),
        ("orchid", 0xda70d6),
        ("pink", 0xffc0cb),
        ("plum", 0xdda0dd),
        ("purple", 0x800080),
        ("rebeccapurple", 0x663399),
        ("red", 0xff0000),
        ("royalblue", 0x4169e1),
        ("salmon", 0xfa8072),
        ("seagreen", 0x2e8b57),
        ("silver", 0xc0c0c0),
        ("skyblue", 0x87ceeb),
        ("slateblue", 0x6a5acd),
        ("slategray", 0x708090),
        ("snow", 0xfffafa),
        ("springgreen", 0x00ff7f),
        ("steelblue", 0x4682b4),
        ("tan", 0xd2b48c),
        ("teal", 0x008080),
        ("tomato", 0xff6347),
        ("turquoise", 0x40e0d0),
        ("violet", 0xee82ee),
        ("wheat", 0xf5deb3),
        ("white", 0xffffff),
        ("whitesmoke", 0xf5f5f5),
        ("yellow", 0xffff00),
        ("yellowgreen", 0x9acd32),
    ];
    NAMES.iter().find(|&&(k, _)| k == name).map(|&(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_rgb_hsl_and_names() {
        assert_eq!(
            parse_color("#4F46E5").unwrap(),
            Rgba8::new(79, 70, 229, 255)
        );
        assert_eq!(parse_color("#0f8").unwrap(), Rgba8::new(0, 255, 136, 255));
        assert_eq!(
            parse_color("rgba(255, 0, 128, 0.5)").unwrap(),
            Rgba8::new(255, 0, 128, 128)
        );
        assert_eq!(
            parse_color("hsl(0, 100%, 50%)").unwrap(),
            Rgba8::new(255, 0, 0, 255)
        );
        assert_eq!(
            parse_color("rebeccapurple").unwrap(),
            Rgba8::new(102, 51, 153, 255)
        );
    }

    #[test]
    fn wcag_contrast_extremes() {
        let ratio = Rgba8::new(0, 0, 0, 255).contrast_ratio(Rgba8::new(255, 255, 255, 255));
        assert!((ratio - 21.0).abs() < 0.01);
        assert_eq!(Rgba8::new(79, 70, 229, 255).shade_ramp().len(), 10);
    }
}
