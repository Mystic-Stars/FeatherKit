//! Unified page header for tool and settings screens.

use cpui::{IconName, Ui, t};

use crate::i18n;
use crate::registry::ToolMeta;

/// Actions returned by the tool page header.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeaderEvents {
    pub toggle_favorite: bool,
    pub toggle_pin: bool,
}

/// Renders the standardized header for a tool page.
pub fn tool_header(
    ui: &mut Ui<'_>,
    meta: &ToolMeta,
    is_favorite: bool,
    always_on_top: bool,
) -> HeaderEvents {
    let mut ev = HeaderEvents::default();
    let t = ui.theme();
    let icon_bg = t.accent.mix(t.background, 0.85);
    let mut fav = is_favorite;
    let mut pinned = always_on_top;

    ui.row()
        .w_fill()
        .px(24)
        .pt(18)
        .pb(12)
        .gap(12)
        .items_center()
        .children(|ui| {
            ui.row()
                .size(38, 38)
                .center()
                .bg(icon_bg)
                .rounded_lg()
                .children(|ui| {
                    ui.icon(meta.icon).size(20).text_color(t.accent);
                });
            ui.column().w_fill().gap(2).children(|ui| {
                ui.title(i18n::msg(meta.name_id));
                ui.text(i18n::msg(meta.desc_id)).text_sm().muted();
            });
            ui.row().gap(6).items_center().children(|ui| {
                let fav_tip = if fav {
                    t!("app-favorite-remove")
                } else {
                    t!("app-favorite-add")
                };
                if ui
                    .toggle(&mut fav, fav_tip)
                    .icon(IconName::Star)
                    .icon_only()
                    .tooltip(if is_favorite {
                        t!("app-favorite-remove")
                    } else {
                        t!("app-favorite-add")
                    })
                    .changed()
                {
                    ev.toggle_favorite = true;
                }
                let pin_tip = if pinned {
                    t!("app-pin-on")
                } else {
                    t!("app-pin-off")
                };
                if ui
                    .toggle(&mut pinned, pin_tip)
                    .icon(IconName::Pin)
                    .icon_only()
                    .tooltip(if always_on_top {
                        t!("app-pin-on")
                    } else {
                        t!("app-pin-off")
                    })
                    .changed()
                {
                    ev.toggle_pin = true;
                }
            });
        });
    ui.separator();

    ev
}

/// Renders a simpler page header for the Settings view.
pub fn page_header(ui: &mut Ui<'_>, icon: IconName, title_id: &'static str, desc_id: &'static str) {
    let t = ui.theme();
    let icon_bg = t.accent.mix(t.background, 0.85);

    ui.row()
        .w_fill()
        .px(24)
        .pt(18)
        .pb(12)
        .gap(12)
        .items_center()
        .children(|ui| {
            ui.row()
                .size(38, 38)
                .center()
                .bg(icon_bg)
                .rounded_lg()
                .children(|ui| {
                    ui.icon(icon).size(20).text_color(t.accent);
                });
            ui.column().w_fill().gap(2).children(|ui| {
                ui.title(i18n::msg(title_id));
                ui.text(i18n::msg(desc_id)).text_sm().muted();
            });
        });
    ui.separator();
}
