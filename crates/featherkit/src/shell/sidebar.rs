//! Left navigation sidebar with search, favorites, recent tools, and category groups.

use std::sync::OnceLock;

use cpui::{Bitmap, IconName, Key, Ui, t};

use crate::app::Page;
use crate::i18n;
use crate::registry::{Category, ToolId, meta, search, tools_in};
use crate::settings::Settings;

const BRAND_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/window.png");

fn brand_icon() -> Option<&'static Bitmap> {
    static ICON: OnceLock<Option<Bitmap>> = OnceLock::new();
    ICON.get_or_init(|| Bitmap::from_png(BRAND_ICON_PNG).ok())
        .as_ref()
}

/// Draws the left navigation sidebar.
pub fn show(
    ui: &mut Ui<'_>,
    page: &mut Page,
    search_query: &mut String,
    focus_search: bool,
    settings: &Settings,
) {
    let t = ui.theme();
    let bg = t.background.mix(t.muted, 0.48);
    let accent_fg = t.accent_foreground;

    ui.column().fill().bg(bg).p(10).gap(10).children(|ui| {
        // Brand header
        ui.row()
            .w_fill()
            .px(6)
            .py(4)
            .gap(10)
            .items_center()
            .children(|ui| {
                if let Some(bmp) = brand_icon() {
                    ui.image(bmp).size(26, 26);
                } else {
                    ui.row()
                        .size(26, 26)
                        .center()
                        .bg(t.accent)
                        .rounded_md()
                        .children(|ui| {
                            ui.icon(IconName::Sparkle).size(15).text_color(accent_fg);
                        });
                }
                ui.text(t!("app-title")).font_semibold();
            });

        // Search box with shortcut hint
        let search_resp = ui.row().w_fill().gap(6).items_center().children(|ui| {
            let resp = ui
                .text_input(search_query)
                .icon(IconName::Search)
                .placeholder(t!("app-search"))
                .clearable()
                .small()
                .w_fill()
                .response();
            if search_query.is_empty() {
                ui.kbd("Ctrl+K");
            }
            resp
        });

        if focus_search {
            ui.focus(&search_resp);
        }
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

        // Scrollable navigation body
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

            // Favorites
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

            // Recent
            if settings.show_recent && !settings.recent.is_empty() {
                ui.sidebar_label(t!("app-recent"));
                for &id in &settings.recent {
                    let m = meta(id);
                    ui.key(("recent", id), |ui| {
                        ui.sidebar_item(page, Page::Tool(id), i18n::msg(m.name_id))
                            .icon(m.icon);
                    });
                }
            }

            // Categories
            for &cat in Category::ALL {
                ui.sidebar_label(i18n::msg(cat.label_id()));
                for item in tools_in(cat) {
                    ui.key(("cat", item.id), |ui| {
                        ui.sidebar_item(page, Page::Tool(item.id), i18n::msg(item.name_id))
                            .icon(item.icon);
                    });
                }
            }
        });

        // Footer: Settings
        ui.separator();
        ui.sidebar_item(page, Page::Settings, t!("app-settings"))
            .icon(IconName::Settings);
    });
}
