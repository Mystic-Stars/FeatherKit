//! Home dashboard: hero header, smart detection banner, favorites, recent tools, and catalog grid.

use cpui::{IconName, Ui, t};

use crate::i18n;
use crate::registry::{Category, ToolId, meta, tools_in};
use crate::settings::Settings;
use crate::widgets::tool_card;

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
    pub dismiss_detect: bool,
}

/// Draws the Home view inside a scrollable container.
pub fn show(ui: &mut Ui<'_>, settings: &Settings, detect: &DetectState) -> HomeEvents {
    let mut ev = HomeEvents::default();
    let t = ui.theme();

    ui.scroll().fill().px(24).py(22).gap(22).children(|ui| {
        // Hero row
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .gap(12)
            .children(|ui| {
                ui.column().gap(4).children(|ui| {
                    ui.title(t!("app-title"));
                    ui.text(t!("app-tagline")).muted();
                });
                if settings.smart_detect
                    && ui
                        .button(t!("app-detect-clipboard"))
                        .outline()
                        .icon(IconName::Sparkle)
                        .clicked()
                {
                    ev.check_clipboard = true;
                }
            });

        // Smart detection banner
        if settings.smart_detect && !detect.dismissed && !detect.suggestions.is_empty() {
            let banner_bg = t.accent.mix(t.background, 0.90);
            let banner_border = t.accent.mix(t.border, 0.55);
            let first_name = i18n::msg(meta(detect.suggestions[0]).name_id).to_string();

            ui.row()
                .w_fill()
                .p(14)
                .gap(12)
                .items_center()
                .bg(banner_bg)
                .border(1, banner_border)
                .rounded_lg()
                .children(|ui| {
                    ui.icon(IconName::Sparkle).size(18).text_color(t.accent);
                    ui.column().w_fill().gap(8).children(|ui| {
                        ui.text(t!("app-detect-banner", tool = first_name))
                            .font_medium();
                        ui.flow().gap(8).children(|ui| {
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

        // Favorites
        if !settings.favorites.is_empty() {
            ui.column().w_fill().gap(10).children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.icon(IconName::Star).size(16).text_color(t.accent);
                    ui.text(t!("app-favorites")).font_semibold();
                });
                ui.grid(220).gap(12).items_stretch().children(|ui| {
                    for &id in &settings.favorites {
                        let m = meta(id);
                        ui.key(("home-fav", id), |ui| {
                            if tool_card(ui, m, true) {
                                ev.open_tool = Some(id);
                            }
                        });
                    }
                });
            });
        }

        // Recent
        if settings.show_recent && !settings.recent.is_empty() {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.icon(IconName::History)
                        .size(16)
                        .text_color(t.muted_foreground);
                    ui.text(t!("app-recent")).font_semibold();
                });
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
                ui.text(i18n::msg(cat.label_id())).font_semibold();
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
