//! Text Utilities: case transforms, line operations, full/half width, and live statistics.

use cpui::{Font, IconName, Ui, t};
use featherkit_core::text::utils::{TextStats, TextTransform, apply_transform, compute_stats};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Text Utilities tool.
#[derive(Default)]
pub struct TextUtilsTool {
    input: String,
    output: String,
    last_transform: Option<TextTransform>,
    stats: TextStats,
    stats_dirty: bool,
}

impl TextUtilsTool {
    fn run_transform(&mut self, transform: TextTransform) {
        self.last_transform = Some(transform);
        self.output = apply_transform(&self.input, transform);
    }

    fn refresh_stats(&mut self) {
        self.stats = compute_stats(&self.input);
        if let Some(t) = self.last_transform
            && t != TextTransform::ShuffleLines
        {
            self.output = apply_transform(&self.input, t);
        }
    }
}

fn stat_card(ui: &mut Ui<'_>, label: impl std::fmt::Display, value: impl std::fmt::Display) {
    let panel_bg = crate::theme::group_bg(&ui.theme());
    ui.column()
        .w_fill()
        .p(12)
        .gap(4)
        .bg(panel_bg)
        .rounded(crate::theme::RADIUS_PANEL)
        .children(|ui| {
            ui.text(label).text_sm().muted();
            ui.heading(value);
        });
}

fn format_read_time(seconds: usize) -> String {
    if seconds == 0 {
        "0s".to_owned()
    } else if seconds < 60 {
        format!("{seconds}s")
    } else {
        let mins = seconds / 60;
        let rem = seconds % 60;
        if rem == 0 {
            format!("{mins}m")
        } else {
            format!("{mins}m {rem}s")
        }
    }
}

impl Tool for TextUtilsTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let mut clicked_transform: Option<TextTransform> = None;

        let theme = ui.theme();
        let panel_bg = crate::theme::group_bg(&theme);
        let case_label = t!("textu-case-group").to_string();
        let line_label = t!("textu-line-group").to_string();
        let other_label = t!("textu-other-group").to_string();
        let label_font = Font::ui(theme.font_size_sm);
        let label_w = [&case_label, &line_label, &other_label]
            .into_iter()
            .map(|label| ui.font_system().measure(label_font, label))
            .fold(0.0_f32, f32::max)
            .ceil()
            + 2.0;
        let label_h = theme.control_height_sm;
        ui.column()
            .w_fill()
            .px(16)
            .py(14)
            .gap(12)
            .bg(panel_bg)
            .rounded(crate::theme::RADIUS_PANEL)
            .children(|ui| {
                // Case conversion buttons
                transform_row(ui, &case_label, label_w, label_h, |ui| {
                    let cases = [
                        (t!("textu-case-upper"), "UPPER", TextTransform::Upper),
                        (t!("textu-case-lower"), "lower", TextTransform::Lower),
                        (t!("textu-case-title"), "Title Case", TextTransform::Title),
                        (
                            t!("textu-case-sentence"),
                            "Sentence case",
                            TextTransform::Sentence,
                        ),
                        (t!("textu-case-camel"), "camelCase", TextTransform::Camel),
                        (t!("textu-case-pascal"), "PascalCase", TextTransform::Pascal),
                        (t!("textu-case-snake"), "snake_case", TextTransform::Snake),
                        (
                            t!("textu-case-constant"),
                            "CONSTANT_CASE",
                            TextTransform::Constant,
                        ),
                        (t!("textu-case-kebab"), "kebab-case", TextTransform::Kebab),
                        (t!("textu-case-dot"), "dot.case", TextTransform::Dot),
                    ];
                    for (label, tip, tr) in cases {
                        let active = self.last_transform == Some(tr);
                        let btn = ui
                            .button(label)
                            .small()
                            .tooltip(tip)
                            .when(active, |b| b.primary())
                            .when(!active, |b| b.outline());
                        if btn.clicked() {
                            clicked_transform = Some(tr);
                        }
                    }
                });

                // Line operation buttons
                transform_row(ui, &line_label, label_w, label_h, |ui| {
                    let ops = [
                        (t!("textu-sort-asc"), TextTransform::SortAsc),
                        (t!("textu-sort-desc"), TextTransform::SortDesc),
                        (t!("textu-sort-natural"), TextTransform::SortNatural),
                        (t!("textu-reverse-lines"), TextTransform::ReverseLines),
                        (t!("textu-dedup"), TextTransform::DedupLines),
                        (t!("textu-remove-empty"), TextTransform::RemoveEmptyLines),
                        (t!("textu-trim-lines"), TextTransform::TrimLines),
                        (t!("textu-shuffle"), TextTransform::ShuffleLines),
                        (t!("textu-line-numbers"), TextTransform::NumberLines),
                    ];
                    for (label, tr) in ops {
                        if ui.button(label).outline().small().clicked() {
                            clicked_transform = Some(tr);
                        }
                    }
                });

                // Other transforms
                transform_row(ui, &other_label, label_w, label_h, |ui| {
                    let others = [
                        (t!("textu-reverse-text"), TextTransform::ReverseText),
                        (t!("textu-to-halfwidth"), TextTransform::ToHalfwidth),
                        (t!("textu-to-fullwidth"), TextTransform::ToFullwidth),
                    ];
                    for (label, tr) in others {
                        if ui.button(label).outline().small().clicked() {
                            clicked_transform = Some(tr);
                        }
                    }
                    if !self.output.is_empty()
                        && ui
                            .button(t!("textu-apply-input"))
                            .ghost()
                            .small()
                            .icon(IconName::ArrowLeft)
                            .clicked()
                    {
                        self.input = self.output.clone();
                        self.stats_dirty = true;
                    }
                });
            });

        // Input & Output editors
        let spec = w::IoSpec::new("text-utils").save_name("transformed.txt");
        let ev = w::io_split(ui, spec, &mut self.input, &self.output, None);
        if ev.input_changed {
            self.stats_dirty = true;
        }
        if ev.swap {
            std::mem::swap(&mut self.input, &mut self.output);
            self.stats_dirty = true;
        }

        // Live statistics grid
        w::section(ui, t!("textu-stats-group"), |ui| {
            ui.grid(140).gap(10).children(|ui| {
                stat_card(ui, t!("textu-stat-chars"), self.stats.chars);
                stat_card(ui, t!("textu-stat-nonws"), self.stats.non_whitespace);
                stat_card(ui, t!("textu-stat-bytes"), self.stats.utf8_bytes);
                stat_card(ui, t!("textu-stat-words"), self.stats.words);
                stat_card(ui, t!("textu-stat-lines"), self.stats.lines);
                stat_card(ui, t!("textu-stat-paragraphs"), self.stats.paragraphs);
                stat_card(ui, t!("textu-stat-cjk"), self.stats.cjk_chars);
                stat_card(
                    ui,
                    t!("textu-stat-read-time"),
                    format_read_time(self.stats.read_seconds),
                );
            });
        });

        if self.stats_dirty {
            self.refresh_stats();
            self.stats_dirty = false;
        }
        if let Some(tr) = clicked_transform {
            self.run_transform(tr);
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.stats_dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}

/// Renders one labeled family of transform buttons inside the palette card.
fn transform_row(
    ui: &mut Ui<'_>,
    label: &str,
    label_w: f32,
    label_h: f32,
    buttons: impl FnOnce(&mut Ui<'_>),
) {
    ui.row().w_fill().gap(12).items_start().children(|ui| {
        ui.row()
            .w(label_w)
            .h(label_h)
            .items_center()
            .children(|ui| {
                ui.text(label).text_sm().muted().truncate();
            });
        ui.flow().w_fill().gap(6).children(buttons);
    });
}
