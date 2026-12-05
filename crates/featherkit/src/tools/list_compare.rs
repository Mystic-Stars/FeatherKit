//! List Compare tool (Only A, Only B, Intersection, Union).

use cpui::{IconName, Ui, t};
use featherkit_core::text::list_compare::{ListCompareOptions, ListCompareResult, compare_lists};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ResultTab {
    #[default]
    OnlyA,
    OnlyB,
    Intersection,
    Union,
}

/// UI state for the List Compare tool.
pub struct ListCompareTool {
    list_a: String,
    list_b: String,
    ignore_case: bool,
    trim_whitespace: bool,
    deduplicate: bool,
    tab: ResultTab,
    result: ListCompareResult,
    cached_output: String,
    dirty: bool,
}

impl Default for ListCompareTool {
    fn default() -> Self {
        Self {
            list_a: String::new(),
            list_b: String::new(),
            ignore_case: false,
            trim_whitespace: true,
            deduplicate: true,
            tab: ResultTab::OnlyA,
            result: ListCompareResult::default(),
            cached_output: String::new(),
            dirty: false,
        }
    }
}

impl ListCompareTool {
    fn recompute(&mut self) {
        let opts = ListCompareOptions {
            ignore_case: self.ignore_case,
            trim_whitespace: self.trim_whitespace,
            deduplicate: self.deduplicate,
        };
        self.result = compare_lists(&self.list_a, &self.list_b, opts);
        self.sync_output();
    }

    fn sync_output(&mut self) {
        let slice = match self.tab {
            ResultTab::OnlyA => &self.result.only_a,
            ResultTab::OnlyB => &self.result.only_b,
            ResultTab::Intersection => &self.result.intersection,
            ResultTab::Union => &self.result.union,
        };
        self.cached_output = slice.join("\n");
    }
}

impl Tool for ListCompareTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Type,
                t!("listcmp-ignore-case"),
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
                t!("listcmp-trim"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.trim_whitespace, "").changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Filter,
                t!("listcmp-dedup"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.deduplicate, "").changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        let wide = ui.available_width() >= 840.0;
        let spec_a = w::IoSpec::new("listcmp-a")
            .allow_open(true)
            .allow_swap(false);
        let spec_b = w::IoSpec::new("listcmp-b")
            .allow_open(true)
            .allow_swap(false);
        let rows = if wide { 8 } else { 6 };

        if wide {
            ui.row().w_fill().gap(12).items_start().children(|ui| {
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &spec_a, t!("listcmp-list-a"), &mut self.list_a, rows) {
                        self.dirty = true;
                    }
                });
                ui.column().w_fill().children(|ui| {
                    if w::input_panel(ui, &spec_b, t!("listcmp-list-b"), &mut self.list_b, rows) {
                        self.dirty = true;
                    }
                });
            });
        } else {
            if w::input_panel(ui, &spec_a, t!("listcmp-list-a"), &mut self.list_a, rows) {
                self.dirty = true;
            }
            if w::input_panel(ui, &spec_b, t!("listcmp-list-b"), &mut self.list_b, rows) {
                self.dirty = true;
            }
        }

        let tabs = [
            (
                ResultTab::OnlyA,
                t!("listcmp-only-a", count = self.result.only_a.len()),
            ),
            (
                ResultTab::OnlyB,
                t!("listcmp-only-b", count = self.result.only_b.len()),
            ),
            (
                ResultTab::Intersection,
                t!(
                    "listcmp-intersection",
                    count = self.result.intersection.len()
                ),
            ),
            (
                ResultTab::Union,
                t!("listcmp-union", count = self.result.union.len()),
            ),
        ];
        if ui.tabs(&mut self.tab, &tabs).line().changed() {
            self.sync_output();
        }

        let out_spec = w::IoSpec::new("listcmp-out").save_name("list-compare.txt");
        w::output_panel(
            ui,
            &out_spec,
            t!("common-result"),
            &self.cached_output,
            None,
            8,
        );

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.list_a = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.cached_output.is_empty()).then_some(self.cached_output.as_str())
    }
}
