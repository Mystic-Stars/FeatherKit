//! Settings screen covering Appearance, Language, Behavior, Data, and About.

use cpui::{Appearance, IconName, Ui, t};
use featherkit_core::update::{GITHUB_RELEASES_URL, GITHUB_REPO_URL};

use crate::settings::{AppearancePref, Settings};
use crate::shell::{header, update_dialog, window_chrome};
use crate::theme;
use crate::updater::{DownloadPhase, UpdateManager, UpdateState};
use crate::widgets as w;

/// Events emitted by the Settings page.
#[derive(Debug, Clone, Copy, Default)]
pub struct SettingsEvents {
    /// Any setting value changed and should be saved.
    pub changed: bool,
    /// Window chrome preference changed (frameless <-> system title bar).
    pub chrome_changed: bool,
    /// User asked to view the first-start onboarding screen again.
    pub replay_welcome: bool,
    /// User clicked "Check Now" to query GitHub Releases.
    pub check_updates: bool,
    /// User clicked "View Update" or "View Progress" to open the update modal.
    pub open_update_dialog: bool,
    /// User clicked "Install & Restart" after an update finished downloading.
    pub apply_update: bool,
}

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

/// Draws the full Settings page and returns emitted interaction events.
pub fn show(ui: &mut Ui<'_>, settings: &mut Settings, updater: &UpdateManager) -> SettingsEvents {
    let mut ev = SettingsEvents::default();
    let mut retheme = false;

    ui.column().fill().children(|ui| {
        header::page_header(ui, IconName::Settings, "settings-title", "settings-desc");

        ui.scroll().fill().px(24).py(20).gap(20).children(|ui| {
            // 1. Appearance
            w::group_section(ui, t!("settings-sec-appearance"), |ui| {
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
                            ev.changed = true;
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Palette,
                    t!("settings-accent"),
                    Some(t!("settings-accent-desc")),
                    |ui| {
                        if w::accent_picker(ui, &mut settings.accent) {
                            retheme = true;
                            ev.changed = true;
                        }
                    },
                );

                if window_chrome::supports_frameless() {
                    w::option_row(
                        ui,
                        IconName::FloatingWindow,
                        t!("settings-window-frame"),
                        Some(t!("settings-window-frame-desc")),
                        |ui| {
                            let modes = [
                                (false, t!("settings-window-frameless")),
                                (true, t!("settings-window-system")),
                            ];
                            if ui.tabs(&mut settings.use_system_titlebar, &modes).changed() {
                                ev.chrome_changed = true;
                                ev.changed = true;
                            }
                        },
                    );
                }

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
                            ev.changed = true;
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
                            ev.changed = true;
                        }
                    },
                );
            });

            // 2. Language
            w::group_section(ui, t!("settings-sec-language"), |ui| {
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
                            ev.changed = true;
                        }
                    },
                );
            });

            // 3. Behavior
            w::group_section(ui, t!("settings-sec-behavior"), |ui| {
                w::option_row(
                    ui,
                    IconName::Sparkle,
                    t!("settings-smart-detect"),
                    Some(t!("settings-smart-detect-desc")),
                    |ui| {
                        if ui.switch(&mut settings.smart_detect, "").changed() {
                            ev.changed = true;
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
                                    ev.changed = true;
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
                            ev.changed = true;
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
                            ev.changed = true;
                        }
                    },
                );
            });

            // 4. Data
            w::group_section(ui, t!("settings-sec-data"), |ui| {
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
                            ev.changed = true;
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

            // 5. Software Updates (GitHub Releases)
            w::group_section(ui, t!("settings-sec-updates"), |ui| {
                let version = env!("CARGO_PKG_VERSION");
                let status_desc = match updater.state() {
                    UpdateState::Idle => {
                        t!("settings-update-desc-idle", version = version).to_string()
                    }
                    UpdateState::Checking { .. } => t!("settings-update-desc-checking").to_string(),
                    UpdateState::UpToDate { latest } => t!(
                        "settings-update-desc-uptodate",
                        version = latest.to_string()
                    )
                    .to_string(),
                    UpdateState::Available { release, .. } => t!(
                        "settings-update-desc-available",
                        version = release.tag_name.as_str()
                    )
                    .to_string(),
                    UpdateState::Downloading {
                        release, progress, ..
                    } => match progress.phase {
                        DownloadPhase::Downloading => t!(
                            "settings-update-desc-downloading",
                            version = release.tag_name.as_str()
                        )
                        .to_string(),
                        DownloadPhase::Verifying => t!(
                            "settings-update-desc-verifying",
                            version = release.tag_name.as_str()
                        )
                        .to_string(),
                    },
                    UpdateState::Ready { release, .. } => t!(
                        "settings-update-desc-ready",
                        version = release.tag_name.as_str()
                    )
                    .to_string(),
                    UpdateState::Error { error, .. } => update_dialog::format_update_error(error),
                };

                w::option_row(
                    ui,
                    IconName::Download,
                    t!("settings-update-title"),
                    Some(status_desc),
                    |ui| match updater.state() {
                        UpdateState::Available { .. } => {
                            if ui
                                .button(t!("settings-update-view"))
                                .primary()
                                .small()
                                .icon(IconName::Download)
                                .clicked()
                            {
                                ev.open_update_dialog = true;
                            }
                            if ui
                                .button(t!("settings-update-check"))
                                .ghost()
                                .small()
                                .icon(IconName::Refresh)
                                .icon_only()
                                .tooltip(t!("settings-update-check"))
                                .clicked()
                            {
                                ev.check_updates = true;
                            }
                        }
                        UpdateState::Downloading { .. } => {
                            if ui
                                .button(t!("settings-update-progress"))
                                .outline()
                                .small()
                                .loading(true)
                                .clicked()
                            {
                                ev.open_update_dialog = true;
                            }
                        }
                        UpdateState::Ready { .. } => {
                            if ui
                                .button(t!("settings-update-install"))
                                .primary()
                                .small()
                                .icon(IconName::Rocket)
                                .clicked()
                            {
                                ev.apply_update = true;
                            }
                        }
                        UpdateState::Error {
                            release: Some(_), ..
                        } => {
                            if ui
                                .button(t!("settings-update-view"))
                                .outline()
                                .small()
                                .icon(IconName::Download)
                                .clicked()
                            {
                                ev.open_update_dialog = true;
                            }
                            if ui
                                .button(t!("settings-update-check"))
                                .ghost()
                                .small()
                                .icon(IconName::Refresh)
                                .icon_only()
                                .tooltip(t!("settings-update-check"))
                                .clicked()
                            {
                                ev.check_updates = true;
                            }
                        }
                        _ => {
                            if ui
                                .button(t!("settings-update-check"))
                                .outline()
                                .small()
                                .icon(IconName::Refresh)
                                .loading(updater.is_checking())
                                .clicked()
                            {
                                ev.check_updates = true;
                            }
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Sync,
                    t!("settings-update-startup"),
                    Some(t!("settings-update-startup-desc")),
                    |ui| {
                        if ui
                            .switch(&mut settings.check_updates_on_startup, "")
                            .changed()
                        {
                            ev.changed = true;
                        }
                    },
                );
            });

            // 6. About
            w::group_section(ui, t!("settings-sec-about"), |ui| {
                let version = env!("CARGO_PKG_VERSION");
                let about_text = format!("FeatherKit v{version}");
                w::option_row(
                    ui,
                    IconName::Info,
                    t!("app-title"),
                    Some(t!("settings-about-version", version = version)),
                    |ui| {
                        if ui
                            .button(t!("settings-link-github"))
                            .link()
                            .small()
                            .icon_end(IconName::ExternalLink)
                            .clicked()
                        {
                            let _ = open::that(GITHUB_REPO_URL);
                        }
                        if ui
                            .button(t!("settings-link-releases"))
                            .link()
                            .small()
                            .icon_end(IconName::ExternalLink)
                            .clicked()
                        {
                            let _ = open::that(GITHUB_RELEASES_URL);
                        }
                        w::copy_button(ui, &about_text);
                    },
                );

                w::option_row(
                    ui,
                    IconName::Sparkle,
                    t!("settings-replay-welcome"),
                    Some(t!("settings-replay-welcome-desc")),
                    |ui| {
                        if ui
                            .button(t!("settings-replay-welcome-btn"))
                            .outline()
                            .small()
                            .icon(IconName::ArrowRight)
                            .clicked()
                        {
                            ev.replay_welcome = true;
                        }
                    },
                );

                w::option_row(
                    ui,
                    IconName::Heart,
                    t!("settings-about-thanks"),
                    None::<&str>,
                    |ui| {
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
                    },
                );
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
        ev.changed = true;
    }

    if retheme {
        let (light, dark) = theme::build_themes(settings);
        ui.set_themes(light, dark);
    }

    ev
}
