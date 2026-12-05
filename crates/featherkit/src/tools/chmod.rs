//! Unix / POSIX chmod permission calculator with interactive matrix and bidirectional parsing.

use cpui::{IconName, Ui, t};
use featherkit_core::convert::chmod::{ChmodMode, parse_chmod};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const PRESETS: &[(&str, u16)] = &[
    ("644", 0o644),
    ("755", 0o755),
    ("600", 0o600),
    ("700", 0o700),
    ("775", 0o775),
    ("777", 0o777),
    ("1777", 0o1777),
];

/// UI state for the Chmod Calculator tool.
pub struct ChmodTool {
    mode: ChmodMode,
    input: String,
    filename: String,
    cmd_cache: String,
    error: Option<String>,
}

impl Default for ChmodTool {
    fn default() -> Self {
        let mode = ChmodMode::default();
        let filename = "script.sh".to_owned();
        let cmd_cache = mode.command(&filename);
        Self {
            mode,
            input: mode.octal(),
            filename,
            cmd_cache,
            error: None,
        }
    }
}

impl ChmodTool {
    fn sync_from_mode(&mut self) {
        self.input = self.mode.octal();
        self.cmd_cache = self.mode.command(&self.filename);
        self.error = None;
    }

    fn apply_text(&mut self) {
        if self.input.trim().is_empty() {
            self.error = None;
            return;
        }
        match parse_chmod(&self.input) {
            Ok(parsed) => {
                self.mode = parsed;
                self.cmd_cache = self.mode.command(&self.filename);
                self.error = None;
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for ChmodTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        // Top input + target path
        let wide = ui.available_width() >= 760.0;
        let mut text_changed = false;
        let mut path_changed = false;
        let mut mode_changed = false;

        let draw_mode_input = |ui: &mut Ui<'_>, input: &mut String, changed: &mut bool| {
            w::section(ui, t!("chmod-input"), |ui| {
                if ui
                    .text_input(input)
                    .placeholder(t!("chmod-input-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    *changed = true;
                }
            });
        };
        let draw_path_input = |ui: &mut Ui<'_>, filename: &mut String, changed: &mut bool| {
            w::section(ui, t!("chmod-filename"), |ui| {
                if ui
                    .text_input(filename)
                    .placeholder(t!("chmod-filename-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    *changed = true;
                }
            });
        };

        if wide {
            ui.row().w_fill().gap(12).items_start().children(|ui| {
                ui.column().w_fill().children(|ui| {
                    draw_mode_input(ui, &mut self.input, &mut text_changed);
                });
                ui.column().w_fill().children(|ui| {
                    draw_path_input(ui, &mut self.filename, &mut path_changed);
                });
            });
        } else {
            draw_mode_input(ui, &mut self.input, &mut text_changed);
            draw_path_input(ui, &mut self.filename, &mut path_changed);
        }

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        // Common presets strip
        w::section(ui, t!("chmod-presets"), |ui| {
            ui.flow().w_fill().gap(6).children(|ui| {
                for &(label, bits) in PRESETS {
                    let selected = self.mode.bits() == bits;
                    let clicked = if selected {
                        ui.button(label).primary().small().clicked()
                    } else {
                        ui.button(label).outline().small().clicked()
                    };
                    if clicked {
                        self.mode = ChmodMode::from_bits(bits);
                        mode_changed = true;
                    }
                }
            });
        });

        // Interactive 3x3 permission matrix + special bits
        w::group_section(ui, t!("chmod-matrix"), |ui| {
            mode_changed |= scope_row(
                ui,
                t!("chmod-owner"),
                &mut self.mode.owner_r,
                &mut self.mode.owner_w,
                &mut self.mode.owner_x,
            );
            mode_changed |= scope_row(
                ui,
                t!("chmod-group"),
                &mut self.mode.group_r,
                &mut self.mode.group_w,
                &mut self.mode.group_x,
            );
            mode_changed |= scope_row(
                ui,
                t!("chmod-other"),
                &mut self.mode.other_r,
                &mut self.mode.other_w,
                &mut self.mode.other_x,
            );
            w::option_row(
                ui,
                IconName::Shield,
                t!("chmod-special"),
                None::<&str>,
                |ui| {
                    ui.flow().gap(14).items_center().children(|ui| {
                        if ui
                            .checkbox(&mut self.mode.setuid, t!("chmod-setuid"))
                            .changed()
                        {
                            mode_changed = true;
                        }
                        if ui
                            .checkbox(&mut self.mode.setgid, t!("chmod-setgid"))
                            .changed()
                        {
                            mode_changed = true;
                        }
                        if ui
                            .checkbox(&mut self.mode.sticky, t!("chmod-sticky"))
                            .changed()
                        {
                            mode_changed = true;
                        }
                    });
                },
            );
        });

        if text_changed {
            self.apply_text();
        } else if mode_changed {
            self.sync_from_mode();
        } else if path_changed {
            self.cmd_cache = self.mode.command(&self.filename);
        }

        // Computed outputs
        let octal = self.mode.octal();
        let octal_padded = self.mode.octal_padded();
        let symbolic = self.mode.symbolic();
        let clause = self.mode.symbolic_clause();

        w::group_section(ui, t!("chmod-results"), |ui| {
            w::value_row(ui, t!("chmod-octal"), &octal);
            w::value_row(ui, t!("chmod-octal-padded"), &octal_padded);
            w::value_row(ui, t!("chmod-symbolic"), &symbolic);
            w::value_row(ui, t!("chmod-clause"), &clause);
            w::value_row(ui, t!("chmod-cmd"), &self.cmd_cache);
        });
    }

    fn receive(&mut self, text: &str) {
        self.input = text.trim().to_owned();
        self.apply_text();
    }

    fn output_text(&self) -> Option<&str> {
        Some(self.cmd_cache.as_str())
    }
}

fn scope_row(
    ui: &mut Ui<'_>,
    label: impl std::fmt::Display,
    r: &mut bool,
    w: &mut bool,
    x: &mut bool,
) -> bool {
    let mut changed = false;
    w::option_row(ui, IconName::Key, label, None::<&str>, |ui| {
        ui.flow().gap(14).items_center().children(|ui| {
            if ui.checkbox(r, t!("chmod-read")).changed() {
                changed = true;
            }
            if ui.checkbox(w, t!("chmod-write")).changed() {
                changed = true;
            }
            if ui.checkbox(x, t!("chmod-exec")).changed() {
                changed = true;
            }
        });
    });
    changed
}
