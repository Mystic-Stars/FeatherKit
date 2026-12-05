//! Minimalist, modern first-start onboarding experience built with native CPUI widgets.

use std::fmt::Display;

use cpui::{Align, Appearance, IconName, Ui, t};

use crate::registry::TOOLS;
use crate::settings::{AppearancePref, Settings};
use crate::shell::settings_page::resolve_system_language;
use crate::shell::{brand_icon, titlebar, window_chrome};
use crate::theme;
use crate::widgets as w;

/// Placeholder for option rows rendered without a description.
const NO_DESC: Option<&str> = None;

/// Events emitted by the onboarding welcome screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct WelcomeEvents {
    /// One or more preferences changed and should be saved.
    pub settings_changed: bool,
    /// User toggled the window chrome style (frameless <-> system).
    pub chrome_changed: bool,
}

/// Renders the centered, minimalist onboarding view.
pub fn show(ui: &mut Ui<'_>, settings: &mut Settings) -> WelcomeEvents {
    let mut ev = WelcomeEvents::default();
    let mut retheme = false;
    let t = ui.theme();
    let (_, win_h) = ui.window_size();
    let reserved = if !settings.use_system_titlebar && window_chrome::supports_frameless() {
        titlebar::TITLEBAR_HEIGHT
    } else {
        0.0
    };
    let min_canvas_h = (win_h - reserved).max(460.0);

    ui.scroll().fill().children(|ui| {
        ui.column()
            .w_fill()
            .min_h(min_canvas_h)
            .center()
            .px(24)
            .py(32)
            .children(|ui| {
                ui.column()
                    .w_fill()
                    .max_w(520)
                    .gap(28)
                    .items_center()
                    .children(|ui| {
                        // Identity: bare brand mark, title, one plain sentence
                        ui.column().w_fill().gap(14).items_center().children(|ui| {
                            if let Some(bmp) = brand_icon() {
                                ui.image(bmp).size(56, 56);
                            } else {
                                ui.icon(IconName::Leaf).size(40).text_color(t.accent);
                            }
                            ui.column().w_fill().gap(6).items_center().children(|ui| {
                                ui.text(t!("app-welcome-title"))
                                    .text_size(24)
                                    .font_semibold()
                                    .text_align(Align::Center);
                                ui.text(t!("app-welcome-desc", count = TOOLS.len()))
                                    .muted()
                                    .text_align(Align::Center);
                            });
                        });

                        // Preferences: same group/option_row layout as the Settings page
                        ui.column().w_fill().gap(8).children(|ui| {
                            preferences(ui, settings, &mut ev, &mut retheme);
                            ui.text(t!("app-welcome-note")).text_sm().muted();
                        });

                        // Primary action + shortcut legend
                        ui.column().w_fill().gap(14).items_center().children(|ui| {
                            if ui
                                .button(t!("app-welcome-start"))
                                .primary()
                                .large()
                                .w(200)
                                .clicked()
                            {
                                settings.welcome_shown = true;
                                ev.settings_changed = true;
                            }
                            ui.flow()
                                .gap_x(16)
                                .gap_y(6)
                                .justify_center()
                                .items_center()
                                .children(|ui| {
                                    shortcut(ui, t!("app-search-dialog-title"), "Ctrl+K");
                                    shortcut(ui, t!("app-settings"), "Ctrl+,");
                                });
                        });
                    });
            });
    });

    if retheme {
        let (light, dark) = theme::build_themes(settings);
        ui.set_themes(light, dark);
    }

    ev
}

fn preferences(
    ui: &mut Ui<'_>,
    settings: &mut Settings,
    ev: &mut WelcomeEvents,
    retheme: &mut bool,
) {
    w::group(ui, |ui| {
        w::option_row(
            ui,
            IconName::Globe,
            t!("settings-language"),
            NO_DESC,
            |ui| {
                let mut choice: u8 = match settings.language.as_deref() {
                    Some("en-US") => 1,
                    Some("zh-CN") => 2,
                    _ => 0,
                };
                let options = [
                    (0u8, t!("settings-language-system").to_string()),
                    (1u8, "English".to_owned()),
                    (2u8, "简体中文".to_owned()),
                ];
                if ui.select(&mut choice, &options).w(168).changed() {
                    match choice {
                        1 => {
                            settings.language = Some("en-US".to_owned());
                            ui.set_language("en-US");
                        }
                        2 => {
                            settings.language = Some("zh-CN".to_owned());
                            ui.set_language("zh-CN");
                        }
                        _ => {
                            settings.language = None;
                            ui.set_language(resolve_system_language());
                        }
                    }
                    ui.set_title(t!("app-title"));
                    ev.settings_changed = true;
                }
            },
        );

        w::option_row(ui, IconName::Sun, t!("settings-theme"), NO_DESC, |ui| {
            let choices = [
                (AppearancePref::System, t!("settings-theme-system")),
                (AppearancePref::Light, t!("settings-theme-light")),
                (AppearancePref::Dark, t!("settings-theme-dark")),
            ];
            if ui.tabs(&mut settings.appearance, &choices).changed() {
                ui.set_appearance(Appearance::from(settings.appearance));
                *retheme = true;
                ev.settings_changed = true;
            }
        });

        w::option_row(
            ui,
            IconName::Palette,
            t!("settings-accent"),
            NO_DESC,
            |ui| {
                if w::accent_picker(ui, &mut settings.accent) {
                    *retheme = true;
                    ev.settings_changed = true;
                }
            },
        );

        if window_chrome::supports_frameless() {
            w::option_row(
                ui,
                IconName::FloatingWindow,
                t!("settings-window-frame"),
                NO_DESC,
                |ui| {
                    let modes = [
                        (false, t!("settings-window-frameless")),
                        (true, t!("settings-window-system")),
                    ];
                    if ui.tabs(&mut settings.use_system_titlebar, &modes).changed() {
                        ev.chrome_changed = true;
                        ev.settings_changed = true;
                    }
                },
            );
        }
    });
}

/// Renders a `label + key chord` pair for the shortcut legend.
fn shortcut(ui: &mut Ui<'_>, label: impl Display, keys: &str) {
    ui.row().gap(6).items_center().children(|ui| {
        ui.text(label).text_sm().muted();
        ui.kbd(keys);
    });
}
