//! Tab bar at the top of the content card: Home, open tool tabs, `+`, and `⌄` (aligned with
//! Winc's `view/workspace/top_bar.rs`).
//!
//! Each tab is a borderless 26 px capsule (`radius = 8`): the active tab has a soft accent-tinted
//! fill (`theme::tab_fill`), inactive tabs are transparent and light up with `theme::hover_bg` on
//! hover. Adjacent plain (neither active nor hovered) tabs are separated by a 14 px vertical
//! hairline centered in the 4 px gap. The circular 16 px close button appears only on the active
//! or hovered tab while always reserving its width so labels never shift.

use cpui::{Align, CursorIcon, IconName, Response, Side, Ui, t};

use crate::app::Page;
use crate::i18n;
use crate::registry::{ToolId, meta};
use crate::theme::{self, RADIUS_ROW};

/// Height of the tab bar row (Winc `TOP_BAR`).
pub const TAB_BAR_H: f32 = 40.0;
/// Height of a tab capsule (Winc `TAB_HEIGHT`).
const TAB_H: f32 = 26.0;
/// Corner radius of a tab capsule (Winc `RADIUS_TAB`).
const TAB_RADIUS: f32 = RADIUS_ROW + 2.0;
/// Gap between adjacent tabs (Winc `TAB_GAP`).
const TAB_GAP: f32 = 4.0;
/// Leading inset of the first tab, equal to its top/bottom margin (Winc `TAB_INSET`).
const TAB_INSET: f32 = (TAB_BAR_H - TAB_H) / 2.0;
/// Trailing inset on the right edge of the tab bar (Winc `top_bar.right() - 8.0`).
const TAB_RIGHT_INSET: f32 = 8.0;
/// Narrowest a tool tab gets (Winc `TAB_WIDTH_MIN`).
const TAB_MIN_W: f32 = 80.0;
/// Widest a tool tab gets before its title truncates (Winc `TAB_WIDTH_MAX`).
const TAB_MAX_W: f32 = 180.0;
/// Height of the vertical hairline between two plain tabs (Winc `TAB_DIVIDER`).
const TAB_DIVIDER_H: f32 = 14.0;
/// Width of the Home icon tab.
const HOME_W: f32 = 28.0;
/// Diameter of the circular close button inside a tab (Winc `tab_close`).
const CLOSE_SIZE: f32 = 16.0;
/// Side length of top-bar icon buttons (`+` and `⌄`, Winc `BUTTON`).
const BUTTON_SIZE: f32 = 28.0;
/// Gap between the clipped tab strip and the pinned `+` button when overflowing.
const OVERFLOW_BTN_GAP: f32 = 6.0;
/// Gap between `+` and `⌄` when overflowing (Winc `TAB_LIST_GAP`).
const TAB_LIST_GAP: f32 = 2.0;

/// Interactions reported by the tab bar.
#[derive(Debug, Default, Clone, Copy)]
pub struct TabEvents {
    /// A tab (or Home) was clicked.
    pub activate: Option<Page>,
    /// The close button (or context menu "Close tab") of a tab was clicked.
    pub close: Option<ToolId>,
    /// "Close other tabs" was chosen, keeping the specified tool open.
    pub close_others: Option<ToolId>,
    /// "Close all tabs" was chosen.
    pub close_all: bool,
    /// The `+` button was clicked to open a tool via Quick Search.
    pub open_search: bool,
}

#[derive(Clone, Default)]
struct TabBarState {
    scroll: f32,
    view_w: f32,
    tabs_w: f32,
    overflow: bool,
    hovered: Option<Page>,
    hovered_close: Option<ToolId>,
    hovered_plus: bool,
    hovered_list: bool,
    revealed: Option<Page>,
    was_over_strip: bool,
}

/// Draws the tab bar for `tabs` with `page` current.
///
/// `leading` is drawn before the Home tab (used to place the sidebar expand toggle when the OS
/// title bar is active and the sidebar is hidden).
pub fn show(
    ui: &mut Ui<'_>,
    page: Page,
    tabs: &[ToolId],
    leading: impl FnOnce(&mut Ui<'_>),
) -> TabEvents {
    let mut ev = TabEvents::default();
    let state_key = ("shell", "tab-bar");
    let mut state = ui.local(state_key, TabBarState::default);

    // Horizontal wheel scrolling (vertical wheel scrolls horizontally over the tab bar, as Winc).
    let wheel = if ui.input().scroll_x != 0.0 {
        ui.input().scroll_x
    } else {
        ui.input().scroll
    };
    let prev_max = (state.tabs_w - state.view_w).max(0.0);
    let mut wheel_applied = false;
    if wheel != 0.0 && state.was_over_strip && prev_max > 0.5 {
        state.scroll = (state.scroll + wheel).clamp(0.0, prev_max);
        wheel_applied = true;
    }

    let is_plain = |target: Page| target != page && state.hovered != Some(target);
    let mut next_hovered: Option<Page> = None;
    let mut next_hovered_close: Option<ToolId> = None;
    let mut next_hovered_plus = false;
    let mut next_hovered_list = false;
    let mut active_tab_rect: Option<cpui::Rect> = None;

    let (strip_area_resp, viewport_resp, tabs_only_resp) = ui
        .row()
        .w_fill()
        .h(TAB_BAR_H)
        .pl(TAB_INSET)
        .pr(TAB_RIGHT_INSET)
        .items_center()
        .children(|ui| {
            leading(ui);

            let (home_clicked, home_hovered) = home_tab(ui, page == Page::Home);
            if home_hovered {
                next_hovered = Some(Page::Home);
            }
            if home_clicked {
                ev.activate = Some(Page::Home);
            }

            // Divider between Home and the first tool tab (only when tabs exist and un-scrolled).
            if let Some(&first) = tabs.first() {
                let show_line =
                    state.scroll <= 0.5 && is_plain(Page::Home) && is_plain(Page::Tool(first));
                divider(ui, !show_line);
            } else {
                ui.row().w(TAB_GAP).children(|_| {});
            }

            let ((viewport_resp, tabs_only_resp), strip_area_resp) = ui
                .row()
                .w_fill()
                .h(TAB_BAR_H)
                .items_center()
                .children_with_response(|ui| {
                    let (tabs_only_resp, viewport_resp) = ui
                        .row()
                        .w_fill()
                        .h(TAB_BAR_H)
                        .items_center()
                        .overflow_hidden()
                        .children_with_response(|ui| {
                            ui.row()
                                .h_fill()
                                .items_center()
                                .offset(-state.scroll.round(), 0)
                                .children(|ui| {
                                    let (_, tabs_only_resp) =
                                        ui.row().h_fill().items_center().children_with_response(
                                            |ui| {
                                                for (i, &id) in tabs.iter().enumerate() {
                                                    if i > 0 {
                                                        let show_line =
                                                            is_plain(Page::Tool(tabs[i - 1]))
                                                                && is_plain(Page::Tool(id));
                                                        divider(ui, !show_line);
                                                    }
                                                    let current = page == Page::Tool(id);
                                                    let tab_was_hovered =
                                                        state.hovered == Some(Page::Tool(id));
                                                    let close_was_hovered =
                                                        state.hovered_close == Some(id);
                                                    let out = ui.key(("tab", id), |ui| {
                                                        tool_tab(
                                                            ui,
                                                            id,
                                                            current,
                                                            tab_was_hovered,
                                                            close_was_hovered,
                                                            tabs.len(),
                                                            &mut ev,
                                                        )
                                                    });
                                                    if out.tab_hovered {
                                                        next_hovered = Some(Page::Tool(id));
                                                    }
                                                    if out.close_hovered {
                                                        next_hovered_close = Some(id);
                                                    }
                                                    if current {
                                                        active_tab_rect = Some(out.rect);
                                                    }
                                                    if out.closed {
                                                        ev.close = Some(id);
                                                    } else if out.clicked {
                                                        ev.activate = Some(Page::Tool(id));
                                                    }
                                                }
                                            },
                                        );

                                    if !state.overflow {
                                        if !tabs.is_empty() {
                                            ui.row().w(TAB_GAP).children(|_| {});
                                        }
                                        let r = new_tab_button(ui, state.hovered_plus);
                                        next_hovered_plus = r.hovered();
                                        if r.clicked() {
                                            ev.open_search = true;
                                        }
                                    }

                                    tabs_only_resp
                                })
                        });

                    if state.overflow && !tabs.is_empty() {
                        ui.row().w(OVERFLOW_BTN_GAP).children(|_| {});
                        let r = new_tab_button(ui, state.hovered_plus);
                        next_hovered_plus = r.hovered();
                        if r.clicked() {
                            ev.open_search = true;
                        }
                        ui.row().w(TAB_LIST_GAP).children(|_| {});
                        next_hovered_list =
                            overflow_menu(ui, page, tabs, state.hovered_list, &mut ev);
                    }

                    (viewport_resp, tabs_only_resp)
                });

            (strip_area_resp, viewport_resp, tabs_only_resp)
        });

    let total_room = strip_area_resp.rect().w;
    let tabs_w = tabs_only_resp.rect().w;
    let view_w = viewport_resp.rect().w;
    let next_overflow = !tabs.is_empty() && tabs_w + TAB_GAP + BUTTON_SIZE > total_room + 0.5;
    let max_scroll = if next_overflow {
        (tabs_w - view_w).max(0.0)
    } else {
        0.0
    };

    if next_overflow != state.overflow {
        state.overflow = next_overflow;
        ui.request_repaint();
    }

    // Scroll the newly activated tab into view when the active page changes.
    if state.revealed != Some(page) {
        if let Some(rect) = active_tab_rect
            && view_w > 0.0
            && next_overflow
        {
            let start = rect.x - tabs_only_resp.rect().x;
            let end = start + rect.w;
            if start < state.scroll {
                state.scroll = start;
            } else if end > state.scroll + view_w {
                state.scroll = end - view_w;
            }
            ui.request_repaint();
        }
        state.revealed = Some(page);
    }

    let over_strip = viewport_resp.hovered();
    if !wheel_applied && wheel != 0.0 && over_strip && max_scroll > 0.5 {
        state.scroll = (state.scroll + wheel).clamp(0.0, max_scroll);
        ui.request_repaint();
    }

    let clamped = state.scroll.clamp(0.0, max_scroll);
    if (clamped - state.scroll).abs() > 0.01 {
        state.scroll = clamped;
        ui.request_repaint();
    }

    let hover_changed = next_hovered != state.hovered
        || next_hovered_close != state.hovered_close
        || next_hovered_plus != state.hovered_plus
        || next_hovered_list != state.hovered_list;
    if hover_changed {
        ui.request_repaint();
    }

    state.hovered = next_hovered;
    state.hovered_close = next_hovered_close;
    state.hovered_plus = next_hovered_plus;
    state.hovered_list = next_hovered_list;
    state.view_w = view_w;
    state.tabs_w = tabs_w;
    state.was_over_strip = over_strip;
    ui.local_mut(state_key, TabBarState::default, |kept| *kept = state);

    ev
}

/// A 1×14 vertical hairline centered inside the 4 px gap between two plain tabs; `hidden` keeps
/// the 4 px gap without drawing a line.
fn divider(ui: &mut Ui<'_>, hidden: bool) {
    let t = ui.theme();
    let color = if hidden {
        t.surface.alpha(0.0)
    } else {
        theme::tab_divider(&t)
    };
    ui.row()
        .w(TAB_GAP)
        .h(TAB_DIVIDER_H)
        .justify_center()
        .children(|ui| {
            ui.row().w(1).h_fill().bg(color).children(|_| {});
        });
}

/// The Home tab: a borderless 28×26 capsule aligned with the tool tabs.
fn home_tab(ui: &mut Ui<'_>, current: bool) -> (bool, bool) {
    let t = ui.theme();
    let label = t!("app-home").to_string();
    let hover = theme::hover_bg(&t);
    let fill = if current {
        theme::tab_fill(&t)
    } else {
        t.surface.alpha(0.0)
    };
    let icon_color = if current {
        theme::accent_line(&t)
    } else {
        t.muted_foreground
    };
    // Stack a transparent fill hit layer above the icon: CPUI icons register as widgets and would
    // otherwise absorb clicks landing directly on the glyph center.
    let (hit, _) = ui
        .stack()
        .size(HOME_W, TAB_H)
        .center()
        .rounded(TAB_RADIUS)
        .bg(fill)
        .when(!current, |r| r.hover(|s| s.bg(hover)))
        .children_with_response(|ui| {
            ui.icon(IconName::Home).size(14).text_color(icon_color);
            ui.row().fill().children_with_response(|_| {}).1
        });
    ui.tooltip(&hit, &label);
    if hit.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    (hit.clicked(), hit.hovered())
}

struct TabOutput {
    clicked: bool,
    closed: bool,
    tab_hovered: bool,
    close_hovered: bool,
    rect: cpui::Rect,
}

/// One tool tab capsule (Winc `draw_tab`): borderless, 26 px tall, 80–180 px wide, circular 16 px
/// close button visible only when active or hovered, plus right-click context menu.
fn tool_tab(
    ui: &mut Ui<'_>,
    id: ToolId,
    current: bool,
    tab_was_hovered: bool,
    close_was_hovered: bool,
    total_tabs: usize,
    ev: &mut TabEvents,
) -> TabOutput {
    let t = ui.theme();
    let m = meta(id);
    let hover = theme::hover_bg(&t);
    let dim = theme::text_dim(&t);
    let fill = if current {
        theme::tab_fill(&t)
    } else {
        t.surface.alpha(0.0)
    };
    let (icon_color, text_color) = if current {
        (theme::accent_line(&t), t.foreground)
    } else {
        (t.muted_foreground, t.muted_foreground)
    };
    let show_close = current || tab_was_hovered;

    let mut closed = false;
    let mut close_hovered = false;
    let (hit, outer) = ui
        .stack()
        .h(TAB_H)
        .min_w(TAB_MIN_W)
        .max_w(TAB_MAX_W)
        .rounded(TAB_RADIUS)
        .bg(fill)
        .when(!current, |r| r.hover(|s| s.bg(hover)))
        .children_with_response(|ui| {
            ui.row()
                .w_fill()
                .h_fill()
                .pl(10)
                .pr(6)
                .gap(6)
                .items_center()
                .children(|ui| {
                    ui.icon(m.icon).size(14).text_color(icon_color);
                    ui.text(i18n::msg(m.name_id))
                        .text_color(text_color)
                        .w_fill()
                        .truncate();
                    // Reserve close-button width so the title never shifts when hovering.
                    ui.row().size(CLOSE_SIZE, CLOSE_SIZE).children(|_| {});
                });

            // Transparent hit layer over the whole tab so clicks/right-clicks on the icon work.
            let (_, hit) = ui.row().fill().children_with_response(|_| {});

            if show_close {
                let close_color = if close_was_hovered {
                    t.muted_foreground
                } else {
                    dim
                };
                let (close_hit, _) = ui
                    .stack()
                    .size(CLOSE_SIZE, CLOSE_SIZE)
                    .center()
                    .self_center()
                    .justify_self_end()
                    .offset(-6, 0)
                    .rounded_full()
                    .hover(|s| s.bg(hover))
                    .children_with_response(|ui| {
                        ui.icon(IconName::Close).size(10).text_color(close_color);
                        ui.row().fill().children_with_response(|_| {}).1
                    });
                closed = close_hit.clicked();
                close_hovered = close_hit.hovered();
            }

            hit
        });

    if outer.rect().w >= TAB_MAX_W - 0.5 {
        ui.tooltip(&hit, i18n::msg(m.name_id));
    }
    if outer.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }

    ui.context_menu(&hit).children(|ui| {
        if ui.menu_item(t!("app-tab-close")).clicked() {
            ev.close = Some(id);
        }
        if ui
            .menu_item(t!("app-tab-close-others"))
            .disabled(total_tabs < 2)
            .clicked()
        {
            ev.close_others = Some(id);
        }
        if ui.menu_item(t!("app-tab-close-all")).clicked() {
            ev.close_all = true;
        }
    });

    TabOutput {
        clicked: hit.clicked(),
        closed,
        tab_hovered: outer.hovered(),
        close_hovered,
        rect: outer.rect(),
    }
}

/// `+` button following the last tab (or pinned right of the strip on overflow), styled like
/// Winc's top-bar `new_tab` button.
fn new_tab_button(ui: &mut Ui<'_>, was_hovered: bool) -> Response {
    let label = t!("app-tab-new").to_string();
    top_bar_icon_button(ui, IconName::Plus, 13.0, &label, was_hovered)
}

/// `⌄` menu listing every open tab, plus close-others / close-all. Returns whether hovered.
fn overflow_menu(
    ui: &mut Ui<'_>,
    page: Page,
    tabs: &[ToolId],
    was_hovered: bool,
    ev: &mut TabEvents,
) -> bool {
    let label = t!("app-tab-list").to_string();
    let trigger = top_bar_icon_button(ui, IconName::ChevronDown, 13.0, &label, was_hovered);
    let hovered = trigger.hovered();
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
            let active_tool = match page {
                Page::Tool(id) => Some(id),
                Page::Home => None,
            };
            if ui
                .menu_item(t!("app-tab-close-others"))
                .disabled(tabs.len() < 2 || active_tool.is_none())
                .clicked()
            {
                ev.close_others = active_tool;
            }
            if ui.menu_item(t!("app-tab-close-all")).clicked() {
                ev.close_all = true;
            }
        });
    hovered
}

/// A 28×28 borderless icon button matching Winc's `draw_button`: transparent at rest with a muted
/// glyph, soft hover fill and foreground glyph on hover.
fn top_bar_icon_button(
    ui: &mut Ui<'_>,
    icon: IconName,
    icon_size: f32,
    label: &str,
    was_hovered: bool,
) -> Response {
    let t = ui.theme();
    let hover = theme::hover_bg(&t);
    let color = if was_hovered {
        t.foreground
    } else {
        t.muted_foreground
    };
    let (hit, _) = ui
        .stack()
        .size(BUTTON_SIZE, BUTTON_SIZE)
        .center()
        .rounded(RADIUS_ROW)
        .hover(|s| s.bg(hover))
        .children_with_response(|ui| {
            ui.icon(icon).size(icon_size).text_color(color);
            ui.row().fill().children_with_response(|_| {}).1
        });
    ui.tooltip(&hit, label);
    if hit.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    hit
}
