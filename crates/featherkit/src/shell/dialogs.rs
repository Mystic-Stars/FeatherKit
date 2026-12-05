//! Modal dialogs: Quick Search command palette (Ctrl+K) and First-Start Welcome dialog.

use cpui::{Appearance, IconName, Key, Ui, t};

use crate::i18n;
use crate::registry::{ToolId, meta, search};
use crate::settings::{AppearancePref, Settings};
use crate::shell::settings_page::resolve_system_language;
use crate::theme;

/// Dialog key for the Quick Search palette.
pub const QUICK_SEARCH_DIALOG: (&str, &str) = ("app", "quick-search");
/// Dialog key for the First-Start Welcome modal.
pub const WELCOME_DIALOG: (&str, &str) = ("app", "welcome");

/// State for the Ctrl+K quick search dialog.
#[derive(Default)]
pub struct QuickSearchState {
    pub query: String,
    pub selected: usize,
}

impl QuickSearchState {
    /// Resets query and selection when opening the palette.
    pub fn reset(&mut self) {
        self.query.clear();
        self.selected = 0;
    }
}

/// Renders the Ctrl+K Quick Search modal dialog; returns `Some(ToolId)` when the user selects a tool.
pub fn quick_search_dialog(ui: &mut Ui<'_>, state: &mut QuickSearchState) -> Option<ToolId> {
    let mut chosen: Option<ToolId> = None;

    ui.dialog(QUICK_SEARCH_DIALOG)
        .title(t!("app-search-dialog-title"))
        .children(|ui| {
            let input_resp = ui
                .text_input(&mut state.query)
                .icon(IconName::Search)
                .placeholder(t!("app-search"))
                .clearable()
                .autofocus()
                .w_fill()
                .response();

            if input_resp.changed() {
                state.selected = 0;
            }

            let results = search(&state.query);
            if !results.is_empty() {
                if ui.key_pressed(Key::Down) {
                    state.selected = (state.selected + 1) % results.len();
                } else if ui.key_pressed(Key::Up) {
                    state.selected = (state.selected + results.len() - 1) % results.len();
                }
                state.selected = state.selected.min(results.len() - 1);

                if input_resp.submitted() || ui.key_pressed(Key::Enter) {
                    chosen = Some(results[state.selected]);
                }
            }

            if results.is_empty() {
                ui.column().w_fill().py(24).center().children(|ui| {
                    ui.empty(t!("app-search-empty"))
                        .icon(IconName::Search)
                        .description(t!("app-search-empty-desc"));
                });
            } else {
                let t = ui.theme();
                let active_bg = t.accent.mix(t.surface, 0.85);
                let hover_bg = t.muted;
                let h = (results.len() as f32 * 40.0 + 4.0).clamp(120.0, 320.0);

                ui.list(results.len())
                    .row_height(40)
                    .h(h)
                    .bordered()
                    .rounded_md()
                    .show(|ui, i| {
                        let id = results[i];
                        let m = meta(id);
                        let selected = i == state.selected;
                        let bg = if selected { active_bg } else { t.surface };
                        let (_, resp) = ui
                            .row()
                            .w_fill()
                            .h(40)
                            .px(12)
                            .gap(10)
                            .items_center()
                            .bg(bg)
                            .hover(|s| s.bg(hover_bg))
                            .children_with_response(|ui| {
                                ui.icon(m.icon).size(16).text_color(if selected {
                                    t.accent
                                } else {
                                    t.muted_foreground
                                });
                                ui.text(i18n::msg(m.name_id))
                                    .font_medium()
                                    .w_fill()
                                    .truncate();
                                ui.badge(i18n::msg(m.category.label_id()));
                            });
                        if resp.clicked() {
                            chosen = Some(id);
                        }
                    });
            }
        });

    if chosen.is_some() {
        ui.close_dialog(QUICK_SEARCH_DIALOG);
    }
    chosen
}

/// Renders the First-Start Welcome modal; returns `true` if settings were modified.
pub fn welcome_dialog(ui: &mut Ui<'_>, settings: &mut Settings) -> bool {
    let mut dirty = false;

    ui.dialog(WELCOME_DIALOG)
        .title(t!("app-welcome-title"))
        .children(|ui| {
            let t = ui.theme();
            ui.column().w_fill().gap(16).children(|ui| {
                ui.row().w_fill().gap(12).items_center().children(|ui| {
                    ui.row()
                        .size(44, 44)
                        .center()
                        .bg(t.accent)
                        .rounded_lg()
                        .children(|ui| {
                            ui.icon(IconName::Sparkle)
                                .size(22)
                                .text_color(t.accent_foreground);
                        });
                    ui.column().w_fill().gap(2).children(|ui| {
                        ui.heading(t!("app-title"));
                        ui.text(t!("app-tagline")).text_sm().muted();
                    });
                });

                ui.text(t!("app-welcome-desc")).muted();

                // Quick language selector
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .gap(12)
                    .children(|ui| {
                        ui.text(t!("settings-language")).font_medium();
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
                            dirty = true;
                        }
                    });

                // Quick theme selector
                ui.row()
                    .w_fill()
                    .items_center()
                    .justify_between()
                    .gap(12)
                    .children(|ui| {
                        ui.text(t!("settings-theme")).font_medium();
                        let choices = [
                            (AppearancePref::System, t!("settings-theme-system")),
                            (AppearancePref::Light, t!("settings-theme-light")),
                            (AppearancePref::Dark, t!("settings-theme-dark")),
                        ];
                        if ui.tabs(&mut settings.appearance, &choices).changed() {
                            ui.set_appearance(Appearance::from(settings.appearance));
                            let (l, d) = theme::build_themes(settings);
                            ui.set_themes(l, d);
                            dirty = true;
                        }
                    });

                ui.row().w_fill().justify_end().children(|ui| {
                    if ui
                        .button(t!("app-welcome-start"))
                        .primary()
                        .icon(IconName::Check)
                        .clicked()
                    {
                        settings.welcome_shown = true;
                        dirty = true;
                        ui.close_dialog(WELCOME_DIALOG);
                    }
                });
            });
        });

    // If user dismissed with Escape or scrim click, still mark welcome as shown
    if !settings.welcome_shown && !ui.is_dialog_open(WELCOME_DIALOG) {
        settings.welcome_shown = true;
        dirty = true;
    }

    dirty
}
