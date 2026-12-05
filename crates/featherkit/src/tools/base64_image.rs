//! Base64 Image Encoder / Decoder with native PNG/JPEG preview and file drag-drop.

use std::fs;
use std::path::PathBuf;

use cpui::{Bitmap, FileDialog, IconName, Ui, t};
use featherkit_core::encode::base64_image::{
    DecodedImage, ImageFormat, decode_image_base64, encode_image_base64,
};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ImageTab {
    #[default]
    FileToBase64,
    Base64ToImage,
}

/// UI state for the Base64 Image tool.
pub struct Base64ImageTool {
    tab: ImageTab,
    // File -> Base64
    with_data_uri: bool,
    source_bytes: Vec<u8>,
    source_name: Option<String>,
    encoded_b64: String,
    encoded_format: Option<ImageFormat>,
    encode_dirty: bool,
    // Base64 -> Image
    b64_input: String,
    decoded: Option<DecodedImage>,
    preview_bitmap: Option<Bitmap>,
    decode_error: Option<String>,
    decode_dirty: bool,
}

impl Default for Base64ImageTool {
    fn default() -> Self {
        Self {
            tab: ImageTab::FileToBase64,
            with_data_uri: true,
            source_bytes: Vec::new(),
            source_name: None,
            encoded_b64: String::new(),
            encoded_format: None,
            encode_dirty: false,
            b64_input: String::new(),
            decoded: None,
            preview_bitmap: None,
            decode_error: None,
            decode_dirty: false,
        }
    }
}

impl Base64ImageTool {
    fn load_file(&mut self, path: PathBuf) {
        match fs::read(&path) {
            Ok(bytes) => {
                self.source_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(ToOwned::to_owned);
                self.source_bytes = bytes;
                self.tab = ImageTab::FileToBase64;
                self.encode_dirty = true;
            }
            Err(err) => {
                self.decode_error = Some(err.to_string());
            }
        }
    }

    fn recompute_encode(&mut self) {
        if self.source_bytes.is_empty() {
            self.encoded_b64.clear();
            self.encoded_format = None;
            return;
        }
        let (b64, fmt) = encode_image_base64(&self.source_bytes, self.with_data_uri);
        self.encoded_b64 = b64;
        self.encoded_format = Some(fmt);
    }

    fn recompute_decode(&mut self) {
        self.decode_error = None;
        self.preview_bitmap = None;
        if self.b64_input.trim().is_empty() {
            self.decoded = None;
            return;
        }
        match decode_image_base64(&self.b64_input) {
            Ok(dec) => {
                self.preview_bitmap = match dec.format {
                    ImageFormat::Png => Bitmap::from_png(&dec.bytes).ok(),
                    ImageFormat::Jpeg => Bitmap::from_jpeg(&dec.bytes).ok(),
                    _ => None,
                };
                self.decoded = Some(dec);
            }
            Err(err) => {
                self.decoded = None;
                self.decode_error = Some(err.to_string());
            }
        }
    }
}

impl Tool for Base64ImageTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let open_key = ("b64img", "open");
        let save_key = ("b64img", "save-img");

        if let Some(paths) = ui.file_dialog_result(open_key)
            && let Some(path) = paths.first()
        {
            self.load_file(path.clone());
        }

        if let Some(paths) = ui.file_dialog_result(save_key)
            && let Some(path) = paths.first()
            && let Some(ref dec) = self.decoded
        {
            match fs::write(path, &dec.bytes) {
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

        let tabs = [
            (ImageTab::FileToBase64, t!("b64img-tab-to-b64")),
            (ImageTab::Base64ToImage, t!("b64img-tab-to-img")),
        ];
        ui.tabs(&mut self.tab, &tabs).line();

        match self.tab {
            ImageTab::FileToBase64 => {
                w::group(ui, |ui| {
                    w::option_row(
                        ui,
                        IconName::Link,
                        t!("b64img-data-uri"),
                        Some(t!("b64img-data-uri-desc")),
                        |ui| {
                            if ui.switch(&mut self.with_data_uri, "").changed() {
                                self.encode_dirty = true;
                            }
                        },
                    );
                });

                let panel_bg = crate::theme::group_bg(&ui.theme());
                ui.row()
                    .w_fill()
                    .p(16)
                    .gap(12)
                    .items_center()
                    .bg(panel_bg)
                    .rounded(crate::theme::RADIUS_PANEL)
                    .children(|ui| {
                        if ui
                            .button(t!("b64img-pick-image"))
                            .primary()
                            .icon(IconName::FileImage)
                            .clicked()
                        {
                            let dialog = FileDialog::open_file().filter(
                                "Images",
                                &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "ico"],
                            );
                            ui.show_file_dialog(open_key, dialog);
                        }
                        if let Some(ref name) = self.source_name {
                            ui.text(name).font_medium();
                            if let Some(fmt) = self.encoded_format {
                                ui.badge(fmt.mime()).primary();
                            }
                            ui.badge(w::format_byte_size(self.source_bytes.len()));
                        } else {
                            ui.text(t!("b64img-drop-hint")).text_sm().muted();
                        }
                    });

                let out_spec = w::IoSpec::new("b64img-out").save_name("image-base64.txt");
                w::output_panel(
                    ui,
                    &out_spec,
                    t!("common-output"),
                    &self.encoded_b64,
                    None,
                    10,
                );
            }
            ImageTab::Base64ToImage => {
                let in_spec = w::IoSpec::new("b64img-in")
                    .allow_open(true)
                    .allow_swap(false);
                if w::input_panel(ui, &in_spec, t!("common-input"), &mut self.b64_input, 6) {
                    self.decode_dirty = true;
                }

                if let Some(ref err) = self.decode_error {
                    ui.alert(err).title(t!("common-error")).danger();
                } else if let Some(ref dec) = self.decoded {
                    let panel_bg = crate::theme::group_bg(&ui.theme());
                    ui.column()
                        .w_fill()
                        .p(16)
                        .gap(12)
                        .bg(panel_bg)
                        .rounded(crate::theme::RADIUS_PANEL)
                        .children(|ui| {
                            ui.row()
                                .w_fill()
                                .items_center()
                                .justify_between()
                                .gap(8)
                                .children(|ui| {
                                    ui.flow().gap(8).children(|ui| {
                                        ui.badge(&dec.mime).primary();
                                        if let Some((bw, bh)) = dec.dimensions {
                                            ui.badge(format!("{bw} × {bh}"));
                                        }
                                        ui.badge(w::format_byte_size(dec.bytes.len()));
                                    });
                                    if ui
                                        .button(t!("b64img-save-image"))
                                        .primary()
                                        .small()
                                        .icon(IconName::Save)
                                        .clicked()
                                    {
                                        let ext = dec.format.extension();
                                        let dialog = FileDialog::save_file()
                                            .file_name(format!("decoded.{ext}"));
                                        ui.show_file_dialog(save_key, dialog);
                                    }
                                });

                            if let Some(ref bmp) = self.preview_bitmap {
                                let (bw, bh) = bmp.size();
                                let max_side = 360.0f32;
                                let scale = (max_side / (bw.max(bh).max(1) as f32)).min(1.0);
                                let draw_w = (bw as f32 * scale).max(24.0);
                                let draw_h = (bh as f32 * scale).max(24.0);
                                ui.row().w_fill().center().py(8).children(|ui| {
                                    ui.image(bmp).size(draw_w, draw_h);
                                });
                            } else {
                                ui.alert(t!("b64img-no-preview")).warning();
                            }
                        });
                }
            }
        }

        if self.encode_dirty {
            self.recompute_encode();
            self.encode_dirty = false;
        }
        if self.decode_dirty {
            self.recompute_decode();
            self.decode_dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.tab = ImageTab::Base64ToImage;
        self.b64_input = text.to_owned();
        self.decode_dirty = true;
    }

    fn files_dropped(&mut self, paths: &[PathBuf]) -> bool {
        if let Some(first) = paths.first() {
            self.load_file(first.clone());
            true
        } else {
            false
        }
    }

    fn output_text(&self) -> Option<&str> {
        (!self.encoded_b64.is_empty()).then_some(self.encoded_b64.as_str())
    }
}
