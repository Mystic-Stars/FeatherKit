//! Page layout primitives: block titles, grouped list cards, inline tool bars, and byte formatting.

use std::cell::Cell;
use std::fmt::Display;

use cpui::{IconName, Ui};

use crate::theme::{self, RADIUS_PANEL};

thread_local! {
    /// Number of rows already placed in the innermost open [`group`], or `None` outside one.
    static GROUP_ROWS: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Renders the small muted caption used above every content block.
pub fn block_title(ui: &mut Ui<'_>, title: impl Display) {
    ui.text(title).text_sm().font_medium().muted().truncate();
}

/// Renders the faint caption above a settings-style group (Winc's group heading).
pub fn group_caption(ui: &mut Ui<'_>, title: impl Display) {
    let dim = theme::text_dim(&ui.theme());
    ui.row().w_fill().px(4).children(|ui| {
        ui.text(title).text_sm().text_color(dim).truncate();
    });
}

/// Renders a titled vertical block with consistent spacing (free-form content).
pub fn section(ui: &mut Ui<'_>, title: impl Display, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().w_fill().gap(8).children(|ui| {
        block_title(ui, title);
        ui.column().w_fill().gap(8).children(body);
    });
}

/// Renders one tinted rounded block holding a list of rows separated by inset hairlines.
///
/// [`option_row`](crate::widgets::option_row) and [`value_row`](crate::widgets::value_row)
/// declared inside render flat and insert the separators themselves.
pub fn group(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    let bg = theme::group_bg(&ui.theme());
    ui.column()
        .w_fill()
        .bg(bg)
        .rounded(RADIUS_PANEL)
        .children(|ui| {
            let outer = GROUP_ROWS.with(|c| c.replace(Some(0)));
            body(ui);
            GROUP_ROWS.with(|c| c.set(outer));
        });
}

/// Renders a titled [`group`].
pub fn group_section(ui: &mut Ui<'_>, title: impl Display, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().w_fill().gap(6).children(|ui| {
        group_caption(ui, title);
        group(ui, body);
    });
}

/// Called by group-aware rows before rendering. Returns `true` when the row sits inside a
/// [`group`] (and has already drawn its leading separator), `false` for a standalone row.
pub(crate) fn enter_group_row(ui: &mut Ui<'_>) -> bool {
    match GROUP_ROWS.with(Cell::get) {
        Some(n) => {
            if n > 0 {
                ui.row().w_fill().px(14).children(|ui| {
                    ui.separator();
                });
            }
            GROUP_ROWS.with(|c| c.set(Some(n + 1)));
            true
        }
        None => false,
    }
}

/// Renders a compact tool bar: wrapping option controls on the left, actions on the right.
///
/// `state` is handed to both closures so they can share mutable tool state.
pub fn toolbar<S: ?Sized>(
    ui: &mut Ui<'_>,
    state: &mut S,
    left: impl FnOnce(&mut Ui<'_>, &mut S),
    right: impl FnOnce(&mut Ui<'_>, &mut S),
) {
    ui.row().w_fill().gap(12).items_center().children(|ui| {
        ui.flow()
            .w_fill()
            .gap_x(16)
            .gap_y(8)
            .items_center()
            .children(|ui| left(ui, state));
        ui.row()
            .gap(8)
            .items_center()
            .children(|ui| right(ui, state));
    });
}

/// Renders an inline `icon + label + control` pair for use inside a [`toolbar`].
pub fn inline_field(
    ui: &mut Ui<'_>,
    icon: IconName,
    label: impl Display,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let dim = theme::text_dim(&ui.theme());
    ui.row().gap(6).items_center().children(|ui| {
        ui.icon(icon).size(14).text_color(dim);
        ui.text(label).text_sm().muted();
        control(ui);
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
