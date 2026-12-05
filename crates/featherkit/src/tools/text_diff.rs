//! Text Diff tool with line/word/char granularity and virtualized diff rows.

use cpui::{IconName, Ui, t};
use featherkit_core::text::diff::{
    DiffGranularity, DiffOptions, DiffResult, DiffRowKind, compute_diff,
};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Text Diff tool.
#[derive(Default)]
pub struct TextDiffTool {
    old_text: String,
    new_text: String,
    granularity: DiffGranularity,
    ignore_case: bool,
    ignore_ws: bool,
    result: DiffResult,
    dirty: bool,
}

impl TextDiffTool {
    fn recompute(&mut self) {
        let opts = DiffOptions {
            granularity: self.granularity,
            ignore_case: self.ignore_case,
            ignore_trim_whitespace: self.ignore_ws,
        };
        self.result = compute_diff(&self.old_text, &self.new_text, opts);
    }
}

impl Tool for TextDiffTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Compare,
                t!("diff-granularity"),
                None::<&str>,
                |ui| {
                    let modes = [
                        (DiffGranularity::Line, t!("diff-line")),
                        (DiffGranularity::Word, t!("diff-word")),
                        (DiffGranularity::Char, t!("diff-char")),
                    ];
                    if ui.tabs(&mut self.granularity, &modes).changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Type,
                t!("diff-ignore-case"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.ignore_case, "").changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Format,
                t!("diff-ignore-ws"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.ignore_ws, "").changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        let wide = ui.available_width() >= 840.0;
        let old_spec = w::IoSpec::new("diff-old")
            .allow_open(true)
            .allow_swap(false);
        let new_spec = w::IoSpec::new("diff-new")
            .allow_open(true)
            .allow_swap(false);
        let rows = if wide { 8 } else { 6 };

        if wide {
            ui.row().w_fill().gap(12).items_start().children(|ui| {
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &old_spec, t!("diff-old"), &mut self.old_text, rows) {
                        self.dirty = true;
                    }
                });
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &new_spec, t!("diff-new"), &mut self.new_text, rows) {
                        self.dirty = true;
                    }
                });
            });
        } else {
            if w::input_panel(ui, &old_spec, t!("diff-old"), &mut self.old_text, rows) {
                self.dirty = true;
            }
            if w::input_panel(ui, &new_spec, t!("diff-new"), &mut self.new_text, rows) {
                self.dirty = true;
            }
        }

        if !self.old_text.is_empty() || !self.new_text.is_empty() {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.badge(t!(
                    "diff-summary",
                    added = self.result.added,
                    removed = self.result.removed
                ))
                .primary();
                if self.result.added == 0 && self.result.removed == 0 {
                    ui.badge(t!("diff-identical"))
                        .success()
                        .icon(IconName::Check);
                }
            });

            let t = ui.theme();
            let add_bg = t.success.mix(t.surface, 0.84);
            let del_bg = t.danger.mix(t.surface, 0.84);
            let eq_bg = t.surface;
            let list_h = (self.result.rows.len() as f32 * 26.0 + 8.0).clamp(160.0, 380.0);

            ui.list(self.result.rows.len())
                .row_height(26)
                .h(list_h)
                .bordered()
                .rounded_md()
                .show(|ui, i| {
                    let row = &self.result.rows[i];
                    let (bg, marker, marker_color) = match row.kind {
                        DiffRowKind::Equal => (eq_bg, " ", t.muted_foreground),
                        DiffRowKind::Insert => (add_bg, "+", t.success),
                        DiffRowKind::Delete => (del_bg, "-", t.danger),
                    };
                    let old_num = row
                        .old_line
                        .map(|n| format!("{n:>4}"))
                        .unwrap_or_else(|| "    ".to_owned());
                    let new_num = row
                        .new_line
                        .map(|n| format!("{n:>4}"))
                        .unwrap_or_else(|| "    ".to_owned());

                    ui.row()
                        .w_fill()
                        .h(26)
                        .px(8)
                        .gap(8)
                        .bg(bg)
                        .items_center()
                        .children(|ui| {
                            ui.text(format_args!("{old_num} {new_num}"))
                                .mono()
                                .text_sm()
                                .muted();
                            ui.text(marker)
                                .mono()
                                .text_sm()
                                .font_bold()
                                .text_color(marker_color);
                            ui.rich_text::<()>(|rt| {
                                for span in &row.spans {
                                    if span.emphasized {
                                        rt.code(&span.text).font_bold();
                                    } else {
                                        rt.text(&span.text).mono();
                                    }
                                }
                            })
                            .text_sm();
                        });
                });
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.old_text = text.to_owned();
        self.dirty = true;
    }
}
