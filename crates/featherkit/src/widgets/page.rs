//! Page layout helpers (sections and human-readable byte formatting).

use std::fmt::Display;

use cpui::Ui;

/// Renders a labeled vertical section with consistent spacing.
pub fn section(ui: &mut Ui<'_>, title: impl Display, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().w_fill().gap(8).children(|ui| {
        ui.text(title).font_semibold();
        ui.column().w_fill().gap(6).children(body);
    });
}

/// Formats a byte count into a compact human-readable string (B / KB / MB).
pub fn format_byte_size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
