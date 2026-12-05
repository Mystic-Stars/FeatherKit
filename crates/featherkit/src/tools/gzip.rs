//! GZip compressor and decompressor tool.

use cpui::{IconName, Ui, t};
use featherkit_core::encode::gzip::{GzipResult, compress_text, decompress_text};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Compress,
    Decompress,
}

impl Mode {
    fn flip(self) -> Self {
        match self {
            Self::Compress => Self::Decompress,
            Self::Decompress => Self::Compress,
        }
    }
}

/// UI state for the GZip tool.
pub struct GzipTool {
    mode: Mode,
    level: u32,
    input: String,
    result: Option<GzipResult>,
    error: Option<String>,
    dirty: bool,
}

impl Default for GzipTool {
    fn default() -> Self {
        Self {
            mode: Mode::Compress,
            level: 6,
            input: String::new(),
            result: None,
            error: None,
            dirty: false,
        }
    }
}

impl GzipTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.is_empty() {
            self.result = None;
            return;
        }
        let res = match self.mode {
            Mode::Compress => compress_text(&self.input, self.level),
            Mode::Decompress => decompress_text(&self.input),
        };
        match res {
            Ok(r) => self.result = Some(r),
            Err(err) => {
                self.result = None;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for GzipTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let modes = [
                    (Mode::Compress, t!("gzip-compress")),
                    (Mode::Decompress, t!("gzip-decompress")),
                ];
                if ui
                    .tabs(&mut this.mode, &modes)
                    .tooltip(t!("gzip-mode-tip"))
                    .changed()
                {
                    this.dirty = true;
                }
                if this.mode == Mode::Compress {
                    w::inline_field(ui, IconName::Shrink, t!("gzip-level"), |ui| {
                        if ui.slider(&mut this.level, 0..=9).step(1).w(140).changed() {
                            this.dirty = true;
                        }
                        ui.text(this.level).text_sm().muted().w(16);
                    });
                }
            },
            |ui, this| {
                if let Some(ref res) = this.result
                    && res.original_bytes > 0
                {
                    let ratio = format!("{:.1}", res.savings_percent());
                    let orig = w::format_byte_size(res.original_bytes);
                    let comp = w::format_byte_size(res.compressed_bytes);
                    ui.text(t!("gzip-sizes", orig = orig, comp = comp))
                        .text_sm()
                        .muted();
                    ui.badge(t!("gzip-ratio", ratio = ratio)).success();
                }
            },
        );

        let output_str = self
            .result
            .as_ref()
            .map(|r| r.output.as_str())
            .unwrap_or("");
        let spec = w::IoSpec::new("gzip").save_name("gzip.txt");
        let ev = w::io_split(ui, spec, &mut self.input, output_str, self.error.as_deref());
        if ev.input_changed {
            self.dirty = true;
        }
        if ev.swap
            && let Some(res) = self.result.take()
        {
            self.input = res.output;
            self.mode = self.mode.flip();
            self.dirty = true;
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.mode = Mode::Decompress;
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        self.result
            .as_ref()
            .filter(|r| !r.output.is_empty())
            .map(|r| r.output.as_str())
    }
}
