//! Modal dialogs: Quick Search command palette (Ctrl+K).

use cpui::{CursorIcon, IconName, Key, Ui, t};

use crate::i18n;
use crate::registry::{TOOLS, ToolId, meta, search};
use crate::settings::Settings;

/// Dialog key for the Quick Search palette.
pub const QUICK_SEARCH_DIALOG: (&str, &str) = ("app", "quick-search");

/// Result rows visible at once; the list scrolls beyond this without cutting a row in half.
const VISIBLE_ROWS: usize = 6;

/// Why a row is listed: shown on the right of each result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Recent,
    Favorite,
    Catalog,
}

/// Result order for an empty query: recent tools, then favorites, then the rest of the catalog.
fn empty_query_order(recent: &[ToolId], favorites: &[ToolId]) -> Vec<(ToolId, Origin)> {
    let mut out: Vec<(ToolId, Origin)> = Vec::with_capacity(TOOLS.len());
    let tagged = recent
        .iter()
        .map(|&id| (id, Origin::Recent))
        .chain(favorites.iter().map(|&id| (id, Origin::Favorite)))
        .chain(TOOLS.iter().map(|m| (m.id, Origin::Catalog)));
    for (id, origin) in tagged {
        if !out.iter().any(|&(seen, _)| seen == id) {
            out.push((id, origin));
        }
    }
    out
}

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
pub fn quick_search_dialog(
    ui: &mut Ui<'_>,
    state: &mut QuickSearchState,
    settings: &Settings,
) -> Option<ToolId> {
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

            let results: Vec<(ToolId, Origin)> = if state.query.trim().is_empty() {
                let recent = if settings.show_recent {
                    settings.recent.as_slice()
                } else {
                    &[]
                };
                empty_query_order(recent, &settings.favorites)
            } else {
                search(&state.query)
                    .into_iter()
                    .map(|id| (id, Origin::Catalog))
                    .collect()
            };
            if !results.is_empty() {
                if ui.key_pressed(Key::Down) {
                    state.selected = (state.selected + 1) % results.len();
                } else if ui.key_pressed(Key::Up) {
                    state.selected = (state.selected + results.len() - 1) % results.len();
                }
                state.selected = state.selected.min(results.len() - 1);

                if input_resp.submitted() || ui.key_pressed(Key::Enter) {
                    chosen = Some(results[state.selected].0);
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
                let active_bg = t.muted;
                let hover_bg = t.surface.mix(t.muted, 0.5);
                let row_h = 52.0f32;
                let h = results.len().min(VISIBLE_ROWS) as f32 * row_h;

                ui.list(results.len())
                    .row_height(row_h)
                    .h(h)
                    .rounded_md()
                    .show(|ui, i| {
                        let (id, origin) = results[i];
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
                            .rounded_md()
                            .hover(|s| s.bg(if selected { active_bg } else { hover_bg }))
                            .children_with_response(|ui| {
                                ui.icon(m.icon).size(17).text_color(if selected {
                                    t.foreground
                                } else {
                                    t.muted_foreground
                                });
                                ui.column().w_fill().gap(1).children(|ui| {
                                    ui.text(i18n::msg(m.name_id)).font_medium().truncate();
                                    ui.text(i18n::msg(m.desc_id)).text_sm().muted().truncate();
                                });
                                let tag = match origin {
                                    Origin::Recent => t!("app-recent"),
                                    Origin::Favorite => t!("app-favorites"),
                                    Origin::Catalog => i18n::msg(m.category.label_id()),
                                };
                                ui.text(tag).text_sm().muted();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_lists_recent_then_favorites_then_catalog_once() {
        let recent = [ToolId::Regex, ToolId::Jwt];
        let favorites = [ToolId::Jwt, ToolId::Color];
        let order = empty_query_order(&recent, &favorites);
        assert_eq!(order.len(), TOOLS.len());
        assert_eq!(
            &order[..3],
            &[
                (ToolId::Regex, Origin::Recent),
                (ToolId::Jwt, Origin::Recent),
                (ToolId::Color, Origin::Favorite),
            ]
        );
        assert!(order[3..].iter().all(|&(_, o)| o == Origin::Catalog));
    }

    #[test]
    fn empty_query_without_history_is_catalog_order() {
        let order = empty_query_order(&[], &[]);
        assert!(
            order
                .iter()
                .map(|&(id, _)| id)
                .eq(TOOLS.iter().map(|m| m.id))
        );
    }
}
