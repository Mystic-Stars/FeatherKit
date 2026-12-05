//! Home page clickable tool card composed from native CPUI `card` and widgets.

use cpui::{CursorIcon, IconName, Ui};

use crate::i18n;
use crate::registry::ToolMeta;

/// Renders a tool card; returns `true` when clicked.
pub fn tool_card(ui: &mut Ui<'_>, meta: &ToolMeta, is_favorite: bool) -> bool {
    let t = ui.theme();
    let icon_fg = t.foreground.mix(t.muted_foreground, 0.35);
    let hover_bg = t.surface.mix(t.muted, 0.4);

    let (_, resp) = ui
        .card()
        .p(14)
        .gap(0)
        .shadow(0, 0, t.shadow)
        .hover(|s| {
            s.bg(hover_bg)
                .border(1, t.border_strong)
                .shadow(6, 1, t.shadow)
        })
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.row().w_fill().items_start().gap(12).children(|ui| {
                ui.row()
                    .size(34, 34)
                    .center()
                    .bg(t.muted)
                    .rounded_md()
                    .children(|ui| {
                        ui.icon(meta.icon).size(17).text_color(icon_fg);
                    });
                ui.column().w_fill().gap(3).children(|ui| {
                    ui.row().w_fill().items_center().gap(6).children(|ui| {
                        ui.text(i18n::msg(meta.name_id))
                            .font_semibold()
                            .w_fill()
                            .truncate();
                        if is_favorite {
                            ui.icon(IconName::Star).size(13).text_color(t.accent);
                        }
                    });
                    ui.text(i18n::msg(meta.desc_id)).text_sm().muted();
                });
            });
        });

    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }

    resp.clicked()
}
