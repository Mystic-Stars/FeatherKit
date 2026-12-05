//! Home dashboard: clipboard detection strip, favorites, recent tools, and catalog grid.

use std::fmt::Display;

use cpui::{IconName, Ui, t};

use crate::i18n;
use crate::registry::{Category, ToolId, meta, tools_in};
use crate::settings::Settings;
use crate::widgets::{block_title, tool_card};

/// Maximum characters kept for the one-line clipboard preview.
const PREVIEW_CHARS: usize = 160;

/// Below this content width the detection strip only offers the best match.
const DETECT_COMPACT_WIDTH: f32 = 640.0;

/// Clipboard smart detection state rendered on the Home page.
#[derive(Debug, Default, Clone)]
pub struct DetectState {
    /// Clipboard text that produced `suggestions`.
    pub payload: String,
    /// One-line, whitespace-collapsed excerpt of `payload` for display.
    pub preview: String,
    /// Character count of the trimmed payload.
    pub chars: usize,
    /// Ordered candidate tools (at most 3 displayed).
    pub suggestions: Vec<ToolId>,
    /// Whether the user dismissed the banner for the current payload.
    pub dismissed: bool,
}

impl DetectState {
    /// Builds the state for a detected `payload` and its candidate tools.
    pub fn new(payload: &str, suggestions: Vec<ToolId>) -> Self {
        let trimmed = payload.trim();
        let mut preview = String::new();
        let mut len = 0;
        let mut truncated = false;
        for word in trimmed.split_whitespace() {
            let word_len = word.chars().count();
            if len + word_len > PREVIEW_CHARS {
                truncated = true;
                break;
            }
            if len > 0 {
                preview.push(' ');
                len += 1;
            }
            preview.push_str(word);
            len += word_len;
        }
        if preview.is_empty() && !trimmed.is_empty() {
            preview = trimmed.chars().take(PREVIEW_CHARS).collect();
        }
        if truncated {
            preview.push('…');
        }
        Self {
            payload: payload.to_owned(),
            preview,
            chars: trimmed.chars().count(),
            suggestions,
            dismissed: false,
        }
    }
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

    ui.scroll().fill().px(24).py(24).gap(28).children(|ui| {
        ui.column().w_fill().gap(12).children(|ui| {
            if settings.smart_detect {
                if !detect.dismissed && !detect.suggestions.is_empty() {
                    detect_strip(ui, detect, &mut ev);
                } else if clipboard_idle(ui) {
                    ev.check_clipboard = true;
                }
            }

            if settings.show_recent && !settings.recent.is_empty() {
                recent_row(ui, &settings.recent, &mut ev);
            }
        });

        // Favorites
        if !settings.favorites.is_empty() {
            section(ui, t!("app-favorites"), None, |ui| {
                ui.grid(240).gap(12).items_stretch().children(|ui| {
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

        // All tools grouped by category
        for &cat in Category::ALL {
            let count = tools_in(cat).count();
            section(ui, i18n::msg(cat.label_id()), Some(count), |ui| {
                ui.grid(240).gap(12).items_stretch().children(|ui| {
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

/// Renders a home block: caption (with optional item count) above `body`.
fn section(
    ui: &mut Ui<'_>,
    title: impl Display,
    count: Option<usize>,
    body: impl FnOnce(&mut Ui<'_>),
) {
    let t = ui.theme();
    let count_fg = t.muted_foreground.mix(t.background, 0.35);
    ui.column().w_fill().gap(10).children(|ui| {
        ui.row().w_fill().gap(6).items_center().children(|ui| {
            block_title(ui, title);
            if let Some(n) = count {
                ui.text(n).text_sm().text_color(count_fg);
            }
        });
        body(ui);
    });
}

/// Compact "jump back in" row: caption followed by recently used tools.
fn recent_row(ui: &mut Ui<'_>, recent: &[ToolId], ev: &mut HomeEvents) {
    let muted = ui.theme().muted_foreground;
    ui.flow().w_fill().gap(6).items_center().children(|ui| {
        ui.row().gap(6).pr(4).items_center().children(|ui| {
            ui.icon(IconName::History).size(14).text_color(muted);
            ui.text(t!("app-recent")).text_sm().muted();
        });
        for &id in recent {
            let m = meta(id);
            ui.key(("home-recent", id), |ui| {
                if ui
                    .button(i18n::msg(m.name_id))
                    .ghost()
                    .small()
                    .icon(m.icon)
                    .clicked()
                {
                    ev.open_tool = Some(id);
                }
            });
        }
    });
}

/// Idle clipboard strip (same footprint as [`detect_strip`]); returns `true` when "Check" is clicked.
fn clipboard_idle(ui: &mut Ui<'_>) -> bool {
    let mut clicked = false;
    clipboard_frame(ui, |ui| {
        ui.column().w_fill().gap(2).children(|ui| {
            ui.text(t!("app-clipboard")).text_sm().muted().truncate();
            ui.text(t!("app-detect-idle")).text_sm().truncate();
        });
        clicked = ui
            .button(t!("app-detect-clipboard"))
            .outline()
            .small()
            .icon(IconName::ClipboardCheck)
            .clicked();
    });
    clicked
}

/// Shared surface for both clipboard strip states: icon tile on the left, `body` after it.
fn clipboard_frame(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    let t = ui.theme();
    ui.row()
        .w_fill()
        .min_h(56)
        .pl(12)
        .pr(8)
        .py(10)
        .gap(12)
        .items_center()
        .bg_surface()
        .bordered()
        .rounded_lg()
        .children(|ui| {
            ui.row()
                .size(34, 34)
                .center()
                .bg(t.muted)
                .rounded_md()
                .children(|ui| {
                    ui.icon(IconName::Clipboard)
                        .size(16)
                        .text_color(t.muted_foreground);
                });
            body(ui);
        });
}

/// Neutral strip showing what was found on the clipboard and the tools that can open it.
fn detect_strip(ui: &mut Ui<'_>, detect: &DetectState, ev: &mut HomeEvents) {
    let shown = if ui.available_width() < DETECT_COMPACT_WIDTH {
        1
    } else {
        3
    };

    clipboard_frame(ui, |ui| {
        ui.column().w_fill().gap(2).children(|ui| {
            ui.text(t!("app-detect-source", count = detect.chars))
                .text_sm()
                .muted()
                .truncate();
            ui.text(&detect.preview)
                .mono()
                .text_sm()
                .w_fill()
                .truncate();
        });
        ui.row().gap(4).items_center().children(|ui| {
            for (idx, &id) in detect.suggestions.iter().take(shown).enumerate() {
                let m = meta(id);
                let name = i18n::msg(m.name_id).to_string();
                let clicked = if idx == 0 {
                    ui.button(t!("app-detect-open", tool = name))
                        .primary()
                        .small()
                        .icon(m.icon)
                        .clicked()
                } else {
                    ui.button(name).ghost().small().icon(m.icon).clicked()
                };
                if clicked {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_collapses_whitespace_and_counts_chars() {
        let s = DetectState::new(
            "  {\n  \"a\": 1,\n  \"b\": 2\n}\n",
            vec![ToolId::JsonFormatter],
        );
        assert_eq!(s.preview, "{ \"a\": 1, \"b\": 2 }");
        assert_eq!(s.chars, "{\n  \"a\": 1,\n  \"b\": 2\n}".chars().count());
        assert!(!s.dismissed);
    }

    #[test]
    fn preview_truncates_long_payloads() {
        let long = "word ".repeat(200);
        let s = DetectState::new(&long, Vec::new());
        assert!(s.preview.ends_with('…'));
        assert!(s.preview.chars().count() <= PREVIEW_CHARS + 1);

        let blob = "x".repeat(500);
        let s = DetectState::new(&blob, Vec::new());
        assert_eq!(s.preview.chars().count(), PREVIEW_CHARS + 1);
        assert_eq!(s.chars, 500);
    }
}
