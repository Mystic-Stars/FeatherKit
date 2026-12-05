//! Input/Output split panels, dynamic textarea sizing, and monospace read-only view.

use std::fmt::Display;
use std::fs;

use cpui::{FileDialog, IconName, Ui, t};

use crate::widgets::page::format_byte_size;

/// Threshold above which read-only textarea preview is truncated to keep frames fast.
const PREVIEW_MAX_BYTES: usize = 64 * 1024;

/// Configuration for [`io_split`], [`input_panel`], and [`output_panel`].
#[derive(Debug, Clone, Copy)]
pub struct IoSpec<'a> {
    /// Unique tool key used to namespace file dialog IDs.
    pub key: &'a str,
    /// Optional custom save file name (e.g. `"output.json"`).
    pub save_name: &'a str,
    /// Optional file filter `(description, extensions)`.
    pub filter: Option<(&'a str, &'a [&'a str])>,
    /// Whether to show the swap button between input and output.
    pub allow_swap: bool,
    /// Whether to show the open-file button on the input toolbar.
    pub allow_open: bool,
    /// Whether to show the save-file button on the output toolbar.
    pub allow_save: bool,
    /// Vertical space reserved for header & options when computing textarea rows.
    pub reserved_px: f32,
}

impl<'a> IoSpec<'a> {
    /// Creates a standard I/O spec with open, save, and swap enabled.
    pub const fn new(key: &'a str) -> Self {
        Self {
            key,
            save_name: "output.txt",
            filter: None,
            allow_swap: true,
            allow_open: true,
            allow_save: true,
            reserved_px: 340.0,
        }
    }

    pub const fn save_name(mut self, name: &'a str) -> Self {
        self.save_name = name;
        self
    }

    pub const fn filter(mut self, name: &'a str, exts: &'a [&'a str]) -> Self {
        self.filter = Some((name, exts));
        self
    }

    pub const fn allow_swap(mut self, allow: bool) -> Self {
        self.allow_swap = allow;
        self
    }

    pub const fn allow_open(mut self, allow: bool) -> Self {
        self.allow_open = allow;
        self
    }

    pub const fn allow_save(mut self, allow: bool) -> Self {
        self.allow_save = allow;
        self
    }

    pub const fn reserved_px(mut self, px: f32) -> Self {
        self.reserved_px = px;
        self
    }
}

/// Interaction results reported by [`io_split`].
#[derive(Debug, Clone, Copy, Default)]
pub struct IoEvents {
    /// Input text changed via typing, paste, open file, or clear.
    pub input_changed: bool,
    /// User clicked the swap button.
    pub swap: bool,
}

/// Computes an appropriate multiline textarea row count from the current window height.
pub fn fill_rows(ui: &Ui<'_>, reserved_px: f32) -> u32 {
    let (_, win_h) = ui.window_size();
    let font_size = ui.theme().font_size.max(12.0);
    let line_h = font_size * 1.48;
    let avail = (win_h - reserved_px).max(line_h * 6.0);
    ((avail / line_h) as u32).clamp(6, 48)
}

/// Renders an editable input panel with Paste, Open File, and Clear toolbar buttons.
pub fn input_panel(
    ui: &mut Ui<'_>,
    spec: &IoSpec<'_>,
    title: impl Display,
    value: &mut String,
    rows: u32,
) -> bool {
    let mut changed = false;
    let open_key = (spec.key, "open");

    if let Some(paths) = ui.file_dialog_result(open_key)
        && let Some(path) = paths.first()
    {
        match fs::read_to_string(path) {
            Ok(text) => {
                *value = text;
                changed = true;
            }
            Err(err) => {
                ui.toast(t!("common-read-error"))
                    .danger()
                    .description(err.to_string());
            }
        }
    }

    ui.column().w_fill().gap(6).children(|ui| {
        ui.row().w_fill().items_center().gap(4).children(|ui| {
            ui.text(title).font_semibold();
            ui.spacer();
            if ui
                .button(t!("common-paste"))
                .ghost()
                .small()
                .icon(IconName::Clipboard)
                .tooltip(t!("common-paste"))
                .clicked()
                && let Some(clip) = ui.clipboard_text()
            {
                *value = clip;
                changed = true;
            }
            if spec.allow_open
                && ui
                    .button(t!("common-open-file"))
                    .ghost()
                    .small()
                    .icon(IconName::FileOpen)
                    .icon_only()
                    .tooltip(t!("common-open-file"))
                    .clicked()
            {
                let mut dialog = FileDialog::open_file();
                if let Some((name, exts)) = spec.filter {
                    dialog = dialog.filter(name, exts);
                }
                ui.show_file_dialog(open_key, dialog);
            }
            if ui
                .button(t!("common-clear"))
                .ghost()
                .small()
                .icon(IconName::Eraser)
                .icon_only()
                .tooltip(t!("common-clear"))
                .disabled(value.is_empty())
                .clicked()
            {
                value.clear();
                changed = true;
            }
        });
        if ui
            .textarea(value)
            .multiline(rows)
            .placeholder(t!("common-input-placeholder"))
            .changed()
        {
            changed = true;
        }
    });

    changed
}

/// Renders a read-only output panel with Copy and Save buttons, preview truncation, and error alert.
pub fn output_panel(
    ui: &mut Ui<'_>,
    spec: &IoSpec<'_>,
    title: impl Display,
    output: &str,
    error: Option<&str>,
    rows: u32,
) {
    let save_key = (spec.key, "save");
    if let Some(paths) = ui.file_dialog_result(save_key)
        && let Some(path) = paths.first()
    {
        match fs::write(path, output) {
            Ok(()) => {
                ui.toast(t!("common-saved")).success();
            }
            Err(err) => {
                ui.toast(t!("common-save-error"))
                    .danger()
                    .description(err.to_string());
            }
        }
    }

    let (mut preview, truncated) = preview_slice(output);

    ui.column().w_fill().gap(6).children(|ui| {
        ui.row().w_fill().items_center().gap(4).children(|ui| {
            ui.text(title).font_semibold();
            ui.spacer();
            if ui
                .button(t!("common-copy"))
                .ghost()
                .small()
                .icon(IconName::Copy)
                .tooltip(t!("common-copy"))
                .disabled(output.is_empty())
                .clicked()
            {
                ui.copy_text(output);
                ui.toast(t!("common-copied")).success();
            }
            if spec.allow_save
                && ui
                    .button(t!("common-save"))
                    .ghost()
                    .small()
                    .icon(IconName::Save)
                    .icon_only()
                    .tooltip(t!("common-save"))
                    .disabled(output.is_empty())
                    .clicked()
            {
                let mut dialog = FileDialog::save_file().file_name(spec.save_name);
                if let Some((name, exts)) = spec.filter {
                    dialog = dialog.filter(name, exts);
                }
                ui.show_file_dialog(save_key, dialog);
            }
        });
        ui.textarea(&mut preview)
            .multiline(rows)
            .read_only()
            .placeholder(t!("common-output-placeholder"));
        if truncated {
            ui.alert(t!("common-large-input-warning")).warning();
        }
        if let Some(err) = error {
            ui.alert(err).title(t!("common-error")).danger();
        }
    });
}

/// Responsive side-by-side (width >= 840) or stacked (< 840) Input / Output editor split.
pub fn io_split(
    ui: &mut Ui<'_>,
    spec: IoSpec<'_>,
    input: &mut String,
    output: &str,
    error: Option<&str>,
) -> IoEvents {
    let mut ev = IoEvents::default();
    let wide = ui.available_width() >= 840.0;
    let rows = if wide {
        fill_rows(ui, spec.reserved_px)
    } else {
        (fill_rows(ui, spec.reserved_px) / 2).clamp(6, 18)
    };

    if wide {
        ui.row().w_fill().gap(12).items_start().children(|ui| {
            ui.column().w_fill().children(|ui| {
                ev.input_changed = input_panel(ui, &spec, t!("common-input"), input, rows);
            });
            if spec.allow_swap {
                ui.column().pt(34).children(|ui| {
                    if ui
                        .button(t!("common-swap"))
                        .outline()
                        .small()
                        .icon(IconName::ArrowLeftRight)
                        .icon_only()
                        .tooltip(t!("common-swap"))
                        .disabled(output.is_empty())
                        .clicked()
                    {
                        ev.swap = true;
                    }
                });
            }
            ui.column().w_fill().children(|ui| {
                output_panel(ui, &spec, t!("common-output"), output, error, rows);
            });
        });
    } else {
        ui.column().w_fill().gap(12).children(|ui| {
            ev.input_changed = input_panel(ui, &spec, t!("common-input"), input, rows);
            if spec.allow_swap {
                ui.row().w_fill().justify_center().children(|ui| {
                    if ui
                        .button(t!("common-swap"))
                        .outline()
                        .small()
                        .icon(IconName::ArrowLeftRight)
                        .tooltip(t!("common-swap"))
                        .disabled(output.is_empty())
                        .clicked()
                    {
                        ev.swap = true;
                    }
                });
            }
            output_panel(ui, &spec, t!("common-output"), output, error, rows);
        });
    }

    ev
}

/// Renders selectable monospaced text inside a bordered scrollable surface card.
pub fn mono_view(ui: &mut Ui<'_>, text: &str, height: f32) {
    ui.scroll()
        .w_fill()
        .h(height)
        .p(12)
        .bg_surface()
        .bordered()
        .rounded_lg()
        .children(|ui| {
            ui.text(text).mono().text_sm().selectable();
        });
}

/// Renders compact status badges showing validity, byte size, and line count.
pub fn status_badges(ui: &mut Ui<'_>, valid: Option<bool>, text: &str) {
    let lines = if text.is_empty() {
        0
    } else {
        text.lines().count()
    };
    let size = format_byte_size(text.len());
    ui.row().w_fill().gap(8).items_center().children(|ui| {
        if let Some(is_valid) = valid {
            if is_valid {
                ui.badge(t!("common-valid")).success().icon(IconName::Check);
            } else {
                ui.badge(t!("common-invalid"))
                    .danger()
                    .icon(IconName::Error);
            }
        }
        ui.badge(t!("common-bytes", size = size));
        ui.badge(t!("common-lines", count = lines));
    });
}

fn preview_slice(full: &str) -> (String, bool) {
    if full.len() <= PREVIEW_MAX_BYTES {
        return (full.to_owned(), false);
    }
    let mut end = PREVIEW_MAX_BYTES;
    while end > 0 && !full.is_char_boundary(end) {
        end -= 1;
    }
    (full[..end].to_owned(), true)
}
