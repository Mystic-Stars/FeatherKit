//! Settings screen covering Appearance, Language, Behavior, Data, and About.

use cpui::{Appearance, IconName, Ui, t};

use crate::settings::{AppearancePref, Settings};
use crate::shell::header;
use crate::theme::{self, AccentPreset};
use crate::widgets as w;

/// Resolves the system's preferred supported language tag (`zh-CN` or `en-US`).
pub fn resolve_system_language() -> &'static str {
    for tag in cpui::preferred_languages() {
        let lower = tag.to_ascii_lowercase();
        if lower.starts_with("zh") {
            return "zh-CN";
        }
        if lower.starts_with("en") {
            return "en-US";
        }
    }
    "en-US"
}

/// Draws the full Settings page. Returns `true` if `settings` was modified.
pub fn show(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let mut dirty = false;
    let mut retheme = false;

    ui.column().fill().children(|ui| {
        header::page_header(ui, IconName::Settings, "settings-title", "settings-desc");

        ui.scroll().fill().px(24).py(20).gap(20).children(|ui| {
            // 1. Appearance
            w::section(ui, t!("settings-sec-appearance"), |ui| {
                w::option_row(
                    ui,
                    IconName::Sun,
                    t!("settings-theme"),
                    Some(t!("settings-theme-desc")),
                    |ui| {
                        let choices = [
                            (AppearancePref::System, t!("settings-theme-system")),
                            (AppearancePref::Light, t!("settings-theme-light")),
                            (AppearancePref::Dark, t!("settings-theme-dark")),
                        ];
                        if ui.tabs(&mut settings.appearance, &choices).changed() {
                            ui.set_appearance(Appearance::from(settings.appearance));
                            dirty = true;
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Palette,
                    t!("settings-accent"),
                    Some(t!("settings-accent-desc")),
                    |ui| {
                        let fg = ui.theme().foreground;
                        ui.row().gap(8).items_center().children(|ui| {
                            for &preset in AccentPreset::ALL {
                                let selected = settings.accent == preset;
                                let (_, resp) = ui
                                    .row()
                                    .size(24, 24)
                                    .rounded_full()
                                    .bg(preset.color())
                                    .when(selected, |s| s.ring(2, fg))
                                    .hover(|s| s.opacity(0.85))
                                    .children_with_response(|_| {});
                                ui.tooltip(&resp, preset.label());
                                if resp.clicked() && !selected {
                                    settings.accent = preset;
                                    retheme = true;
                                    dirty = true;
                                }
                            }
                        });
                    },
                );

                let font_size_display = settings.font_size.round() as u32;
                w::option_row(
                    ui,
                    IconName::Font,
                    t!("settings-font-size"),
                    Some(t!("settings-font-size-desc", size = font_size_display)),
                    |ui| {
                        if ui
                            .slider(&mut settings.font_size, 12.0..=18.0)
                            .step(1.0)
                            .w(150)
                            .changed()
                        {
                            retheme = true;
                            dirty = true;
                        }
                        ui.text(format_args!("{:.0} px", settings.font_size))
                            .text_sm()
                            .muted()
                            .w(42);
                    },
                );

                w::option_row(
                    ui,
                    IconName::Shrink,
                    t!("settings-compact"),
                    Some(t!("settings-compact-desc")),
                    |ui| {
                        if ui.switch(&mut settings.compact, "").changed() {
                            retheme = true;
                            dirty = true;
                        }
                    },
                );
            });

            // 2. Language
            w::section(ui, t!("settings-sec-language"), |ui| {
                w::option_row(
                    ui,
                    IconName::Globe,
                    t!("settings-language"),
                    Some(t!("settings-language-desc")),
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
                        if ui.select(&mut choice, &options).w(160).changed() {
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
                            dirty = true;
                        }
                    },
                );
            });

            // 3. Behavior
            w::section(ui, t!("settings-sec-behavior"), |ui| {
                w::option_row(
                    ui,
                    IconName::Sparkle,
                    t!("settings-smart-detect"),
                    Some(t!("settings-smart-detect-desc")),
                    |ui| {
                        if ui.switch(&mut settings.smart_detect, "").changed() {
                            dirty = true;
                        }
                    },
                );

                ui.column()
                    .w_fill()
                    .disabled(!settings.smart_detect)
                    .children(|ui| {
                        w::option_row(
                            ui,
                            IconName::Clipboard,
                            t!("settings-detect-startup"),
                            Some(t!("settings-detect-startup-desc")),
                            |ui| {
                                if ui.switch(&mut settings.detect_on_startup, "").changed() {
                                    dirty = true;
                                }
                            },
                        );
                    });

                w::option_row(
                    ui,
                    IconName::History,
                    t!("settings-show-recent"),
                    Some(t!("settings-show-recent-desc")),
                    |ui| {
                        if ui.switch(&mut settings.show_recent, "").changed() {
                            dirty = true;
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Pin,
                    t!("settings-always-on-top"),
                    Some(t!("settings-always-on-top-desc")),
                    |ui| {
                        if ui.switch(&mut settings.always_on_top, "").changed() {
                            ui.set_always_on_top(settings.always_on_top);
                            dirty = true;
                        }
                    },
                );
            });

            // 4. Data
            w::section(ui, t!("settings-sec-data"), |ui| {
                w::option_row(
                    ui,
                    IconName::Eraser,
                    t!("settings-clear-recent"),
                    Some(t!("settings-clear-recent-desc")),
                    |ui| {
                        if ui
                            .button(t!("common-clear"))
                            .outline()
                            .small()
                            .disabled(settings.recent.is_empty())
                            .clicked()
                        {
                            settings.recent.clear();
                            ui.toast(t!("settings-clear-recent-done")).success();
                            dirty = true;
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Trash,
                    t!("settings-clear-favorites"),
                    Some(t!("settings-clear-favorites-desc")),
                    |ui| {
                        if ui
                            .button(t!("common-clear"))
                            .danger()
                            .small()
                            .disabled(settings.favorites.is_empty())
                            .clicked()
                        {
                            ui.open_dialog(("settings", "clear-favorites"));
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::FolderOpen,
                    t!("settings-open-config"),
                    Some(t!("settings-open-config-desc")),
                    |ui| {
                        if ui
                            .button(t!("settings-open-folder"))
                            .outline()
                            .small()
                            .icon(IconName::FolderOpen)
                            .clicked()
                            && let Some(dir) = Settings::config_dir()
                        {
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = open::that(dir);
                        }
                    },
                );
            });

            // 5. About
            w::section(ui, t!("settings-sec-about"), |ui| {
                let version = env!("CARGO_PKG_VERSION");
                let about_text = format!("FeatherKit v{version}");
                w::option_row(
                    ui,
                    IconName::Info,
                    t!("app-title"),
                    Some(t!("settings-about-version", version = version)),
                    |ui| {
                        w::copy_button(ui, &about_text);
                    },
                );

                ui.column()
                    .w_fill()
                    .p(14)
                    .gap(8)
                    .bg_surface()
                    .bordered()
                    .rounded_lg()
                    .children(|ui| {
                        ui.text(t!("settings-about-thanks")).text_sm().muted();
                        ui.flow().gap(8).children(|ui| {
                            if ui
                                .button(t!("settings-link-cpui"))
                                .link()
                                .small()
                                .icon_end(IconName::ExternalLink)
                                .clicked()
                            {
                                let _ = open::that("https://cpui.io");
                            }
                            if ui
                                .button(t!("settings-link-devtoys"))
                                .link()
                                .small()
                                .icon_end(IconName::ExternalLink)
                                .clicked()
                            {
                                let _ = open::that("https://devtoys.app");
                            }
                        });
                    });
            });
        });
    });

    let confirmed = ui
        .alert_dialog(
            ("settings", "clear-favorites"),
            t!("settings-clear-favorites-confirm"),
        )
        .description(t!("settings-clear-favorites-confirm-desc"))
        .confirm(t!("common-clear"))
        .danger()
        .confirmed();
    if confirmed {
        settings.favorites.clear();
        ui.toast(t!("settings-clear-favorites-done")).success();
        dirty = true;
    }

    if retheme {
        let (light, dark) = theme::build_themes(settings);
        ui.set_themes(light, dark);
    }

    dirty
}
