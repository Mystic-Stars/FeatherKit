//! Configuration option row (left icon + title/description + right control).

use std::fmt::Display;

use cpui::{IconName, Ui};

use crate::widgets::page::enter_group_row;

/// Renders a single configuration row.
///
/// Inside a [`group`](crate::widgets::group) the row is flat and separated from its siblings by a
/// hairline; on its own it renders as a one-row surface card.
pub fn option_row<T: Display, D: Display>(
    ui: &mut Ui<'_>,
    icon: IconName,
    title: T,
    description: Option<D>,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let grouped = enter_group_row(ui);
    let muted = ui.theme().muted_foreground;
    ui.row()
        .w_fill()
        .min_h(52)
        .px(16)
        .py(10)
        .gap(14)
        .items_center()
        .when(!grouped, |r| r.bg_surface().bordered().rounded_lg())
        .children(|ui| {
            ui.icon(icon).size(17).text_color(muted);
            ui.column().w_fill().gap(2).children(|ui| {
                ui.text(title).font_medium();
                if let Some(desc) = description {
                    ui.text(desc).text_sm().muted();
                }
            });
            ui.row().gap(8).items_center().children(control);
        });
}
