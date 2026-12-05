//! Modal dialogs: Quick Search command palette (Ctrl+K).

use cpui::{CursorIcon, IconName, Key, Ui, t};

use crate::i18n;
use crate::registry::{ToolId, meta, search};

/// Dialog key for the Quick Search palette.
pub const QUICK_SEARCH_DIALOG: (&str, &str) = ("app", "quick-search");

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
                let active_bg = t.accent.mix(t.surface, 0.86);
                let hover_bg = t.muted;
                let row_h = 52.0f32;
                let h = (results.len() as f32 * row_h + 4.0).clamp(120.0, 324.0);

                ui.list(results.len())
                    .row_height(row_h)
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
                            .h(row_h)
                            .px(12)
                            .gap(10)
                            .items_center()
                            .bg(bg)
                            .hover(|s| s.bg(hover_bg))
                            .children_with_response(|ui| {
                                ui.icon(m.icon).size(17).text_color(if selected {
                                    t.accent
                                } else {
                                    t.muted_foreground
                                });
                                ui.column().w_fill().gap(1).children(|ui| {
                                    ui.text(i18n::msg(m.name_id)).font_medium().truncate();
                                    ui.text(i18n::msg(m.desc_id)).text_sm().muted().truncate();
                                });
                                ui.badge(i18n::msg(m.category.label_id()));
                            });
                        if resp.hovered() {
                            ui.set_cursor(CursorIcon::Pointer);
                        }
                        if resp.clicked() {
                            chosen = Some(id);
                        }
                    });
            }

            // Keyboard shortcut legend footer
            ui.row()
                .w_fill()
                .pt(4)
                .gap(12)
                .items_center()
                .children(|ui| {
                    ui.row().gap(4).items_center().children(|ui| {
                        ui.kbd("↑↓");
                        ui.text(t!("app-search-hint-nav")).text_sm().muted();
                    });
                    ui.row().gap(4).items_center().children(|ui| {
                        ui.kbd("Enter");
                        ui.text(t!("app-search-hint-open")).text_sm().muted();
                    });
                    ui.row().gap(4).items_center().children(|ui| {
                        ui.kbd("Esc");
                        ui.text(t!("app-search-hint-close")).text_sm().muted();
                    });
                });
        });

    if chosen.is_some() {
        ui.close_dialog(QUICK_SEARCH_DIALOG);
    }
    chosen
}
