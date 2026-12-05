//! SQL Formatter tool.

use cpui::{IconName, Ui, t};
use featherkit_core::format::sql::{SqlIndent, SqlOptions, format_sql};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the SQL Formatter tool.
pub struct SqlFormatterTool {
    indent: SqlIndent,
    uppercase_keywords: bool,
    lines_between: u8,
    input: String,
    output: String,
    dirty: bool,
}

impl Default for SqlFormatterTool {
    fn default() -> Self {
        Self {
            indent: SqlIndent::TwoSpaces,
            uppercase_keywords: true,
            lines_between: 1,
            input: String::new(),
            output: String::new(),
            dirty: false,
        }
    }
}

impl SqlFormatterTool {
    fn recompute(&mut self) {
        let opts = SqlOptions {
            indent: self.indent,
            uppercase_keywords: self.uppercase_keywords,
            lines_between_queries: self.lines_between,
        };
        self.output = format_sql(&self.input, opts);
    }
}

impl Tool for SqlFormatterTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Indent,
                t!("common-indent"),
                None::<&str>,
                |ui| {
                    let indents = [
                        (SqlIndent::TwoSpaces, t!("common-indent-2")),
                        (SqlIndent::FourSpaces, t!("common-indent-4")),
                        (SqlIndent::Tab, t!("common-indent-tab")),
                    ];
                    if ui.select(&mut self.indent, &indents).w(150).changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Type,
                t!("sql-uppercase"),
                Some(t!("sql-uppercase-desc")),
                |ui| {
                    if ui.switch(&mut self.uppercase_keywords, "").changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::AlignJustify,
                t!("sql-lines-between"),
                None::<&str>,
                |ui| {
                    if ui
                        .number_input(&mut self.lines_between, 0..=4)
                        .w(110)
                        .changed()
                    {
                        self.dirty = true;
                    }
                },
            );
        });

        let spec = w::IoSpec::new("sql-formatter")
            .save_name("formatted.sql")
            .filter("SQL", &["sql"])
            .allow_swap(false)
            .reserved_px(400.0);
        let ev = w::io_split(ui, spec, &mut self.input, &self.output, None);
        if ev.input_changed {
            self.dirty = true;
        }

        if !self.input.is_empty() {
            w::status_badges(ui, None, &self.output);
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
