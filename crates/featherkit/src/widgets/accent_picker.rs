//! Native-styled accent color swatch selector shared by Settings and Welcome screens.

use cpui::{CursorIcon, IconName, Ui};

use crate::theme::AccentPreset;

/// Renders the row of accent preset swatches with a clean outer ring gap, check indicator,
/// pointer cursor, and tooltips.
///
/// Returns `true` when the user picks a new accent color.
pub fn accent_picker(ui: &mut Ui<'_>, current: &mut AccentPreset) -> bool {
    let mut changed = false;
    let t = ui.theme();
    let check_color = t.accent_foreground;

    ui.row().gap(6).items_center().children(|ui| {
        for &preset in AccentPreset::ALL {
            let selected = *current == preset;
            let color = preset.color();
            let (_, resp) = ui
                .row()
                .size(30, 30)
                .center()
                .rounded_full()
                .when(selected, |s| s.border(2, color))
                .hover(|s| s.bg(t.muted))
                .children_with_response(|ui| {
                    ui.row()
                        .size(22, 22)
                        .center()
                        .rounded_full()
                        .bg(color)
                        .children(|ui| {
                            if selected {
                                ui.icon(IconName::Check).size(12).text_color(check_color);
                            }
                        });
                });
            if resp.hovered() {
                ui.set_cursor(CursorIcon::Pointer);
            }
            ui.tooltip(&resp, preset.label());
            if resp.clicked() && !selected {
                *current = preset;
                changed = true;
            }
        }
    });

    changed
}
