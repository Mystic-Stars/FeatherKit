#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpui::{Bitmap, Options, Theme};
use featherkit::FeatherKit;

const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/window.png");

fn main() -> Result<(), cpui::Error> {
    let mut options = Options::new("FeatherKit")
        .size(1200, 780)
        .min_size(860, 560)
        .themes(Theme::light(), Theme::dark());

    if let Ok(icon) = Bitmap::from_png(WINDOW_ICON_PNG) {
        options = options.icon(icon);
    }

    cpui::run(options, FeatherKit)
}
