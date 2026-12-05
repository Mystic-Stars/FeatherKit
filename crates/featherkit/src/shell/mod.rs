//! Top-level shell views (title bar, sidebar, page header, home page, welcome screen, settings, dialogs).

use std::sync::OnceLock;

use cpui::Bitmap;

pub mod dialogs;
pub mod header;
pub mod home;
pub mod settings_page;
pub mod sidebar;
pub mod status_bar;
pub mod tabs;
pub mod titlebar;
pub mod update_dialog;
pub mod welcome;
pub mod window_chrome;

/// Embedded 128×128 PNG brand icon shared by the window frame and shell views.
pub const BRAND_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/128x128.png");

/// Returns the cached FeatherKit brand bitmap decoded from the embedded PNG.
pub fn brand_icon() -> Option<&'static Bitmap> {
    static ICON: OnceLock<Option<Bitmap>> = OnceLock::new();
    ICON.get_or_init(|| Bitmap::from_png(BRAND_ICON_PNG).ok())
        .as_ref()
}
