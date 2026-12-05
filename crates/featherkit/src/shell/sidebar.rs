//! Left navigation sidebar supporting expanded and collapsed (icon-only rail) modes,
//! plus a layout-stable Recent Tools dropdown menu that never shifts category items.

use cpui::{Align, CursorIcon, IconName, Key, Response, Side, Style, Ui, t};

use crate::actions::Command;
use crate::app::Page;
use crate::i18n;
use crate::registry::{Category, ToolId, meta, search, tools_in};
use crate::settings::{SIDEBAR_COLLAPSED_WIDTH, Settings};
use crate::shell::brand_icon;

/// Events emitted by the sidebar that require root application state updates.
#[derive(Debug, Default)]
pub struct SidebarEvents {
    /// User chose a tool from the Recent Tools dropdown menu.
    pub open_recent: Option<ToolId>,
    /// User clicked "Clear Recent" inside the Recent Tools dropdown menu.
    pub clear_recent: bool,
    /// User folded or unfolded a category group.
    pub toggle_category: Option<Category>,
}

/// Draws the left navigation sidebar in either expanded or collapsed icon-only mode.
///
/// `show_brand_header` should be `true` when the OS native title bar is active (so the
/// sidebar shows the app logo and collapse toggle), and `false` when the custom frameless
/// title bar already displays them.
pub fn show(
    ui: &mut Ui<'_>,
    page: &mut Page,
    search_query: &mut String,
    settings: &Settings,
    show_brand_header: bool,
) -> SidebarEvents {
    if settings.sidebar_collapsed {
        show_collapsed(ui, page, settings, show_brand_header)
    } else {
        show_expanded(ui, page, search_query, settings, show_brand_header)
    }
}

fn show_expanded(
    ui: &mut Ui<'_>,
    page: &mut Page,
    search_query: &mut String,
    settings: &Settings,
    show_brand_header: bool,
) -> SidebarEvents {
    let mut ev = SidebarEvents::default();
    let t = ui.theme();
    let bg = t.background.mix(t.muted, 0.48);
    let accent_fg = t.accent_foreground;

    ui.column().fill().bg(bg).p(10).gap(8).children(|ui| {
        // Brand header + collapse toggle (shown when system window title bar is used)
        if show_brand_header {
            ui.row()
                .w_fill()
                .px(4)
                .py(2)
                .gap(8)
                .items_center()
                .children(|ui| {
                    if let Some(bmp) = brand_icon() {
                        ui.image(bmp).size(24, 24);
                    } else {
                        ui.row()
                            .size(24, 24)
                            .center()
                            .bg(t.accent)
                            .rounded_md()
                            .children(|ui| {
                                ui.icon(IconName::Sparkle).size(14).text_color(accent_fg);
                            });
                    }
                    ui.text(t!("app-title")).font_semibold().w_fill().truncate();
                    ui.button(t!("app-sidebar-collapse"))
                        .ghost()
                        .small()
                        .icon(IconName::SidebarCollapsed)
                        .icon_only()
                        .tooltip(t!("app-sidebar-collapse"))
                        .action(Command::ToggleSidebar);
                });
        }

        // Inline filter input
        let search_resp = ui.row().w_fill().gap(6).items_center().children(|ui| {
            let resp = ui
                .text_input(search_query)
                .icon(IconName::Search)
                .placeholder(t!("app-search"))
                .clearable()
                .small()
                .w_fill()
                .response();
            if show_brand_header && search_query.is_empty() {
                ui.kbd("Ctrl+K");
            }
            resp
        });

        if search_resp.focused() && ui.key_pressed(Key::Escape) && !search_query.is_empty() {
            search_query.clear();
        }

        let trimmed = search_query.trim();
        let results: Vec<ToolId> = if trimmed.is_empty() {
            Vec::new()
        } else {
            search(trimmed)
        };

        if search_resp.submitted()
            && let Some(&first) = results.first()
        {
            *page = Page::Tool(first);
        }

        // Scrollable navigation list
        ui.scroll().w_fill().h_fill().gap(2).children(|ui| {
            if !trimmed.is_empty() {
                if results.is_empty() {
                    ui.column().w_fill().py(24).center().children(|ui| {
                        ui.empty(t!("app-search-empty"))
                            .icon(IconName::Search)
                            .description(t!("app-search-empty-desc"));
                    });
                } else {
                    for id in results {
                        let m = meta(id);
                        ui.key(("search", id), |ui| {
                            ui.sidebar_item(page, Page::Tool(id), i18n::msg(m.name_id))
                                .icon(m.icon);
                        });
                    }
                }
                return;
            }

            // Home
            ui.sidebar_item(page, Page::Home, t!("app-home"))
                .icon(IconName::Home);

            // Layout-stable single-row Recent Tools dropdown trigger (never shifts categories below)
            if settings.show_recent {
                let trigger = recent_expanded_trigger(ui, settings.recent.len());
                recent_dropdown(ui, &trigger, settings, &mut ev);
            }

            // Favorites (explicitly pinned by user)
            if !settings.favorites.is_empty() {
                ui.sidebar_label(t!("app-favorites"));
                for &id in &settings.favorites {
                    let m = meta(id);
                    ui.key(("fav", id), |ui| {
                        ui.sidebar_item(page, Page::Tool(id), i18n::msg(m.name_id))
                            .icon(m.icon);
                    });
                }
            }

            // All categories
            for &cat in Category::ALL {
                let collapsed = settings.is_category_collapsed(cat);
                let holds_active = tools_in(cat).any(|m| *page == Page::Tool(m.id));
                ui.key(("cat-head", cat), |ui| {
                    if category_header(ui, cat, collapsed, holds_active) {
                        ev.toggle_category = Some(cat);
                    }
                });
                if collapsed {
                    continue;
                }
                for item in tools_in(cat) {
                    let shadowed = settings.is_favorite(item.id);
                    ui.key(("cat", item.id), |ui| {
                        nav_item(ui, page, Page::Tool(item.id), shadowed, |ui, current| {
                            ui.sidebar_item(current, Page::Tool(item.id), i18n::msg(item.name_id))
                                .icon(item.icon);
                        });
                    });
                }
            }
        });

        // Footer: Settings
        ui.separator();
        ui.sidebar_item(page, Page::Settings, t!("app-settings"))
            .icon(IconName::Settings);
    });

    ev
}

fn show_collapsed(
    ui: &mut Ui<'_>,
    page: &mut Page,
    settings: &Settings,
    show_brand_header: bool,
) -> SidebarEvents {
    let mut ev = SidebarEvents::default();
    let t = ui.theme();
    let bg = t.background.mix(t.muted, 0.48);

    ui.column()
        .w(SIDEBAR_COLLAPSED_WIDTH)
        .h_fill()
        .bg(bg)
        .px(6)
        .py(8)
        .gap(6)
        .items_center()
        .children(|ui| {
            // Expand toggle & search trigger when OS native title bar is active
            if show_brand_header {
                ui.button(t!("app-sidebar-expand"))
                    .ghost()
                    .icon(IconName::Sidebar)
                    .icon_only()
                    .tooltip(t!("app-sidebar-expand"))
                    .action(Command::ToggleSidebar);

                ui.button(t!("app-search"))
                    .ghost()
                    .icon(IconName::Search)
                    .icon_only()
                    .tooltip(t!("app-search"))
                    .action(Command::FocusSearch);

                rail_divider(ui);
            }

            // Scrollable icon-only navigation rail
            ui.scroll()
                .w_fill()
                .h_fill()
                .gap(4)
                .items_center()
                .children(|ui| {
                    // Home
                    if rail_icon_button(ui, IconName::Home, t!("app-home"), *page == Page::Home) {
                        *page = Page::Home;
                    }

                    // Recent Tools dropdown button
                    if settings.show_recent {
                        let recent_resp = ui
                            .button(t!("app-recent"))
                            .ghost()
                            .icon(IconName::History)
                            .icon_only()
                            .tooltip(t!("app-recent"))
                            .response();
                        recent_dropdown(ui, &recent_resp, settings, &mut ev);
                    }

                    // Favorites
                    if !settings.favorites.is_empty() {
                        rail_divider(ui);
                        for &id in &settings.favorites {
                            let m = meta(id);
                            ui.key(("rail-fav", id), |ui| {
                                if rail_icon_button(
                                    ui,
                                    m.icon,
                                    i18n::msg(m.name_id),
                                    *page == Page::Tool(id),
                                ) {
                                    *page = Page::Tool(id);
                                }
                            });
                        }
                    }

                    // Categories (separated cleanly by subtle hairlines, no text labels)
                    for &cat in Category::ALL {
                        rail_divider(ui);
                        for item in tools_in(cat) {
                            let active =
                                *page == Page::Tool(item.id) && !settings.is_favorite(item.id);
                            ui.key(("rail-cat", item.id), |ui| {
                                if rail_icon_button(ui, item.icon, i18n::msg(item.name_id), active)
                                {
                                    *page = Page::Tool(item.id);
                                }
                            });
                        }
                    }
                });

            // Footer: Settings
            ui.separator();
            if rail_icon_button(
                ui,
                IconName::Settings,
                t!("app-settings"),
                *page == Page::Settings,
            ) {
                *page = Page::Settings;
            }
        });

    ev
}

/// Foldable category caption styled like `sidebar_label`; returns `true` when clicked.
fn category_header(ui: &mut Ui<'_>, cat: Category, collapsed: bool, holds_active: bool) -> bool {
    let t = ui.theme();
    let (_, resp) = ui
        .row()
        .w_fill()
        .px(8)
        .pt(10)
        .pb(4)
        .gap(6)
        .items_center()
        .children_with_response(|ui| {
            ui.text(i18n::msg(cat.label_id()))
                .text_sm()
                .muted()
                .font_bold()
                .w_fill()
                .truncate();
            if collapsed && holds_active {
                ui.row()
                    .size(6, 6)
                    .rounded_full()
                    .bg(t.accent)
                    .children(|_| {});
            }
            let chevron = if collapsed {
                IconName::ChevronRight
            } else {
                IconName::ChevronDown
            };
            ui.icon(chevron).size(12).text_color(t.muted_foreground);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}

/// Declares a sidebar item through `draw`; when `shadowed` the item is drawn against a copy of
/// the current page so it never highlights (the same tool is already highlighted elsewhere).
fn nav_item(
    ui: &mut Ui<'_>,
    page: &mut Page,
    value: Page,
    shadowed: bool,
    draw: impl FnOnce(&mut Ui<'_>, &mut Page),
) {
    if !shadowed {
        draw(ui, page);
        return;
    }
    let mut shadow = if *page == value {
        Page::Settings
    } else {
        *page
    };
    let before = shadow;
    draw(ui, &mut shadow);
    if shadow != before {
        *page = shadow;
    }
}

fn rail_divider(ui: &mut Ui<'_>) {
    ui.row().w(24).py(3).children(|ui| {
        ui.separator();
    });
}

fn rail_icon_button(
    ui: &mut Ui<'_>,
    icon: IconName,
    label: impl std::fmt::Display,
    active: bool,
) -> bool {
    let tip = label.to_string();
    let btn = ui
        .button(&tip)
        .icon(icon)
        .icon_only()
        .tooltip(&tip)
        .when(!active, |b| b.ghost());
    btn.clicked()
}

fn recent_expanded_trigger(ui: &mut Ui<'_>, count: usize) -> Response {
    let t = ui.theme();
    let hover_bg = t.muted;
    let (_, resp) = ui
        .container(Style::item(&t, 0.0))
        .items_center()
        .hover(|s| s.bg(hover_bg))
        .active(|s| s.bg(t.secondary))
        .children_with_response(|ui| {
            ui.icon(IconName::History)
                .size(t.font_size + 2.0)
                .text_color(t.muted_foreground);
            ui.text(t!("app-recent")).w_fill().truncate();
            if count > 0 {
                ui.text(format_args!("{count}")).text_sm().muted();
            }
            ui.icon(IconName::ChevronRight)
                .size(13)
                .text_color(t.muted_foreground);
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp
}

fn recent_dropdown(
    ui: &mut Ui<'_>,
    trigger: &Response,
    settings: &Settings,
    ev: &mut SidebarEvents,
) {
    ui.dropdown_menu(trigger)
        .side(Side::Right)
        .align(Align::Start)
        .children(|ui| {
            ui.menu_label(t!("app-recent"));
            if settings.recent.is_empty() {
                ui.menu_item(t!("app-recent-empty")).disabled(true);
            } else {
                for &id in &settings.recent {
                    let m = meta(id);
                    ui.key(("recent-menu", id), |ui| {
                        if ui
                            .menu_item(i18n::msg(m.name_id))
                            .icon(m.icon)
                            .description(i18n::msg(m.category.label_id()))
                            .clicked()
                        {
                            ev.open_recent = Some(id);
                        }
                    });
                }
                ui.menu_separator();
                if ui
                    .menu_item(t!("settings-clear-recent"))
                    .icon(IconName::Eraser)
                    .danger()
                    .clicked()
                {
                    ev.clear_recent = true;
                }
            }
        });
}
