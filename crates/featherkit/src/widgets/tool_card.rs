//! Home page clickable tool card composed from native CPUI `card` and widgets.

use cpui::{CursorIcon, IconName, Ui};

use crate::i18n;
use crate::registry::ToolMeta;

/// Renders a tool card; returns `true` when clicked.
pub fn tool_card(ui: &mut Ui<'_>, meta: &ToolMeta, is_favorite: bool) -> bool {
    let t = ui.theme();
    let icon_bg = t.accent.mix(t.background, 0.87);
    let hover_bg = t.surface.mix(t.muted, 0.35);
    let hover_border = t.accent.mix(t.border_strong, 0.55);

    let (_, resp) = ui
        .card()
        .min_h(106)
        .p(14)
        .gap(8)
        .shadow(0, 0, t.shadow)
        .hover(|s| {
            s.bg(hover_bg)
                .border(1, hover_border)
                .shadow(8, 2, t.shadow)
        })
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.row().w_fill().items_center().gap(10).children(|ui| {
                ui.row()
                    .size(32, 32)
                    .center()
                    .bg(icon_bg)
                    .rounded_md()
                    .children(|ui| {
                        ui.icon(meta.icon).size(17).text_color(t.accent);
                    });
                ui.text(i18n::msg(meta.name_id))
                    .font_semibold()
                    .w_fill()
                    .truncate();
                if is_favorite {
                    ui.icon(IconName::Star).size(14).text_color(t.accent);
                }
            });
            ui.text(i18n::msg(meta.desc_id)).text_sm().muted();
        });

    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }

    resp.clicked()
}
