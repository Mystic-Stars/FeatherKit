//! Custom frameless window title bar built strictly from native CPUI widgets.

use cpui::{IconName, Ui, t};

use crate::actions::Command;
use crate::shell::{brand_icon, window_chrome};

/// Logical height of the custom title bar in frameless mode.
pub const TITLEBAR_HEIGHT: f32 = 40.0;

/// Events emitted by the custom title bar.
#[derive(Debug, Clone, Copy, Default)]
pub struct TitleBarEvents {
    pub toggle_pin: bool,
}

/// Renders the custom frameless title bar.
///
/// When `onboarding` is true (welcome screen), navigation controls like sidebar toggle and
/// quick search are hidden so the welcome canvas stays calm and focused.
pub fn show(
    ui: &mut Ui<'_>,
    sidebar_collapsed: bool,
    always_on_top: bool,
    onboarding: bool,
    subtitle: Option<String>,
) -> TitleBarEvents {
    let mut ev = TitleBarEvents::default();
    let t = ui.theme();
    let bar = ui.title_bar_insets();
    let height = TITLEBAR_HEIGHT.max(bar.height);
    let bg = t.background.mix(t.muted, 0.35);

    ui.row()
        .w_fill()
        .h(height)
        .pl(bar.left.max(8.0))
        .pr(bar.right.max(6.0))
        .gap(8)
        .items_center()
        .bg(bg)
        .drag_window()
        .children(|ui| {
            // Left: sidebar toggle + brand identity
            if !onboarding {
                let toggle_icon = if sidebar_collapsed {
                    IconName::SidebarCollapsed
                } else {
                    IconName::Sidebar
                };
                let toggle_label = if sidebar_collapsed {
                    t!("app-sidebar-expand").to_string()
                } else {
                    t!("app-sidebar-collapse").to_string()
                };
                ui.button(&toggle_label)
                    .ghost()
                    .small()
                    .icon(toggle_icon)
                    .icon_only()
                    .tooltip(&toggle_label)
                    .action(Command::ToggleSidebar);
            }

            ui.row().gap(8).items_center().pl(4).children(|ui| {
                if let Some(bmp) = brand_icon() {
                    ui.image(bmp).size(20, 20);
                } else {
                    ui.icon(IconName::Sparkle).size(16).text_color(t.accent);
                }
                ui.text(t!("app-title")).text_sm().font_semibold();
                if let Some(sub) = subtitle {
                    ui.text("/").text_sm().muted();
                    ui.text(sub).text_sm().muted().truncate();
                }
            });

            // Center draggable spacer
            ui.spacer();

            // Quick search trigger (compact command-palette button)
            if !onboarding {
                ui.button(t!("app-search-dialog-title"))
                    .outline()
                    .small()
                    .icon(IconName::Search)
                    .tooltip(t!("app-search-dialog-title"))
                    .action(Command::FocusSearch);
            }

            // Always-on-top pin button
            if !onboarding {
                let pin_label = if always_on_top {
                    t!("app-pin-on")
                } else {
                    t!("app-pin-off")
                };
                let pin_tip = if always_on_top {
                    t!("app-pin-on")
                } else {
                    t!("app-pin-off")
                };
                if ui
                    .button(pin_label)
                    .small()
                    .icon(IconName::Pin)
                    .icon_only()
                    .tooltip(pin_tip)
                    .when(always_on_top, |b| b.primary())
                    .when(!always_on_top, |b| b.ghost())
                    .clicked()
                {
                    ev.toggle_pin = true;
                }
            }

            // Native-style Windows caption controls (Minimize / Maximize-Restore / Close)
            if window_chrome::needs_window_buttons() {
                let maximized = window_chrome::is_maximized();
                if !onboarding {
                    ui.column().w(1).h(16).bg(t.border_strong).children(|_| {});
                }
                ui.row().gap(2).items_center().children(|ui| {
                    if ui
                        .button(t!("app-window-minimize"))
                        .ghost()
                        .small()
                        .icon(IconName::Minus)
                        .icon_only()
                        .tooltip(t!("app-window-minimize"))
                        .clicked()
                    {
                        window_chrome::minimize();
                    }

                    let max_icon = if maximized {
                        IconName::WindowRestore
                    } else {
                        IconName::WindowMaximize
                    };
                    let max_tip = if maximized {
                        t!("app-window-restore")
                    } else {
                        t!("app-window-maximize")
                    };
                    if ui
                        .button(max_tip)
                        .ghost()
                        .small()
                        .icon(max_icon)
                        .icon_only()
                        .tooltip(if maximized {
                            t!("app-window-restore")
                        } else {
                            t!("app-window-maximize")
                        })
                        .clicked()
                    {
                        window_chrome::toggle_maximize();
                    }

                    if ui
                        .button(t!("app-window-close"))
                        .ghost()
                        .small()
                        .icon(IconName::Close)
                        .icon_only()
                        .tooltip(t!("app-window-close"))
                        .clicked()
                    {
                        ui.close_window();
                    }
                });
            }
        });

    ui.separator();
    ev
}
