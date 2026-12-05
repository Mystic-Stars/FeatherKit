//! Copy buttons and read-only multi-value output rows.

use std::fmt::Display;

use cpui::{IconName, Ui, t};

/// Small ghost icon+text button that copies `value` and shows a success toast.
pub fn copy_button(ui: &mut Ui<'_>, value: &str) {
    let disabled = value.is_empty();
    if ui
        .button(t!("common-copy"))
        .ghost()
        .small()
        .icon(IconName::Copy)
        .tooltip(t!("common-copy"))
        .disabled(disabled)
        .clicked()
    {
        ui.copy_text(value);
        ui.toast(t!("common-copied")).success();
    }
}

/// Compact icon-only ghost button that copies `value` and shows a success toast.
pub fn copy_icon_button(ui: &mut Ui<'_>, value: &str) {
    let disabled = value.is_empty();
    if ui
        .button(t!("common-copy"))
        .ghost()
        .small()
        .icon(IconName::Copy)
        .icon_only()
        .tooltip(t!("common-copy"))
        .disabled(disabled)
        .clicked()
    {
        ui.copy_text(value);
        ui.toast(t!("common-copied")).success();
    }
}

/// Displays a single labeled read-only value with an inline copy button.
pub fn value_row(ui: &mut Ui<'_>, label: impl Display, value: &str) {
    value_row_with_badge(ui, label, value, None::<&str>, false);
}

/// Displays a labeled read-only value with an optional status badge and copy button.
pub fn value_row_with_badge(
    ui: &mut Ui<'_>,
    label: impl Display,
    value: &str,
    badge: Option<impl Display>,
    highlight_success: bool,
) {
    let t = ui.theme();
    let border = if highlight_success {
        t.success
    } else {
        t.border
    };
    let mut display = value.to_owned();
    ui.row()
        .w_fill()
        .px(12)
        .py(8)
        .gap(10)
        .items_center()
        .bg_surface()
        .border(1, border)
        .rounded_lg()
        .children(|ui| {
            ui.text(label).text_sm().muted().w(130).truncate();
            ui.text_input(&mut display).read_only().w_fill();
            if let Some(badge_text) = badge {
                if highlight_success {
                    ui.badge(badge_text).success();
                } else {
                    ui.badge(badge_text);
                }
            }
            copy_icon_button(ui, value);
        });
}
