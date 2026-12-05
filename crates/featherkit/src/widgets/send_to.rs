//! "Send to…" dropdown that forwards a tool's result to another tool.

use cpui::{IconName, Ui, t};

use crate::i18n;
use crate::registry::{ToolId, meta};

/// Renders an outline "Send to" menu button listing `targets`; returns the picked tool.
pub fn send_to_menu(ui: &mut Ui<'_>, targets: &[ToolId], enabled: bool) -> Option<ToolId> {
    let trigger = ui
        .button(t!("common-send-to"))
        .outline()
        .icon(IconName::Send)
        .icon_end(IconName::ChevronDown)
        .disabled(!enabled)
        .response();
    let mut picked = None;
    ui.dropdown_menu(&trigger).children(|ui| {
        ui.menu_label(t!("common-send-to"));
        for &id in targets {
            let m = meta(id);
            ui.key(("send-to", id), |ui| {
                if ui.menu_item(i18n::msg(m.name_id)).icon(m.icon).clicked() {
                    picked = Some(id);
                }
            });
        }
    });
    picked
}
