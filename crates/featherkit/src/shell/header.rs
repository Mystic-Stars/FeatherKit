//! Compact page heading at the top of a tool's body: name, one-line description, favorite.

use cpui::{IconName, Ui, t};

use crate::i18n;
use crate::registry::ToolMeta;

/// Actions returned by the tool heading.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeaderEvents {
    pub toggle_favorite: bool,
}

/// Renders the heading of a tool page.
pub fn tool_header(ui: &mut Ui<'_>, meta: &ToolMeta, is_favorite: bool) -> HeaderEvents {
    let mut ev = HeaderEvents::default();
    ui.row().w_fill().gap(12).items_start().children(|ui| {
        ui.column().w_fill().gap(2).children(|ui| {
            ui.heading(i18n::msg(meta.name_id));
            ui.text(i18n::msg(meta.desc_id)).text_sm().muted();
        });
        let mut fav = is_favorite;
        let label = if is_favorite {
            t!("app-favorite-remove")
        } else {
            t!("app-favorite-add")
        };
        if ui
            .toggle(&mut fav, &label)
            .small()
            .icon(IconName::Star)
            .icon_only()
            .tooltip(&label)
            .changed()
        {
            ev.toggle_favorite = true;
        }
    });
    ev
}
