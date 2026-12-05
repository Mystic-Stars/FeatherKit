//! Arbitrary-precision Number Base Converter (BIN / OCT / DEC / HEX).

use cpui::{IconName, Ui, t};
use featherkit_core::convert::number_base::{
    InputBase, NumberBaseOptions, NumberBaseOutput, convert_number_base,
};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Number Base Converter tool.
#[derive(Default)]
pub struct NumberBaseTool {
    input: String,
    input_base: InputBase,
    uppercase: bool,
    group_digits: bool,
    output: NumberBaseOutput,
    error: Option<String>,
    dirty: bool,
}

impl NumberBaseTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.trim().is_empty() {
            self.output = NumberBaseOutput::default();
            return;
        }
        let opts = NumberBaseOptions {
            input_base: self.input_base,
            uppercase: self.uppercase,
            group_digits: self.group_digits,
        };
        match convert_number_base(&self.input, opts) {
            Ok(out) => self.output = out,
            Err(err) => {
                self.output = NumberBaseOutput::default();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for NumberBaseTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Sigma,
                t!("numbase-input-base"),
                None::<&str>,
                |ui| {
                    let bases = [
                        (InputBase::Auto, t!("numbase-auto")),
                        (InputBase::Bin, t!("numbase-bin")),
                        (InputBase::Oct, t!("numbase-oct")),
                        (InputBase::Dec, t!("numbase-dec")),
                        (InputBase::Hex, t!("numbase-hex")),
                    ];
                    if ui.select(&mut self.input_base, &bases).w(240).changed() {
                        self.dirty = true;
                    }
                },
            );

            w::option_row(
                ui,
                IconName::Type,
                t!("common-uppercase"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.uppercase, "").changed() {
                        self.dirty = true;
                    }
                },
            );

            w::option_row(
                ui,
                IconName::Format,
                t!("numbase-group"),
                Some(t!("numbase-group-desc")),
                |ui| {
                    if ui.switch(&mut self.group_digits, "").changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        w::section(ui, t!("numbase-input"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(&mut self.input)
                    .placeholder(t!("numbase-input-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    self.dirty = true;
                }
                if ui
                    .button(t!("common-paste"))
                    .outline()
                    .small()
                    .icon(IconName::Clipboard)
                    .clicked()
                    && let Some(clip) = ui.clipboard_text()
                {
                    self.input = clip;
                    self.dirty = true;
                }
            });
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if !self.input.trim().is_empty() {
            w::section(ui, t!("common-output"), |ui| {
                w::value_row(ui, t!("numbase-bin"), &self.output.bin);
                w::value_row(ui, t!("numbase-oct"), &self.output.oct);
                w::value_row(ui, t!("numbase-dec"), &self.output.dec);
                w::value_row(ui, t!("numbase-hex"), &self.output.hex);
            });
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.trim().to_owned();
        self.input_base = InputBase::Auto;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.hex.is_empty()).then_some(self.output.hex.as_str())
    }
}
