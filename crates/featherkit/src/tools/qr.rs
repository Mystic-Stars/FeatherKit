//! QR Code Generator with live native Bitmap preview and PNG export.

use std::fs;

use cpui::{Bitmap, Color, FileDialog, IconName, Ui, t};
use featherkit_core::encode::qr::{QrEcLevel, QrImage, encode_rgba_png, generate_qr};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the QR Code Generator tool.
pub struct QrTool {
    text: String,
    ec: QrEcLevel,
    size_px: u32,
    margin: u32,
    qr_image: Option<QrImage>,
    bitmap: Option<Bitmap>,
    error: Option<String>,
    dirty: bool,
}

impl Default for QrTool {
    fn default() -> Self {
        let mut tool = Self {
            text: "https://cpui.io".to_owned(),
            ec: QrEcLevel::Medium,
            size_px: 320,
            margin: 2,
            qr_image: None,
            bitmap: None,
            error: None,
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl QrTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.text.is_empty() {
            self.qr_image = None;
            self.bitmap = None;
            return;
        }
        match generate_qr(&self.text, self.ec, self.size_px, self.margin) {
            Ok(img) => {
                self.bitmap = Bitmap::from_rgba(img.size, img.size, img.rgba.clone());
                self.qr_image = Some(img);
            }
            Err(err) => {
                self.qr_image = None;
                self.bitmap = None;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for QrTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let save_key = ("qr", "save-png");
        if let Some(paths) = ui.file_dialog_result(save_key)
            && let Some(path) = paths.first()
            && let Some(ref img) = self.qr_image
        {
            match encode_rgba_png(img.size, img.size, &img.rgba)
                .map_err(|e| std::io::Error::other(e.to_string()))
                .and_then(|png_bytes| fs::write(path, png_bytes))
            {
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

        w::group(ui, |ui| {
            w::option_row(ui, IconName::Shield, t!("qr-ec"), None::<&str>, |ui| {
                let levels = [
                    (QrEcLevel::Low, t!("qr-ec-l")),
                    (QrEcLevel::Medium, t!("qr-ec-m")),
                    (QrEcLevel::Quartile, t!("qr-ec-q")),
                    (QrEcLevel::High, t!("qr-ec-h")),
                ];
                if ui.select(&mut self.ec, &levels).w(180).changed() {
                    self.dirty = true;
                }
            });
            w::option_row(ui, IconName::Expand, t!("qr-size"), None::<&str>, |ui| {
                if ui
                    .slider(&mut self.size_px, 128..=1024)
                    .step(32)
                    .w(180)
                    .changed()
                {
                    self.dirty = true;
                }
                ui.text(format_args!("{} px", self.size_px))
                    .text_sm()
                    .muted()
                    .w(56);
            });
            w::option_row(ui, IconName::Format, t!("qr-margin"), None::<&str>, |ui| {
                if ui.number_input(&mut self.margin, 0..=8).w(110).changed() {
                    self.dirty = true;
                }
            });
        });

        let spec = w::IoSpec::new("qr-text").allow_open(true).allow_swap(false);
        if w::input_panel(ui, &spec, t!("qr-content"), &mut self.text, 4) {
            self.dirty = true;
        }

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if let Some(ref bmp) = self.bitmap {
            let preview_side = (self.size_px as f32).clamp(160.0, 320.0);
            let panel_bg = crate::theme::group_bg(&ui.theme());
            ui.column()
                .w_fill()
                .p(20)
                .gap(14)
                .center()
                .bg(panel_bg)
                .rounded(crate::theme::RADIUS_PANEL)
                .children(|ui| {
                    // Fixed crisp white backing so dark theme never breaks QR scanner contrast
                    ui.column()
                        .p(8)
                        .bg(Color::hex(0xffffff))
                        .rounded_md()
                        .children(|ui| {
                            ui.image(bmp).size(preview_side, preview_side);
                        });
                    if let Some(ref img) = self.qr_image {
                        ui.row().gap(8).items_center().children(|ui| {
                            ui.badge(format!("{} × {} px", img.size, img.size));
                            ui.badge(format!("{}×{} modules", img.modules, img.modules));
                            if ui
                                .button(t!("qr-save-png"))
                                .primary()
                                .small()
                                .icon(IconName::Save)
                                .clicked()
                            {
                                let dialog = FileDialog::save_file()
                                    .file_name("qrcode.png")
                                    .filter("PNG Image", &["png"]);
                                ui.show_file_dialog(save_key, dialog);
                            }
                        });
                    }
                });
        } else {
            let panel_bg = crate::theme::group_bg(&ui.theme());
            ui.column()
                .w_fill()
                .py(32)
                .center()
                .bg(panel_bg)
                .rounded(crate::theme::RADIUS_PANEL)
                .children(|ui| {
                    ui.empty(t!("qr-empty")).icon(IconName::Smartphone);
                });
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.text = text.to_owned();
        self.dirty = true;
    }
}
