//! HTML Entity Encoder / Decoder tool.

use cpui::{IconName, Ui, t};
use featherkit_core::encode::html::{HtmlScope, decode_html, encode_html};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Encode,
    Decode,
}

impl Mode {
    fn flip(self) -> Self {
        match self {
            Self::Encode => Self::Decode,
            Self::Decode => Self::Encode,
        }
    }
}

/// UI state for the HTML Entities tool.
#[derive(Default)]
pub struct HtmlTool {
    mode: Mode,
    scope: HtmlScope,
    input: String,
    output: String,
    dirty: bool,
}

impl HtmlTool {
    fn recompute(&mut self) {
        if self.input.is_empty() {
            self.output.clear();
            return;
        }
        self.output = match self.mode {
            Mode::Encode => encode_html(&self.input, self.scope),
            Mode::Decode => decode_html(&self.input),
        };
    }
}

impl Tool for HtmlTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::ArrowLeftRight,
                t!("common-mode"),
                None::<&str>,
                |ui| {
                    let modes = [
                        (Mode::Encode, t!("common-encode")),
                        (Mode::Decode, t!("common-decode")),
                    ];
                    if ui.tabs(&mut self.mode, &modes).changed() {
                        self.dirty = true;
                    }
                },
            );
            if self.mode == Mode::Encode {
                w::option_row(
                    ui,
                    IconName::AngleBrackets,
                    t!("html-scope"),
                    None::<&str>,
                    |ui| {
                        let scopes = [
                            (HtmlScope::SpecialOnly, t!("html-scope-special")),
                            (HtmlScope::AllNonAscii, t!("html-scope-non-ascii")),
                        ];
                        if ui.select(&mut self.scope, &scopes).w(280).changed() {
                            self.dirty = true;
                        }
                    },
                );
            }
        });

        let spec = w::IoSpec::new("html")
            .save_name("output.html")
            .filter("HTML", &["html", "htm"])
            .reserved_px(360.0);
        let ev = w::io_split(ui, spec, &mut self.input, &self.output, None);
        if ev.input_changed {
            self.dirty = true;
        }
        if ev.swap {
            std::mem::swap(&mut self.input, &mut self.output);
            self.mode = self.mode.flip();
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
        self.mode = Mode::Decode;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
