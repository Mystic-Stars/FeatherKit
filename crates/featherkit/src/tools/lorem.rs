//! Lorem Ipsum placeholder text generator (Latin & Chinese).

use cpui::{IconName, Ui, t};
use featherkit_core::generate::lorem::{LoremLang, LoremOptions, LoremUnit, generate_lorem};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Lorem Ipsum tool.
pub struct LoremTool {
    unit: LoremUnit,
    count: u32,
    lang: LoremLang,
    start_with_lorem: bool,
    output: String,
    dirty: bool,
}

impl Default for LoremTool {
    fn default() -> Self {
        let mut tool = Self {
            unit: LoremUnit::Paragraphs,
            count: 3,
            lang: LoremLang::Latin,
            start_with_lorem: true,
            output: String::new(),
            dirty: false,
        };
        tool.regenerate();
        tool
    }
}

impl LoremTool {
    fn regenerate(&mut self) {
        self.output = generate_lorem(LoremOptions {
            unit: self.unit,
            count: self.count as usize,
            lang: self.lang,
            start_with_lorem: self.start_with_lorem,
        });
    }
}

impl Tool for LoremTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::group(ui, |ui| {
            w::option_row(
                ui,
                IconName::AlignJustify,
                t!("lorem-unit"),
                None::<&str>,
                |ui| {
                    let units = [
                        (LoremUnit::Words, t!("lorem-words")),
                        (LoremUnit::Sentences, t!("lorem-sentences")),
                        (LoremUnit::Paragraphs, t!("lorem-paragraphs")),
                    ];
                    if ui.select(&mut self.unit, &units).w(160).changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(ui, IconName::Globe, t!("lorem-lang"), None::<&str>, |ui| {
                let langs = [
                    (LoremLang::Latin, t!("lorem-lang-latin")),
                    (LoremLang::Chinese, t!("lorem-lang-chinese")),
                ];
                if ui.tabs(&mut self.lang, &langs).changed() {
                    self.dirty = true;
                }
            });
            w::option_row(ui, IconName::Hash, t!("lorem-count"), None::<&str>, |ui| {
                if ui.number_input(&mut self.count, 1..=100).w(120).changed() {
                    self.dirty = true;
                }
                if ui
                    .button(t!("common-generate"))
                    .primary()
                    .icon(IconName::Refresh)
                    .clicked()
                {
                    self.dirty = true;
                }
            });
            if self.lang == LoremLang::Latin {
                w::option_row(
                    ui,
                    IconName::Type,
                    t!("lorem-start-classic"),
                    None::<&str>,
                    |ui| {
                        if ui.switch(&mut self.start_with_lorem, "").changed() {
                            self.dirty = true;
                        }
                    },
                );
            }
        });

        let spec = w::IoSpec::new("lorem").save_name("lorem.txt").stats(true);
        w::fit_rows(ui, "lorem", 1, 6, |ui, rows| {
            w::output_panel(ui, &spec, t!("common-output"), &self.output, None, rows);
        });

        if self.dirty {
            self.regenerate();
            self.dirty = false;
        }
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
