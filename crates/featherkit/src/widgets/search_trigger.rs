//! Input-styled trigger that opens the Quick Search palette (the app's single search entry).

use cpui::{CursorIcon, IconName, Ui, t};

use crate::registry::TOOLS;

/// Renders a search-box-looking button of the given `height` that fills its parent's width.
///
/// Returns `true` when clicked; the caller opens the Quick Search dialog.
pub fn search_trigger(ui: &mut Ui<'_>, height: f32) -> bool {
    let t = ui.theme();
    let (_, resp) = ui
        .row()
        .w_fill()
        .h(height)
        .pl(10)
        .pr(4)
        .gap(8)
        .items_center()
        .bg_surface()
        .bordered()
        .rounded_md()
        .hover(|s| s.border(1, t.border_strong))
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.icon(IconName::Search)
                .size(14)
                .text_color(t.muted_foreground);
            ui.text(t!("app-home-search", count = TOOLS.len()))
                .text_sm()
                .muted()
                .w_fill()
                .truncate();
            ui.kbd("Ctrl+K");
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}
