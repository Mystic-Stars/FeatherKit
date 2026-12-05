//! Configuration option row (left icon + title/description + right control).

use std::fmt::Display;

use cpui::{IconName, Ui};

use crate::theme::{self, RADIUS_PANEL};
use crate::widgets::page::enter_group_row;

/// Renders a single configuration row.
///
/// Inside a [`group`](crate::widgets::group) the row is flat and separated from its siblings by a
/// hairline; on its own it renders as a one-row tinted block. The name sits on the left with an
/// optional description under it, the control on the right.
pub fn option_row<T: Display, D: Display>(
    ui: &mut Ui<'_>,
    icon: IconName,
    title: T,
    description: Option<D>,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let grouped = enter_group_row(ui);
    let t = ui.theme();
    let dim = theme::text_dim(&t);
    let bg = theme::group_bg(&t);
    let tall = description.is_some();
    ui.row()
        .w_fill()
        .min_h(if tall { 54 } else { 40 })
        .px(14)
        .py(7)
        .gap(12)
        .items_center()
        .when(!grouped, |r| r.bg(bg).rounded(RADIUS_PANEL))
        .children(|ui| {
            ui.icon(icon).size(15).text_color(dim);
            ui.column().w_fill().gap(1).children(|ui| {
                ui.text(title);
                if let Some(desc) = description {
                    ui.text(desc).text_sm().muted();
                }
            });
            ui.row().gap(8).items_center().children(control);
        });
}
