#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{Appearance, Bitmap, Options};
use featherkit::{FeatherKit, actions, i18n, shell, theme};

fn main() -> Result<(), cpui::Error> {
    i18n::translations().install();
    let app = FeatherKit::new();
    let (light, dark) = theme::build_themes(app.settings());
    let appearance = Appearance::from(app.settings().appearance);

    let mut options = Options::new("FeatherKit")
        .size(1200, 780)
        .min_size(860, 560)
        .themes(light, dark)
        .appearance(appearance)
        .always_on_top(app.settings().always_on_top)
        .integrated_title_bar(!app.settings().use_system_titlebar)
        .keymap(actions::default_keymap());

    if let Ok(icon) = Bitmap::from_png(shell::BRAND_ICON_PNG) {
        options = options.icon(icon);
    }

    cpui::run(options, app)
}
