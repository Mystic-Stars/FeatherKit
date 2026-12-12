//! Input/Output split panels, viewport-fitted textarea sizing, and monospace read-only view.

use std::fmt::Display;
use std::fs;

use cpui::{FileDialog, IconName, Ui, t};

use crate::widgets::fit::fit_rows;
use crate::widgets::page::{block_title, format_byte_size};

/// Threshold above which read-only textarea preview is truncated to keep frames fast.
const PREVIEW_MAX_BYTES: usize = 64 * 1024;
/// Height of every panel header row, so side-by-side panels and the swap button line up.
const PANEL_HEADER_H: f32 = 28.0;
/// Gap between a panel header and its body.
const PANEL_GAP: f32 = 6.0;
/// Width from which input and output sit side by side.
pub const WIDE_BREAKPOINT: f32 = 840.0;

/// Configuration for [`io_split`], [`input_panel`], and [`output_panel`].
#[derive(Debug, Clone, Copy)]
pub struct IoSpec<'a> {
    /// Unique tool key used to namespace file dialog IDs and remembered layout.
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
    /// Whether the output header shows byte size and line count.
    pub stats: bool,
    /// Whether the output header shows a valid / invalid badge.
    pub validity: bool,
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
            stats: false,
            validity: false,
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

    /// Shows byte size and line count of the output in its header.
    pub const fn stats(mut self, show: bool) -> Self {
        self.stats = show;
        self
    }

    /// Shows a valid / invalid badge in the output header (invalid while an error is shown).
    pub const fn validity(mut self, show: bool) -> Self {
        self.validity = show;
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

/// Renders a fixed-height panel header row: block title, optional inline status, then actions.
pub fn panel_header(
    ui: &mut Ui<'_>,
    title: impl Display,
    status: impl FnOnce(&mut Ui<'_>),
    actions: impl FnOnce(&mut Ui<'_>),
) {
    ui.row()
        .w_fill()
        .h(PANEL_HEADER_H)
        .items_center()
        .gap(8)
        .children(|ui| {
            block_title(ui, title);
            ui.row().w_fill().gap(6).items_center().children(status);
            ui.row().gap(2).items_center().children(actions);
        });
}

/// Renders compact inline output status: optional validity badge, then `size · lines`.
pub fn status_line(ui: &mut Ui<'_>, valid: Option<bool>, text: Option<&str>) {
    match valid {
        Some(true) => {
            ui.badge(t!("common-valid")).success().icon(IconName::Check);
        }
        Some(false) => {
            ui.badge(t!("common-invalid"))
                .danger()
                .icon(IconName::Error);
        }
        None => {}
    }
    if let Some(text) = text.filter(|s| !s.is_empty()) {
        let size = format_byte_size(text.len());
        let lines = text.lines().count();
        ui.text(format_args!(
            "{} · {}",
            t!("common-bytes", size = size),
            t!("common-lines", count = lines)
        ))
        .text_sm()
        .muted()
        .truncate();
    }
}

/// Each panel keeps its own display preference without changing the underlying text.
fn wrap_toggle(ui: &mut Ui<'_>) -> bool {
    let mut wrap = ui.local("wrap", || true);
    let label = t!("common-wrap-lines");
    if ui
        .toggle(&mut wrap, &label)
        .small()
        .icon(IconName::ReturnKey)
        .icon_only()
        .tooltip(&label)
        .changed()
    {
        ui.local_mut("wrap", || true, |state| *state = wrap);
    }
    wrap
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

    ui.column().w_fill().gap(PANEL_GAP).children(|ui| {
        let mut wrap = true;
        panel_header(
            ui,
            &title,
            |_| {},
            |ui| {
                wrap = wrap_toggle(ui);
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
            },
        );
        if ui
            .textarea(value)
            .multiline(rows)
            .mono()
            .when(!wrap, |editor| editor.no_wrap())
            .aria_label(title)
            .placeholder(t!("common-input-placeholder"))
            .changed()
        {
            changed = true;
        }
    });

    changed
}

/// Renders a read-only output panel with Copy and Save buttons, inline status, preview
/// truncation, and an error alert.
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
    let has_result = !output.is_empty() || error.is_some();
    let valid = (spec.validity && has_result).then_some(error.is_none());
    let stats = spec.stats.then_some(output);

    ui.column().w_fill().gap(PANEL_GAP).children(|ui| {
        let mut wrap = true;
        panel_header(
            ui,
            &title,
            |ui| status_line(ui, valid, stats),
            |ui| {
                wrap = wrap_toggle(ui);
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
            },
        );
        ui.textarea(&mut preview)
            .multiline(rows)
            .mono()
            .when(!wrap, |editor| editor.no_wrap())
            .aria_label(title)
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

/// Responsive side-by-side (wide) or stacked (narrow) Input / Output editor split whose text
/// areas grow to fill the visible tool area.
pub fn io_split(
    ui: &mut Ui<'_>,
    spec: IoSpec<'_>,
    input: &mut String,
    output: &str,
    error: Option<&str>,
) -> IoEvents {
    let mut ev = IoEvents::default();
    let wide = ui.available_width() >= WIDE_BREAKPOINT;
    let panels = if wide { 1 } else { 2 };

    fit_rows(
        ui,
        spec.key,
        panels,
        if wide { 8 } else { 5 },
        |ui, rows| {
            if wide {
                ui.row().w_fill().gap(12).items_start().children(|ui| {
                    ui.column().w_fill().children(|ui| {
                        ev.input_changed = input_panel(ui, &spec, t!("common-input"), input, rows);
                    });
                    if spec.allow_swap {
                        ui.column()
                            .pt(PANEL_HEADER_H + PANEL_GAP)
                            .children(|ui| swap_button(ui, output, true, &mut ev));
                    }
                    ui.column().w_fill().children(|ui| {
                        output_panel(ui, &spec, t!("common-output"), output, error, rows);
                    });
                });
            } else {
                ui.column().w_fill().gap(8).children(|ui| {
                    ev.input_changed = input_panel(ui, &spec, t!("common-input"), input, rows);
                    if spec.allow_swap {
                        ui.row()
                            .w_fill()
                            .justify_center()
                            .children(|ui| swap_button(ui, output, false, &mut ev));
                    }
                    output_panel(ui, &spec, t!("common-output"), output, error, rows);
                });
            }
        },
    );

    ev
}

fn swap_button(ui: &mut Ui<'_>, output: &str, icon_only: bool, ev: &mut IoEvents) {
    if ui
        .button(t!("common-swap"))
        .outline()
        .small()
        .icon(IconName::ArrowLeftRight)
        .when(icon_only, |b| b.icon_only())
        .tooltip(t!("common-swap"))
        .disabled(output.is_empty())
        .clicked()
    {
        ev.swap = true;
    }
}

/// Renders selectable monospaced text inside a bordered scrollable surface card.
pub fn mono_view(ui: &mut Ui<'_>, text: &str, height: f32) {
    let panel_bg = crate::theme::group_bg(&ui.theme());
    ui.scroll()
        .w_fill()
        .h(height)
        .p(12)
        .bg(panel_bg)
        .rounded(crate::theme::RADIUS_PANEL)
        .children(|ui| {
            ui.text(text).mono().text_sm().selectable();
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
