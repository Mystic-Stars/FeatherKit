//! Tab bar at the top of the content card: Home, then one pill per open tool (Winc's file tabs).
//!
//! The current tab is a solid capsule tinted with a little accent and outlined with a deeper
//! tint; the others are flat, separated by short hairlines, and light up on hover.

use cpui::{Align, CursorIcon, IconName, Side, Ui, t};

use crate::app::Page;
use crate::i18n;
use crate::registry::{ToolId, meta};
use crate::theme::{self, RADIUS_ROW};

/// Height of the tab bar row.
pub const TAB_BAR_H: f32 = 40.0;
/// Height of a tab pill.
const TAB_H: f32 = 28.0;
/// Corner radius of a tab pill.
const TAB_RADIUS: f32 = RADIUS_ROW + 2.0;
/// Widest a tab gets before its name is truncated.
const TAB_MAX_W: f32 = 200.0;

/// Interactions reported by the tab bar.
#[derive(Debug, Default, Clone, Copy)]
pub struct TabEvents {
    /// A tab (or Home) was clicked.
    pub activate: Option<Page>,
    /// The close button of a tab was clicked.
    pub close: Option<ToolId>,
    /// "Close other tabs" was chosen in the overflow menu.
    pub close_others: bool,
    /// "Close all tabs" was chosen in the overflow menu.
    pub close_all: bool,
}

/// Draws the tab bar for `tabs` with `page` current, and `trailing` controls on the right.
pub fn show(
    ui: &mut Ui<'_>,
    page: Page,
    tabs: &[ToolId],
    trailing: impl FnOnce(&mut Ui<'_>),
) -> TabEvents {
    let mut ev = TabEvents::default();
    ui.row()
        .w_fill()
        .h(TAB_BAR_H)
        .px(6)
        .gap(2)
        .items_center()
        .children(|ui| {
            if home_tab(ui, page == Page::Home) {
                ev.activate = Some(Page::Home);
            }
            ui.scroll()
                .flex_row()
                .w_fill()
                .h(TAB_BAR_H)
                .items_center()
                .children(|ui| {
                    let mut prev_current = page == Page::Home;
                    for (i, &id) in tabs.iter().enumerate() {
                        let current = page == Page::Tool(id);
                        divider(ui, i == 0 || prev_current || current);
                        ui.key(("tab", id), |ui| {
                            let (clicked, closed) = tab(ui, id, current);
                            if closed {
                                ev.close = Some(id);
                            } else if clicked {
                                ev.activate = Some(Page::Tool(id));
                            }
                        });
                        prev_current = current;
                    }
                });
            ui.row().gap(2).items_center().children(|ui| {
                if !tabs.is_empty() {
                    overflow_menu(ui, page, tabs, &mut ev);
                }
                trailing(ui);
            });
        });
    ev
}

/// A short vertical hairline between two flat tabs; `hidden` keeps the space but draws nothing.
fn divider(ui: &mut Ui<'_>, hidden: bool) {
    let t = ui.theme();
    let color = if hidden {
        t.border.alpha(0.0)
    } else {
        t.border
    };
    ui.row().w(9).h(14).justify_center().children(|ui| {
        ui.row().w(1).h_fill().bg(color).children(|_| {});
    });
}

/// The Home tab: an icon-only toggle, pressed (neutral grey) while Home is current. Home is a
/// fixed place rather than a document, so it never takes the accent tint of a current tab.
fn home_tab(ui: &mut Ui<'_>, current: bool) -> bool {
    let label = t!("app-home").to_string();
    let mut on = current;
    ui.toggle(&mut on, &label)
        .icon(IconName::Home)
        .icon_only()
        .tooltip(&label)
        .changed()
}

/// One tool tab; returns `(clicked, close_clicked)`.
fn tab(ui: &mut Ui<'_>, id: ToolId, current: bool) -> (bool, bool) {
    let t = ui.theme();
    let m = meta(id);
    let (fill, edge) = pill_colors(&t, current);
    let hover = theme::hover_bg(&t);
    let (icon_color, text_color) = if current {
        (theme::accent_line(&t), t.foreground)
    } else {
        (t.muted_foreground, t.muted_foreground)
    };
    let dim = theme::text_dim(&t);
    let mut closed = false;
    let (_, resp) = ui
        .row()
        .h(TAB_H)
        .max_w(TAB_MAX_W)
        .pl(10)
        .pr(4)
        .gap(6)
        .items_center()
        .rounded(TAB_RADIUS)
        .bg(fill)
        .border(1, edge)
        .when(!current, |r| r.hover(|s| s.bg(hover)))
        .children_with_response(|ui| {
            ui.icon(m.icon).size(14).text_color(icon_color);
            ui.text(i18n::msg(m.name_id))
                .text_color(text_color)
                .truncate();
            // No tooltip on the glyph: an icon with a tooltip takes the click itself.
            let (_, close) = ui
                .row()
                .size(18, 18)
                .center()
                .rounded(4)
                .hover(|s| s.bg(hover))
                .children_with_response(|ui| {
                    ui.icon(IconName::Close).size(10).text_color(if current {
                        t.muted_foreground
                    } else {
                        dim
                    });
                });
            closed = close.clicked();
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    (resp.clicked(), closed)
}

fn pill_colors(t: &cpui::Theme, current: bool) -> (cpui::Color, cpui::Color) {
    if current {
        (theme::tab_fill(t), theme::tab_edge(t))
    } else {
        (t.surface.alpha(0.0), t.surface.alpha(0.0))
    }
}

/// "⌄" menu listing every open tab, plus close-others / close-all.
fn overflow_menu(ui: &mut Ui<'_>, page: Page, tabs: &[ToolId], ev: &mut TabEvents) {
    let label = t!("app-tab-list");
    let trigger = ui
        .button(&label)
        .ghost()
        .small()
        .icon(IconName::ChevronDown)
        .icon_only()
        .tooltip(&label)
        .response();
    ui.dropdown_menu(&trigger)
        .side(Side::Bottom)
        .align(Align::End)
        .children(|ui| {
            for &id in tabs {
                let m = meta(id);
                ui.key(("tab-menu", id), |ui| {
                    let item = ui
                        .menu_item(i18n::msg(m.name_id))
                        .icon(m.icon)
                        .when(page == Page::Tool(id), |i| i.icon(IconName::Check));
                    if item.clicked() {
                        ev.activate = Some(Page::Tool(id));
                    }
                });
            }
            ui.menu_separator();
            if ui
                .menu_item(t!("app-tab-close-others"))
                .disabled(tabs.len() < 2 || page == Page::Home)
                .clicked()
            {
                ev.close_others = true;
            }
            if ui.menu_item(t!("app-tab-close-all")).clicked() {
                ev.close_all = true;
            }
        });
}
