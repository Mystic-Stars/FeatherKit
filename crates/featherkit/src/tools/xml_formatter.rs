//! XML Formatter & Minifier tool.

use cpui::{IconName, Ui, t};
use featherkit_core::format::xml::{XmlIndent, format_xml};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the XML Formatter tool.
#[derive(Default)]
pub struct XmlFormatterTool {
    indent: XmlIndent,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
}

impl XmlFormatterTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.trim().is_empty() {
            self.output.clear();
            return;
        }
        match format_xml(&self.input, self.indent) {
            Ok(out) => self.output = out,
            Err(err) => {
                self.output.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for XmlFormatterTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Indent,
                t!("common-indent"),
                None::<&str>,
                |ui| {
                    let indents = [
                        (XmlIndent::TwoSpaces, t!("common-indent-2")),
                        (XmlIndent::FourSpaces, t!("common-indent-4")),
                        (XmlIndent::Tab, t!("common-indent-tab")),
                        (XmlIndent::Minify, t!("common-indent-minify")),
                    ];
                    if ui.select(&mut self.indent, &indents).w(150).changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        let spec = w::IoSpec::new("xml-formatter")
            .save_name("formatted.xml")
            .filter("XML", &["xml", "svg", "xsd"])
            .allow_swap(false)
            .reserved_px(330.0);
        let ev = w::io_split(
            ui,
            spec,
            &mut self.input,
            &self.output,
            self.error.as_deref(),
        );
        if ev.input_changed {
            self.dirty = true;
        }

        if !self.input.is_empty() {
            w::status_badges(ui, Some(self.error.is_none()), &self.output);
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
