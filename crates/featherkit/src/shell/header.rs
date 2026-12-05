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
    show_pin: bool,
) -> HeaderEvents {
    let mut ev = HeaderEvents::default();
    let t = ui.theme();
    let icon_bg = t.accent.mix(t.background, 0.86);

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
                let fav_label = if is_favorite {
                    t!("app-favorite-remove")
                } else {
                    t!("app-favorite-add")
                };
                let fav_tip = if is_favorite {
                    t!("app-favorite-remove")
                } else {
                    t!("app-favorite-add")
                };
                if ui
                    .button(fav_label)
                    .icon(IconName::Star)
                    .icon_only()
                    .tooltip(fav_tip)
                    .when(is_favorite, |b| b.primary())
                    .when(!is_favorite, |b| b.ghost())
                    .clicked()
                {
                    ev.toggle_favorite = true;
                }
                if show_pin {
                    let pin_label = if always_on_top {
                        t!("app-pin-on")
                    } else {
                        t!("app-pin-off")
                    };
                    let pin_tip = if always_on_top {
                        t!("app-pin-on")
                    } else {
                        t!("app-pin-off")
                    };
                    if ui
                        .button(pin_label)
                        .icon(IconName::Pin)
                        .icon_only()
                        .tooltip(pin_tip)
                        .when(always_on_top, |b| b.primary())
                        .when(!always_on_top, |b| b.ghost())
                        .clicked()
                    {
                        ev.toggle_pin = true;
                    }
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
