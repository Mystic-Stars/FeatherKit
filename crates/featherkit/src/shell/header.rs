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
    header_row(
        ui,
        meta.icon,
        i18n::msg(meta.name_id),
        i18n::msg(meta.desc_id),
        |ui| {
            let mut fav = is_favorite;
            let fav_label = if is_favorite {
                t!("app-favorite-remove")
            } else {
                t!("app-favorite-add")
            };
            if ui
                .toggle(&mut fav, &fav_label)
                .icon(IconName::Star)
                .icon_only()
                .tooltip(&fav_label)
                .changed()
            {
                ev.toggle_favorite = true;
            }
            if show_pin {
                let mut pinned = always_on_top;
                let pin_label = if always_on_top {
                    t!("app-pin-on")
                } else {
                    t!("app-pin-off")
                };
                if ui
                    .toggle(&mut pinned, &pin_label)
                    .icon(IconName::Pin)
                    .icon_only()
                    .tooltip(&pin_label)
                    .changed()
                {
                    ev.toggle_pin = true;
                }
            }
        },
    );
    ev
}

/// Renders a simpler page header for the Settings view.
pub fn page_header(ui: &mut Ui<'_>, icon: IconName, title_id: &'static str, desc_id: &'static str) {
    header_row(ui, icon, i18n::msg(title_id), i18n::msg(desc_id), |_| {});
}

fn header_row(
    ui: &mut Ui<'_>,
    icon: IconName,
    title: impl std::fmt::Display,
    desc: impl std::fmt::Display,
    actions: impl FnOnce(&mut Ui<'_>),
) {
    let t = ui.theme();
    let icon_bg = t.accent.mix(t.background, 0.88);
    let icon_border = t.accent.mix(t.border, 0.75);

    ui.row()
        .w_fill()
        .px(24)
        .pt(16)
        .pb(14)
        .gap(14)
        .items_center()
        .children(|ui| {
            ui.row()
                .size(40, 40)
                .center()
                .bg(icon_bg)
                .border(1, icon_border)
                .rounded_lg()
                .children(|ui| {
                    ui.icon(icon).size(20).text_color(t.accent);
                });
            ui.column().w_fill().gap(2).children(|ui| {
                ui.heading(title);
                ui.text(desc).text_sm().muted().truncate();
            });
            ui.row().gap(4).items_center().children(actions);
        });
    ui.separator();
}
