//! Theme construction and accent color presets.
//!
//! This is the only UI module permitted to hold literal color hex values;
//! every widget reads semantic tokens from `ui.theme()`.

use cpui::{BaseColor, Color, Theme};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

/// Selectable brand accent presets shown in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentPreset {
    #[default]
    Indigo,
    Blue,
    Teal,
    Green,
    Orange,
    Rose,
    Violet,
}

impl AccentPreset {
    /// All presets in display order.
    pub const ALL: &'static [AccentPreset] = &[
        AccentPreset::Indigo,
        AccentPreset::Blue,
        AccentPreset::Teal,
        AccentPreset::Green,
        AccentPreset::Orange,
        AccentPreset::Rose,
        AccentPreset::Violet,
    ];

    /// Primary accent color for this preset.
    pub const fn color(self) -> Color {
        match self {
            AccentPreset::Indigo => Color::hex(0x4f46e5),
            AccentPreset::Blue => Color::hex(0x2563eb),
            AccentPreset::Teal => Color::hex(0x0d9488),
            AccentPreset::Green => Color::hex(0x16a34a),
            AccentPreset::Orange => Color::hex(0xea580c),
            AccentPreset::Rose => Color::hex(0xe11d48),
            AccentPreset::Violet => Color::hex(0x7c3aed),
        }
    }

    /// Short human-readable label (color name).
    pub const fn label(self) -> &'static str {
        match self {
            AccentPreset::Indigo => "Indigo",
            AccentPreset::Blue => "Blue",
            AccentPreset::Teal => "Teal",
            AccentPreset::Green => "Green",
            AccentPreset::Orange => "Orange",
            AccentPreset::Rose => "Rose",
            AccentPreset::Violet => "Violet",
        }
    }
}

/// Builds the paired `(light, dark)` CPUI themes for the current user settings.
pub fn build_themes(settings: &Settings) -> (Theme, Theme) {
    let accent = settings.accent.color();
    let font_size = settings.font_size.clamp(12.0, 18.0);
    let compact = settings.compact;
    let tune = |base: Theme| {
        let theme = base
            .with_base_color(BaseColor::Zinc)
            .with_accent(accent)
            .with_font_size(font_size)
            .with_radius(8.0);
        if compact { theme.compact() } else { theme }
    };
    (tune(Theme::light()), tune(Theme::dark()))
}
