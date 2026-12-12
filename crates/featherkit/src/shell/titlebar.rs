//! Custom frameless window title bar built strictly from native CPUI widgets.
//!
//! The bar sits directly on the window frame color above the two cards, so the cards appear to
//! float like Winc's islands: sidebar toggle and brand on the left, the Quick Search entry in the
//! middle, and caption buttons on the right.

use std::cell::Cell;

use cpui::{CursorIcon, IconName, Ui, t};

use crate::actions::Command;
use crate::shell::{brand_icon, window_chrome};
use crate::theme::{self, RADIUS_ROW};
use crate::widgets::search_trigger;

/// Logical height of the custom title bar in frameless mode.
pub const TITLEBAR_HEIGHT: f32 = 40.0;

/// Width bounds of the centered Quick Search entry.
const SEARCH_MIN_W: f32 = 220.0;
const SEARCH_MAX_W: f32 = 420.0;
/// Size of a caption button (Winc's top-bar button).
const CAPTION: f32 = 28.0;

thread_local! {
    /// Whether the pointer was over the close button last frame, so its glyph can turn white on
    /// the red hover.
    static CLOSE_HOVER: Cell<bool> = const { Cell::new(false) };
}

/// Events emitted by the custom title bar.
#[derive(Debug, Clone, Copy, Default)]
pub struct TitleBarEvents {
    pub open_search: bool,
}

/// Renders the custom frameless title bar.
///
/// When `onboarding` is true (first-run setup), navigation controls like the sidebar toggle and
/// the Quick Search entry are hidden so the setup page stays calm and focused.
pub fn show(ui: &mut Ui<'_>, sidebar_collapsed: bool, onboarding: bool) -> TitleBarEvents {
    let mut ev = TitleBarEvents::default();
    let bar = ui.title_bar_insets();
    let height = TITLEBAR_HEIGHT.max(bar.height);

    ui.row()
        .w_fill()
        .h(height)
        .pl(bar.left.max(theme::ISLAND_GAP + 4.0))
        .pr(bar.right.max(theme::ISLAND_GAP + 2.0))
        .gap(8)
        .items_center()
        .drag_window()
        .children(|ui| {
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                if !onboarding {
                    let label = if sidebar_collapsed {
                        t!("app-sidebar-expand")
                    } else {
                        t!("app-sidebar-collapse")
                    };
                    let icon = if sidebar_collapsed {
                        IconName::SidebarCollapsed
                    } else {
                        IconName::Sidebar
                    };
                    ui.button(&label)
                        .ghost()
                        .icon(icon)
                        .icon_only()
                        .tooltip(&label)
                        .action(Command::ToggleSidebar);
                }
                brand(ui);
            });

            if !onboarding {
                let search_w = (ui.window_size().0 * 0.32).clamp(SEARCH_MIN_W, SEARCH_MAX_W);
                ui.row().w(search_w).items_center().children(|ui| {
                    if search_trigger(ui, CAPTION) {
                        ev.open_search = true;
                    }
                });
            }

            ui.row()
                .w_fill()
                .gap(2)
                .items_center()
                .justify_end()
                .children(|ui| {
                    if window_chrome::needs_window_buttons() {
                        caption_buttons(ui);
                    }
                });
        });

    ev
}

/// Brand mark and product name.
fn brand(ui: &mut Ui<'_>) {
    let accent = ui.theme().accent;
    ui.row().gap(8).pl(2).items_center().children(|ui| {
        if let Some(bmp) = brand_icon() {
            ui.image(bmp).size(18, 18);
        } else {
            ui.icon(IconName::Leaf).size(16).text_color(accent);
        }
        ui.text(t!("app-title")).font_semibold();
    });
}

/// Minimize / maximize-restore / close, styled like Winc's top-bar buttons: a light fill on
/// hover, and red with a white glyph for close.
fn caption_buttons(ui: &mut Ui<'_>) {
    let maximized = ui.window_maximized();
    let (max_icon, max_label) = if maximized {
        (IconName::WindowRestore, t!("app-window-restore"))
    } else {
        (IconName::WindowMaximize, t!("app-window-maximize"))
    };
    if ui
        .button(t!("app-window-minimize"))
        .ghost()
        .icon(IconName::Minus)
        .icon_only()
        .tab_stop(false)
        .tooltip(t!("app-window-minimize"))
        .clicked()
    {
        ui.minimize_window();
    }
    if ui
        .button(&max_label)
        .ghost()
        .icon(max_icon)
        .icon_only()
        .tab_stop(false)
        .tooltip(&max_label)
        .clicked()
    {
        ui.set_window_maximized(!maximized);
    }
    if close_button(ui) {
        ui.request_close();
    }
}

/// The close caption button: red with a white glyph on hover. Built from a container because a
/// button's glyph color cannot follow its hover state.
fn close_button(ui: &mut Ui<'_>) -> bool {
    let t = ui.theme();
    let was_hovered = CLOSE_HOVER.with(Cell::get);
    let color = if was_hovered {
        t.danger_foreground
    } else {
        t.muted_foreground
    };
    let (_, resp) = ui
        .row()
        .size(CAPTION, CAPTION)
        .center()
        .rounded(RADIUS_ROW)
        .hover(|s| s.bg(t.danger))
        .children_with_response(|ui| {
            ui.icon(IconName::Close).size(14).text_color(color);
        });
    ui.tooltip(&resp, t!("common-close"));
    let hovered = resp.hovered();
    if hovered != was_hovered {
        CLOSE_HOVER.with(|c| c.set(hovered));
        ui.request_repaint();
    }
    if hovered {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}
