//! Copy buttons and read-only multi-value output rows.

use std::fmt::Display;

use cpui::{IconName, Ui, t};

use crate::widgets::page::enter_group_row;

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

/// Displays a labeled read-only monospaced value with an optional status badge and copy button.
///
/// Inside a [`group`](crate::widgets::group) the row is flat; on its own it renders as a tinted
/// block.
/// Empty values show a muted dash placeholder and disable the copy button.
pub fn value_row_with_badge(
    ui: &mut Ui<'_>,
    label: impl Display,
    value: &str,
    badge: Option<impl Display>,
    highlight_success: bool,
) {
    let grouped = enter_group_row(ui);
    let t = ui.theme();
    let bg = crate::theme::group_bg(&t);
    ui.row()
        .w_fill()
        .min_h(40)
        .px(14)
        .py(5)
        .gap(12)
        .items_center()
        .when(!grouped, |r| r.bg(bg).rounded(crate::theme::RADIUS_PANEL))
        .children(|ui| {
            ui.text(label).text_sm().muted().w(128).truncate();
            if value.is_empty() {
                ui.text("—").muted().w_fill();
            } else {
                let color = if highlight_success {
                    t.success
                } else {
                    t.foreground
                };
                ui.text(value)
                    .mono()
                    .selectable()
                    .text_color(color)
                    .truncate()
                    .tooltip(value)
                    .w_fill();
            }
            if let Some(badge_text) = badge {
                if highlight_success {
                    ui.badge(badge_text).success().icon(IconName::Check);
                } else {
                    ui.badge(badge_text);
                }
            }
            copy_icon_button(ui, value);
        });
}
