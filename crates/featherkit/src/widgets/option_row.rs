//! Configuration option row card (left icon + title/description + right control).

use std::fmt::Display;

use cpui::{IconName, Ui};

/// Renders a single configuration row as a subtle surface card.
pub fn option_row<T: Display, D: Display>(
    ui: &mut Ui<'_>,
    icon: IconName,
    title: T,
    description: Option<D>,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let muted = ui.theme().muted_foreground;
    ui.row()
        .w_fill()
        .px(14)
        .py(10)
        .gap(12)
        .items_center()
        .bg_surface()
        .bordered()
        .rounded_lg()
        .children(|ui| {
            ui.icon(icon).size(18).text_color(muted);
            ui.column().w_fill().gap(2).children(|ui| {
                ui.text(title).font_medium();
                if let Some(desc) = description {
                    ui.text(desc).text_sm().muted();
                }
            });
            ui.row().gap(8).items_center().children(control);
        });
}
