//! Cryptographically strong Password Generator with entropy meter.

use cpui::{IconName, Ui, t};
use featherkit_core::generate::password::{
    DEFAULT_SYMBOLS, PasswordBatch, PasswordOptions, StrengthLevel, generate_passwords,
};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Password Generator tool.
pub struct PasswordTool {
    length: u32,
    count: u32,
    uppercase: bool,
    lowercase: bool,
    digits: bool,
    symbols: bool,
    exclude_ambiguous: bool,
    custom_symbols: String,
    batch: Option<PasswordBatch>,
    joined_cache: String,
    error: Option<String>,
    dirty: bool,
}

impl Default for PasswordTool {
    fn default() -> Self {
        let mut tool = Self {
            length: 16,
            count: 5,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: true,
            exclude_ambiguous: false,
            custom_symbols: DEFAULT_SYMBOLS.to_owned(),
            batch: None,
            joined_cache: String::new(),
            error: None,
            dirty: false,
        };
        tool.regenerate();
        tool
    }
}

impl PasswordTool {
    fn regenerate(&mut self) {
        self.error = None;
        let opts = PasswordOptions {
            length: self.length as usize,
            count: self.count as usize,
            uppercase: self.uppercase,
            lowercase: self.lowercase,
            digits: self.digits,
            symbols: self.symbols,
            exclude_ambiguous: self.exclude_ambiguous,
            custom_symbols: self.custom_symbols.clone(),
        };
        match generate_passwords(&opts) {
            Ok(batch) => {
                self.joined_cache = batch.passwords.join("\n");
                self.batch = Some(batch);
            }
            Err(err) => {
                self.batch = None;
                self.joined_cache.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for PasswordTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::LockKeyhole,
                t!("pwd-length"),
                None::<&str>,
                |ui| {
                    if ui
                        .slider(&mut self.length, 4..=128)
                        .step(1)
                        .w(180)
                        .changed()
                    {
                        self.dirty = true;
                    }
                    if ui.number_input(&mut self.length, 4..=128).w(96).changed() {
                        self.dirty = true;
                    }
                },
            );

            w::option_row(ui, IconName::Hash, t!("pwd-count"), None::<&str>, |ui| {
                if ui.number_input(&mut self.count, 1..=100).w(110).changed() {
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

            w::option_row(ui, IconName::Type, t!("pwd-chars"), None::<&str>, |ui| {
                ui.flow().gap(10).children(|ui| {
                    if ui.checkbox(&mut self.uppercase, t!("pwd-upper")).changed() {
                        self.dirty = true;
                    }
                    if ui.checkbox(&mut self.lowercase, t!("pwd-lower")).changed() {
                        self.dirty = true;
                    }
                    if ui.checkbox(&mut self.digits, t!("pwd-digits")).changed() {
                        self.dirty = true;
                    }
                    if ui.checkbox(&mut self.symbols, t!("pwd-symbols")).changed() {
                        self.dirty = true;
                    }
                });
            });

            w::option_row(
                ui,
                IconName::EyeOff,
                t!("pwd-exclude-ambiguous"),
                Some(t!("pwd-exclude-ambiguous-desc")),
                |ui| {
                    if ui.switch(&mut self.exclude_ambiguous, "").changed() {
                        self.dirty = true;
                    }
                },
            );

            if self.symbols {
                w::option_row(
                    ui,
                    IconName::Asterisk,
                    t!("pwd-custom-symbols"),
                    None::<&str>,
                    |ui| {
                        if ui.text_input(&mut self.custom_symbols).w(240).changed() {
                            self.dirty = true;
                        }
                    },
                );
            }
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if let Some(ref batch) = self.batch {
            let frac = (batch.entropy_bits / 128.0).clamp(0.0, 1.0);
            let bits = format!("{:.0}", batch.entropy_bits);
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.progress(frac).w_fill();
                match batch.strength {
                    StrengthLevel::Weak => {
                        ui.badge(t!("pwd-weak")).danger();
                    }
                    StrengthLevel::Fair => {
                        ui.badge(t!("pwd-fair")).warning();
                    }
                    StrengthLevel::Good => {
                        ui.badge(t!("pwd-good")).primary();
                    }
                    StrengthLevel::Strong => {
                        ui.badge(t!("pwd-strong")).success();
                    }
                    StrengthLevel::VeryStrong => {
                        ui.badge(t!("pwd-very-strong")).success();
                    }
                }
                ui.badge(t!("pwd-entropy", bits = bits));
                if ui
                    .button(t!("common-copy-all"))
                    .outline()
                    .small()
                    .icon(IconName::Copy)
                    .clicked()
                {
                    ui.copy_text(&self.joined_cache);
                    ui.toast(t!("common-copied")).success();
                }
            });

            let list_h = (batch.passwords.len() as f32 * 36.0 + 8.0).clamp(120.0, 340.0);
            ui.list(batch.passwords.len())
                .row_height(36)
                .h(list_h)
                .bordered()
                .rounded_md()
                .show(|ui, i| {
                    let pw = &batch.passwords[i];
                    ui.row()
                        .w_fill()
                        .px(12)
                        .gap(8)
                        .items_center()
                        .children(|ui| {
                            ui.text(pw).mono().selectable().w_fill().truncate();
                            w::copy_icon_button(ui, pw);
                        });
                });
        }

        if self.dirty {
            self.regenerate();
            self.dirty = false;
        }
    }

    fn output_text(&self) -> Option<&str> {
        (!self.joined_cache.is_empty()).then_some(self.joined_cache.as_str())
    }
}
