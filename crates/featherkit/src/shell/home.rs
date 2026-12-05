//! Home dashboard: hero header, smart detection banner, favorites, recent tools, and catalog grid.

use cpui::{CursorIcon, IconName, Ui, t};

use crate::i18n;
use crate::registry::{Category, TOOLS, ToolId, meta, tools_in};
use crate::settings::Settings;
use crate::widgets::{block_title, tool_card};

/// Clipboard smart detection state rendered on the Home page.
#[derive(Debug, Default, Clone)]
pub struct DetectState {
    /// Clipboard text that produced `suggestions`.
    pub payload: String,
    /// Ordered candidate tools (at most 3 displayed).
    pub suggestions: Vec<ToolId>,
    /// Whether the user dismissed the banner for the current payload.
    pub dismissed: bool,
}

/// Interaction events produced by the Home page.
#[derive(Debug, Default)]
pub struct HomeEvents {
    pub open_tool: Option<ToolId>,
    pub open_with_payload: Option<(ToolId, String)>,
    pub check_clipboard: bool,
    pub open_search: bool,
    pub dismiss_detect: bool,
}

/// Draws the Home view inside a scrollable container.
pub fn show(ui: &mut Ui<'_>, settings: &Settings, detect: &DetectState) -> HomeEvents {
    let mut ev = HomeEvents::default();

    ui.scroll().fill().px(24).py(24).gap(24).children(|ui| {
        ui.row().w_fill().gap(10).items_center().children(|ui| {
            if search_trigger(ui) {
                ev.open_search = true;
            }
            if settings.smart_detect
                && ui
                    .button(t!("app-detect-clipboard"))
                    .outline()
                    .large()
                    .icon(IconName::Sparkle)
                    .clicked()
            {
                ev.check_clipboard = true;
            }
        });

        // Smart detection banner
        if settings.smart_detect && !detect.dismissed && !detect.suggestions.is_empty() {
            detect_banner(ui, detect, &mut ev);
        }

        // Favorites
        if !settings.favorites.is_empty() {
            ui.column().w_fill().gap(10).children(|ui| {
                block_title(ui, t!("app-favorites"));
                ui.grid(220).gap(12).items_stretch().children(|ui| {
                    for &id in &settings.favorites {
                        ui.key(("home-fav", id), |ui| {
                            if tool_card(ui, meta(id), false) {
                                ev.open_tool = Some(id);
                            }
                        });
                    }
                });
            });
        }

        // Recent
        if settings.show_recent && !settings.recent.is_empty() {
            ui.column().w_fill().gap(10).children(|ui| {
                block_title(ui, t!("app-recent"));
                ui.flow().gap(8).children(|ui| {
                    for &id in &settings.recent {
                        let m = meta(id);
                        ui.key(("home-recent", id), |ui| {
                            if ui
                                .button(i18n::msg(m.name_id))
                                .outline()
                                .small()
                                .icon(m.icon)
                                .clicked()
                            {
                                ev.open_tool = Some(id);
                            }
                        });
                    }
                });
            });
        }

        // All tools grouped by category
        for &cat in Category::ALL {
            ui.column().w_fill().gap(10).children(|ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    block_title(ui, i18n::msg(cat.label_id()));
                    ui.text(tools_in(cat).count()).text_sm().muted();
                });
                ui.grid(220).gap(12).items_stretch().children(|ui| {
                    for item in tools_in(cat) {
                        ui.key(("home-cat", item.id), |ui| {
                            if tool_card(ui, item, settings.is_favorite(item.id)) {
                                ev.open_tool = Some(item.id);
                            }
                        });
                    }
                });
            });
        }
    });

    ev
}

/// Large input-styled button that opens the quick search palette; returns `true` when clicked.
fn search_trigger(ui: &mut Ui<'_>) -> bool {
    let t = ui.theme();
    let (_, resp) = ui
        .row()
        .w_fill()
        .h(40)
        .px(14)
        .gap(10)
        .items_center()
        .bg_surface()
        .bordered()
        .rounded_lg()
        .hover(|s| s.border(1, t.border_strong))
        .active(|s| s.bg(t.muted))
        .children_with_response(|ui| {
            ui.icon(IconName::Search)
                .size(16)
                .text_color(t.muted_foreground);
            ui.text(t!("app-home-search", count = TOOLS.len()))
                .muted()
                .w_fill()
                .truncate();
            ui.kbd("Ctrl K");
        });
    if resp.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    resp.clicked()
}

fn detect_banner(ui: &mut Ui<'_>, detect: &DetectState, ev: &mut HomeEvents) {
    let t = ui.theme();
    let banner_bg = t.accent.mix(t.surface, 0.92);
    let banner_border = t.accent.mix(t.border, 0.6);
    let icon_bg = t.accent.mix(t.surface, 0.82);
    let first_name = i18n::msg(meta(detect.suggestions[0]).name_id).to_string();

    ui.row()
        .w_fill()
        .px(16)
        .py(12)
        .gap(14)
        .items_center()
        .bg(banner_bg)
        .border(1, banner_border)
        .rounded_lg()
        .children(|ui| {
            ui.row()
                .size(32, 32)
                .center()
                .bg(icon_bg)
                .rounded_md()
                .children(|ui| {
                    ui.icon(IconName::Sparkle).size(16).text_color(t.accent);
                });
            ui.text(t!("app-detect-banner", tool = first_name))
                .font_medium()
                .w_fill();
            ui.flow().gap(8).items_center().children(|ui| {
                for (idx, &id) in detect.suggestions.iter().take(3).enumerate() {
                    let m = meta(id);
                    let btn = ui
                        .button(i18n::msg(m.name_id))
                        .icon(m.icon)
                        .small()
                        .when(idx == 0, |b| b.primary())
                        .when(idx != 0, |b| b.outline());
                    if btn.clicked() {
                        ev.open_with_payload = Some((id, detect.payload.clone()));
                    }
                }
            });
            if ui
                .button(t!("app-detect-dismiss"))
                .ghost()
                .small()
                .icon(IconName::Close)
                .icon_only()
                .tooltip(t!("app-detect-dismiss"))
                .clicked()
            {
                ev.dismiss_detect = true;
            }
        });
}
