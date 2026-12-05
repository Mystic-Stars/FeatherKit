//! UUID / ULID batch generator and UUID inspector.

use cpui::{IconName, Ui, t};
use featherkit_core::generate::uuid::{IdKind, UuidInfo, UuidOptions, generate_ids, inspect_uuid};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the UUID / ULID tool.
pub struct UuidTool {
    kind: IdKind,
    count: u32,
    hyphens: bool,
    uppercase: bool,
    braces: bool,
    output: String,
    dirty: bool,
    inspect_input: String,
    inspect_result: Option<UuidInfo>,
    inspect_error: Option<String>,
    inspect_dirty: bool,
}

impl Default for UuidTool {
    fn default() -> Self {
        let mut tool = Self {
            kind: IdKind::UuidV4,
            count: 5,
            hyphens: true,
            uppercase: false,
            braces: false,
            output: String::new(),
            dirty: false,
            inspect_input: String::new(),
            inspect_result: None,
            inspect_error: None,
            inspect_dirty: false,
        };
        tool.regenerate();
        tool
    }
}

impl UuidTool {
    fn regenerate(&mut self) {
        let ids = generate_ids(UuidOptions {
            kind: self.kind,
            count: self.count as usize,
            hyphens: self.hyphens,
            uppercase: self.uppercase,
            braces: self.braces,
        });
        self.output = ids.join("\n");
    }

    fn reinspect(&mut self) {
        self.inspect_error = None;
        if self.inspect_input.trim().is_empty() {
            self.inspect_result = None;
            return;
        }
        match inspect_uuid(&self.inspect_input) {
            Ok(info) => self.inspect_result = Some(info),
            Err(err) => {
                self.inspect_result = None;
                self.inspect_error = Some(err.to_string());
            }
        }
    }
}

impl Tool for UuidTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Asterisk,
                t!("uuid-version"),
                None::<&str>,
                |ui| {
                    let kinds = [
                        (IdKind::UuidV4, "UUID v4"),
                        (IdKind::UuidV7, "UUID v7"),
                        (IdKind::Ulid, "ULID"),
                        (IdKind::Nil, "Nil UUID"),
                    ];
                    if ui.select(&mut self.kind, &kinds).w(150).changed() {
                        self.dirty = true;
                    }
                },
            );

            w::option_row(ui, IconName::Hash, t!("uuid-count"), None::<&str>, |ui| {
                if ui.number_input(&mut self.count, 1..=1000).w(120).changed() {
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

            if self.kind != IdKind::Ulid {
                w::option_row(
                    ui,
                    IconName::Minus,
                    t!("uuid-hyphens"),
                    None::<&str>,
                    |ui| {
                        if ui.switch(&mut self.hyphens, "").changed() {
                            self.dirty = true;
                        }
                    },
                );
            }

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
                IconName::Braces,
                t!("uuid-braces"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.braces, "").changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        let out_spec = w::IoSpec::new("uuid-out").save_name("uuids.txt");
        let rows = (self.count.clamp(4, 14)).max(6);
        w::output_panel(ui, &out_spec, t!("common-output"), &self.output, None, rows);

        w::section(ui, t!("uuid-inspect-section"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(&mut self.inspect_input)
                    .placeholder(t!("uuid-inspect-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    self.inspect_dirty = true;
                }
                if ui
                    .button(t!("common-paste"))
                    .outline()
                    .small()
                    .icon(IconName::Clipboard)
                    .clicked()
                    && let Some(clip) = ui.clipboard_text()
                {
                    self.inspect_input = clip;
                    self.inspect_dirty = true;
                }
            });

            if let Some(ref err) = self.inspect_error {
                ui.alert(err).title(t!("common-error")).danger();
            } else if let Some(ref info) = self.inspect_result {
                w::value_row(ui, t!("uuid-inspect-standard"), &info.standard);
                w::value_row(ui, t!("uuid-inspect-version"), &info.version);
                w::value_row(ui, t!("uuid-inspect-variant"), &info.variant);
                if let Some(ref ts) = info.v7_timestamp {
                    w::value_row(ui, t!("uuid-inspect-timestamp"), ts);
                }
            }
        });

        if self.dirty {
            self.regenerate();
            self.dirty = false;
        }
        if self.inspect_dirty {
            self.reinspect();
            self.inspect_dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.inspect_input = text.trim().to_owned();
        self.inspect_dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
