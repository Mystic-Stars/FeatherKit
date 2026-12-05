//! String Escape / Unescape tool (JSON, C/JS, Unicode, SQL).

use cpui::{IconName, Ui, t};
use featherkit_core::encode::escape::{EscapeStyle, escape_string, unescape_string};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Action {
    #[default]
    Escape,
    Unescape,
}

impl Action {
    fn flip(self) -> Self {
        match self {
            Self::Escape => Self::Unescape,
            Self::Unescape => Self::Escape,
        }
    }
}

/// UI state for the String Escape tool.
#[derive(Default)]
pub struct EscapeTool {
    action: Action,
    style: EscapeStyle,
    input: String,
    output: String,
    error: Option<String>,
    dirty: bool,
}

impl EscapeTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.input.is_empty() {
            self.output.clear();
            return;
        }
        match self.action {
            Action::Escape => self.output = escape_string(&self.input, self.style),
            Action::Unescape => match unescape_string(&self.input, self.style) {
                Ok(out) => self.output = out,
                Err(err) => {
                    self.output.clear();
                    self.error = Some(err.to_string());
                }
            },
        }
    }
}

impl Tool for EscapeTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::toolbar(
            ui,
            self,
            |ui, this| {
                let modes = [
                    (Action::Escape, t!("escape-action-escape")),
                    (Action::Unescape, t!("escape-action-unescape")),
                ];
                if ui.tabs(&mut this.action, &modes).changed() {
                    this.dirty = true;
                }
                w::inline_field(ui, IconName::Quote, t!("escape-style"), |ui| {
                    let styles = [
                        (EscapeStyle::Json, t!("escape-style-json")),
                        (EscapeStyle::CJavaScript, t!("escape-style-cjs")),
                        (EscapeStyle::Unicode, t!("escape-style-unicode")),
                        (EscapeStyle::Sql, t!("escape-style-sql")),
                    ];
                    if ui.select(&mut this.style, &styles).w(200).changed() {
                        this.dirty = true;
                    }
                });
            },
            |_, _| {},
        );

        let spec = w::IoSpec::new("escape")
            .save_name("escaped.txt")
            .stats(true);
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
            self.action = self.action.flip();
            self.dirty = true;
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
