//! Minimalist, modern first-start onboarding experience built with native CPUI widgets.

use cpui::{Align, Appearance, IconName, Ui, t};

use crate::registry::TOOLS;
use crate::settings::{AppearancePref, Settings};
use crate::shell::settings_page::resolve_system_language;
use crate::shell::{brand_icon, titlebar, window_chrome};
use crate::theme;
use crate::widgets as w;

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
    let emblem_bg = t.accent.mix(t.background, 0.90);
    let emblem_border = t.accent.mix(t.border, 0.55);

    ui.scroll().fill().children(|ui| {
        ui.column()
            .w_fill()
            .min_h(min_canvas_h)
            .center()
            .px(24)
            .py(28)
            .children(|ui| {
                ui.column()
                    .w_fill()
                    .max_w(520)
                    .gap(24)
                    .items_center()
                    .children(|ui| {
                        // Hero identity: refined brand emblem + title + subtitle + value pills
                        ui.column().w_fill().gap(12).items_center().children(|ui| {
                            ui.row()
                                .size(72, 72)
                                .center()
                                .bg(emblem_bg)
                                .border(1, emblem_border)
                                .rounded(20)
                                .children(|ui| {
                                    if let Some(bmp) = brand_icon() {
                                        ui.image(bmp).size(46, 46);
                                    } else {
                                        ui.icon(IconName::Sparkle).size(32).text_color(t.accent);
                                    }
                                });

                            ui.column().w_fill().gap(6).items_center().children(|ui| {
                                ui.text(t!("app-welcome-title"))
                                    .text_size(26)
                                    .font_bold()
                                    .text_align(Align::Center);
                                ui.text(t!("app-welcome-desc"))
                                    .muted()
                                    .text_align(Align::Center);
                            });

                            ui.flow().gap(8).justify_center().children(|ui| {
                                ui.badge(t!("app-welcome-feat-fast")).icon(IconName::Zap);
                                ui.badge(t!("app-welcome-feat-offline"))
                                    .icon(IconName::ShieldCheck);
                                ui.badge(t!("app-welcome-feat-tools", count = TOOLS.len()))
                                    .icon(IconName::Modules);
                            });
                        });

                        // Unified preference card (live preview for every option)
                        ui.card().p(20).gap(14).children(|ui| {
                            // Language
                            preference_row(ui, IconName::Globe, t!("settings-language"), |ui| {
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
                            });

                            ui.separator();

                            // Appearance
                            preference_row(ui, IconName::Sun, t!("settings-theme"), |ui| {
                                let choices = [
                                    (AppearancePref::System, t!("settings-theme-system")),
                                    (AppearancePref::Light, t!("settings-theme-light")),
                                    (AppearancePref::Dark, t!("settings-theme-dark")),
                                ];
                                if ui.tabs(&mut settings.appearance, &choices).changed() {
                                    ui.set_appearance(Appearance::from(settings.appearance));
                                    retheme = true;
                                    ev.settings_changed = true;
                                }
                            });

                            ui.separator();

                            // Accent color
                            preference_row(ui, IconName::Palette, t!("settings-accent"), |ui| {
                                if w::accent_picker(ui, &mut settings.accent) {
                                    retheme = true;
                                    ev.settings_changed = true;
                                }
                            });

                            // Window chrome mode (frameless vs system frame)
                            if window_chrome::supports_frameless() {
                                ui.separator();
                                preference_row(
                                    ui,
                                    IconName::FloatingWindow,
                                    t!("settings-window-frame"),
                                    |ui| {
                                        let modes = [
                                            (false, t!("settings-window-frameless")),
                                            (true, t!("settings-window-system")),
                                        ];
                                        if ui
                                            .tabs(&mut settings.use_system_titlebar, &modes)
                                            .changed()
                                        {
                                            ev.chrome_changed = true;
                                            ev.settings_changed = true;
                                        }
                                    },
                                );
                            }
                        });

                        // Primary CTA + subtle shortcut hint
                        ui.column().w_fill().gap(10).items_center().children(|ui| {
                            if ui
                                .button(t!("app-welcome-start"))
                                .primary()
                                .large()
                                .w(220)
                                .icon_end(IconName::ArrowRight)
                                .clicked()
                            {
                                settings.welcome_shown = true;
                                ev.settings_changed = true;
                            }

                            ui.row().gap(6).items_center().children(|ui| {
                                ui.text(t!("app-welcome-tip")).text_sm().muted();
                                ui.kbd("Ctrl+K");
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

fn preference_row(
    ui: &mut Ui<'_>,
    icon: IconName,
    label: impl std::fmt::Display,
    control: impl FnOnce(&mut Ui<'_>),
) {
    let muted = ui.theme().muted_foreground;
    ui.row()
        .w_fill()
        .items_center()
        .justify_between()
        .gap(12)
        .children(|ui| {
            ui.row().gap(10).items_center().children(|ui| {
                ui.icon(icon).size(16).text_color(muted);
                ui.text(label).font_medium();
            });
            ui.row().gap(8).items_center().children(control);
        });
}
