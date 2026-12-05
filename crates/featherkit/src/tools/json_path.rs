//! RFC 9535 JSONPath Tester tool.

use cpui::{IconName, Ui, t};
use featherkit_core::testers::jsonpath::query_jsonpath;

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the JSONPath Tester tool.
pub struct JsonPathTool {
    query: String,
    json_input: String,
    output: String,
    match_count: usize,
    error: Option<String>,
    dirty: bool,
}

impl Default for JsonPathTool {
    fn default() -> Self {
        let mut tool = Self {
            query: "$.store.book[*].author".to_owned(),
            json_input: "{\n  \"store\": {\n    \"book\": [\n      { \"author\": \"Ada Lovelace\", \"price\": 12 },\n      { \"author\": \"Grace Hopper\", \"price\": 18 }\n    ]\n  }\n}".to_owned(),
            output: String::new(),
            match_count: 0,
            error: None,
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl JsonPathTool {
    fn recompute(&mut self) {
        self.error = None;
        match query_jsonpath(&self.json_input, &self.query) {
            Ok(res) => {
                self.output = res.formatted_json;
                self.match_count = res.match_count;
            }
            Err(err) => {
                self.output.clear();
                self.match_count = 0;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for JsonPathTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("jpath-query"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(&mut self.query)
                    .placeholder(t!("jpath-query-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    self.dirty = true;
                }
                if self.error.is_none() && !self.query.trim().is_empty() {
                    if self.match_count > 0 {
                        ui.badge(t!("jpath-matches", count = self.match_count))
                            .success()
                            .icon(IconName::Check);
                    } else {
                        ui.badge(t!("jpath-matches", count = 0usize));
                    }
                }
            });
        });

        let spec = w::IoSpec::new("json-path")
            .save_name("jsonpath-result.json")
            .filter("JSON", &["json"])
            .allow_swap(false)
            .reserved_px(320.0);
        let ev = w::io_split(
            ui,
            spec,
            &mut self.json_input,
            &self.output,
            self.error.as_deref(),
        );
        if ev.input_changed {
            self.dirty = true;
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.json_input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
