//! Base64 Text encoder and decoder (reference sample tool).

use cpui::{IconName, Ui, t};
use featherkit_core::encode::base64::{Base64Options, decode_text, encode_text};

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

/// UI state for the Base64 Text tool.
#[derive(Default)]
pub struct Base64TextTool {
    mode: Mode,
    url_safe: bool,
    no_pad: bool,
    input: String,
    output: String,
    binary_hex: Option<(usize, String)>,
    error: Option<String>,
    dirty: bool,
}

impl Base64TextTool {
    fn recompute(&mut self) {
        self.error = None;
        self.binary_hex = None;
        if self.input.is_empty() {
            self.output.clear();
            return;
        }
        let opts = Base64Options {
            url_safe: self.url_safe,
            no_pad: self.no_pad,
        };
        match self.mode {
            Mode::Encode => {
                self.output = encode_text(&self.input, opts);
            }
            Mode::Decode => match decode_text(&self.input, opts) {
                Ok(decoded) => match decoded.text {
                    Some(text) => self.output = text,
                    None => {
                        self.output.clear();
                        self.binary_hex = Some((decoded.bytes.len(), decoded.hex_preview));
                    }
                },
                Err(err) => {
                    self.output.clear();
                    self.error = Some(err.to_string());
                }
            },
        }
    }
}

impl Tool for Base64TextTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let modes = [
                    (Mode::Encode, t!("common-encode")),
                    (Mode::Decode, t!("common-decode")),
                ];
                if ui.tabs(&mut this.mode, &modes).changed() {
                    this.dirty = true;
                }
                if ui
                    .toggle(&mut this.url_safe, t!("base64-url-safe"))
                    .icon(IconName::Link)
                    .outline()
                    .tooltip(t!("base64-url-safe-desc"))
                    .changed()
                {
                    this.dirty = true;
                }
                if this.mode == Mode::Encode
                    && ui
                        .toggle(&mut this.no_pad, t!("base64-no-pad"))
                        .icon(IconName::Minus)
                        .outline()
                        .tooltip(t!("base64-no-pad-desc"))
                        .changed()
                {
                    this.dirty = true;
                }
            },
            |_, _| {},
        );

        let spec = w::IoSpec::new("base64-text")
            .save_name("base64.txt")
            .stats(true)
            .validity(self.mode == Mode::Decode);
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
        if ev.swap {
            std::mem::swap(&mut self.input, &mut self.output);
            self.mode = self.mode.flip();
            self.dirty = true;
        }

        if let Some((byte_len, ref hex)) = self.binary_hex {
            ui.alert(t!("base64-binary-notice", bytes = byte_len))
                .warning();
            w::mono_view(ui, hex, 200.0);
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
