//! Color vision deficiency (color blindness) simulator for PNG images and single colors.

use std::fs;
use std::path::PathBuf;

use cpui::{Bitmap, Color, FileDialog, IconName, Ui, t};
use featherkit_core::encode::qr::encode_rgba_png;
use featherkit_core::graphic::color::{Rgba8, parse_color};
use featherkit_core::graphic::color_blindness::{
    ColorBlindnessKind, RgbaImage, decode_png_rgba, sample_test_chart, simulate_color,
    simulate_image,
};

use crate::i18n;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Color Blindness Simulator tool.
pub struct ColorBlindnessTool {
    kind: ColorBlindnessKind,
    source: RgbaImage,
    simulated: RgbaImage,
    orig_bmp: Option<Bitmap>,
    sim_bmp: Option<Bitmap>,
    color_input: String,
    orig_color: Rgba8,
    sim_color: Rgba8,
    sim_hex: String,
    error: Option<String>,
    dirty: bool,
}

impl Default for ColorBlindnessTool {
    fn default() -> Self {
        let source = sample_test_chart(420, 220);
        let orig_color = Rgba8::new(220, 38, 38, 255);
        let mut tool = Self {
            kind: ColorBlindnessKind::Deuteranopia,
            orig_bmp: Bitmap::from_rgba(source.width, source.height, source.rgba.clone()),
            simulated: source.clone(),
            source,
            sim_bmp: None,
            color_input: orig_color.hex(),
            orig_color,
            sim_color: orig_color,
            sim_hex: orig_color.hex(),
            error: None,
            dirty: false,
        };
        tool.recompute_simulation();
        tool
    }
}

impl ColorBlindnessTool {
    fn recompute_simulation(&mut self) {
        self.simulated = simulate_image(&self.source, self.kind);
        self.sim_bmp = Bitmap::from_rgba(
            self.simulated.width,
            self.simulated.height,
            self.simulated.rgba.clone(),
        );
        self.sim_color = simulate_color(self.orig_color, self.kind);
        self.sim_hex = self.sim_color.hex();
    }

    fn load_png_file(&mut self, path: &PathBuf) {
        self.error = None;
        match fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| decode_png_rgba(&bytes).map_err(|e| e.to_string()))
        {
            Ok(img) => {
                self.orig_bmp = Bitmap::from_rgba(img.width, img.height, img.rgba.clone());
                self.source = img;
                self.recompute_simulation();
            }
            Err(err) => {
                self.error = Some(err);
            }
        }
    }
}

fn kind_label_id(kind: ColorBlindnessKind) -> &'static str {
    match kind {
        ColorBlindnessKind::Protanopia => "cb-kind-protanopia",
        ColorBlindnessKind::Protanomaly => "cb-kind-protanomaly",
        ColorBlindnessKind::Deuteranopia => "cb-kind-deuteranopia",
        ColorBlindnessKind::Deuteranomaly => "cb-kind-deuteranomaly",
        ColorBlindnessKind::Tritanopia => "cb-kind-tritanopia",
        ColorBlindnessKind::Tritanomaly => "cb-kind-tritanomaly",
        ColorBlindnessKind::Achromatopsia => "cb-kind-achromatopsia",
    }
}

fn rgba_to_cpui(c: Rgba8) -> Color {
    let (r, g, b, a) = c.to_f32();
    Color { r, g, b, a }
}

impl Tool for ColorBlindnessTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let open_key = ("color-blindness", "open-png");
        let save_key = ("color-blindness", "save-png");

        if let Some(paths) = ui.file_dialog_result(open_key)
            && let Some(path) = paths.first().cloned()
        {
            self.load_png_file(&path);
        }
        if let Some(paths) = ui.file_dialog_result(save_key)
            && let Some(path) = paths.first()
        {
            match encode_rgba_png(
                self.simulated.width,
                self.simulated.height,
                &self.simulated.rgba,
            )
            .map_err(|e| std::io::Error::other(e.to_string()))
            .and_then(|bytes| fs::write(path, bytes))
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

        w::toolbar(
            ui,
            self,
            |ui, this| {
                w::inline_field(ui, IconName::Eye, t!("cb-kind"), |ui| {
                    let opts: Vec<(ColorBlindnessKind, _)> = ColorBlindnessKind::ALL
                        .iter()
                        .map(|&k| (k, i18n::msg(kind_label_id(k))))
                        .collect();
                    if ui.select(&mut this.kind, &opts).w(230).changed() {
                        this.dirty = true;
                    }
                });
            },
            |ui, this| {
                if ui
                    .button(t!("cb-open-png"))
                    .outline()
                    .icon(IconName::FileOpen)
                    .clicked()
                {
                    ui.show_file_dialog(
                        open_key,
                        FileDialog::open_file().filter("PNG Image", &["png"]),
                    );
                }
                if ui
                    .button(t!("cb-reset-chart"))
                    .ghost()
                    .icon(IconName::RotateCcw)
                    .clicked()
                {
                    let chart = sample_test_chart(420, 220);
                    this.orig_bmp =
                        Bitmap::from_rgba(chart.width, chart.height, chart.rgba.clone());
                    this.source = chart;
                    this.error = None;
                    this.dirty = true;
                }
                if ui
                    .button(t!("cb-save-png"))
                    .primary()
                    .icon(IconName::Save)
                    .clicked()
                {
                    let fname = format!("simulated-{}.png", this.kind.key());
                    ui.show_file_dialog(
                        save_key,
                        FileDialog::save_file()
                            .file_name(&fname)
                            .filter("PNG Image", &["png"]),
                    );
                }
            },
        );

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        // Side-by-side (wide) or stacked (narrow) image comparison sized from measured pane width
        let width_key = ("color-blindness", "pane-w");
        let measured_w = ui.local(width_key, || 0.0_f32);
        let fallback_w = (ui.available_width() - 320.0).max(460.0);
        let pane_w = if measured_w > 120.0 {
            measured_w
        } else {
            fallback_w
        };
        let wide = pane_w >= 680.0;
        let max_w = if wide {
            ((pane_w - 12.0) * 0.5 - 24.0).clamp(180.0, 460.0)
        } else {
            (pane_w - 24.0).clamp(200.0, 520.0)
        };
        let aspect = self.source.height.max(1) as f32 / self.source.width.max(1) as f32;
        let mut draw_w = max_w;
        let mut draw_h = draw_w * aspect;
        if draw_h > 300.0 {
            draw_h = 300.0;
            draw_w = (draw_h / aspect).min(max_w);
        }

        let draw_card =
            |ui: &mut Ui<'_>, title: cpui::i18n::Message<'static>, bmp: &Option<Bitmap>| {
                let panel_bg = crate::theme::group_bg(&ui.theme());
                ui.column().w_fill().gap(6).children(|ui| {
                    w::block_title(ui, title);
                    ui.column()
                        .w_fill()
                        .p(12)
                        .center()
                        .bg(panel_bg)
                        .rounded(crate::theme::RADIUS_PANEL)
                        .children(|ui| {
                            if let Some(b) = bmp {
                                ui.image(b).size(draw_w, draw_h);
                            }
                        });
                });
            };

        let (_, area_resp) = ui.column().w_fill().children_with_response(|ui| {
            if wide {
                ui.row().w_fill().gap(12).items_start().children(|ui| {
                    ui.column().w_fill().children(|ui| {
                        draw_card(ui, t!("cb-original"), &self.orig_bmp);
                    });
                    ui.column().w_fill().children(|ui| {
                        draw_card(ui, t!("cb-simulated"), &self.sim_bmp);
                    });
                });
            } else {
                ui.column().w_fill().gap(12).children(|ui| {
                    draw_card(ui, t!("cb-original"), &self.orig_bmp);
                    draw_card(ui, t!("cb-simulated"), &self.sim_bmp);
                });
            }
        });
        let actual_w = area_resp.rect().w;
        if actual_w > 120.0 && (actual_w - measured_w).abs() > 1.0 {
            ui.local_mut(width_key, || 0.0_f32, |w| *w = actual_w);
            ui.request_repaint();
        }

        // Single-color simulation comparison
        let orig_hex = self.orig_color.hex();
        let muted_fg = ui.theme().muted_foreground;
        w::group_section(ui, t!("cb-palette-section"), |ui| {
            w::option_row(
                ui,
                IconName::Palette,
                t!("cb-palette-input"),
                None::<&str>,
                |ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.row()
                            .size(24, 24)
                            .rounded(6)
                            .bg(rgba_to_cpui(self.orig_color))
                            .bordered()
                            .children(|_| {});
                        ui.icon(IconName::ArrowRight).size(14).text_color(muted_fg);
                        ui.row()
                            .size(24, 24)
                            .rounded(6)
                            .bg(rgba_to_cpui(self.sim_color))
                            .bordered()
                            .children(|_| {});
                        if ui
                            .text_input(&mut self.color_input)
                            .placeholder("#DC2626")
                            .w(150)
                            .changed()
                            && let Ok(parsed) = parse_color(&self.color_input)
                        {
                            self.orig_color = parsed;
                            self.dirty = true;
                        }
                    });
                },
            );
            w::value_row(ui, t!("cb-palette-orig"), &orig_hex);
            w::value_row(ui, t!("cb-palette-sim"), &self.sim_hex);
        });

        if self.dirty {
            self.recompute_simulation();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        if let Ok(parsed) = parse_color(text) {
            self.orig_color = parsed;
            self.color_input = parsed.hex();
            self.dirty = true;
        }
    }

    fn files_dropped(&mut self, paths: &[PathBuf]) -> bool {
        let Some(first) = paths.first() else {
            return false;
        };
        self.load_png_file(first);
        true
    }

    fn output_text(&self) -> Option<&str> {
        Some(self.sim_hex.as_str())
    }
}
