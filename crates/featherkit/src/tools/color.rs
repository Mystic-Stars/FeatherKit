//! Color Converter with native Color Picker, WCAG contrast checker, and tint/shade ramp.

use cpui::{Color, CursorIcon, IconName, Ui, t};
use featherkit_core::graphic::color::{Rgba8, parse_color};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const SWATCH_PRESETS: [Color; 8] = [
    Color::hex(0x2563eb),
    Color::hex(0x4f46e5),
    Color::hex(0x0d9488),
    Color::hex(0x16a34a),
    Color::hex(0xeab308),
    Color::hex(0xea580c),
    Color::hex(0xe11d48),
    Color::hex(0x7c3aed),
];

/// UI state for the Color Converter tool.
pub struct ColorTool {
    picker_color: Color,
    rgba: Rgba8,
    text_input: String,
    error: Option<String>,
}

impl Default for ColorTool {
    fn default() -> Self {
        let rgba = Rgba8::new(37, 99, 235, 255);
        Self {
            picker_color: rgba_to_cpui(rgba),
            rgba,
            text_input: rgba.hex(),
            error: None,
        }
    }
}

fn rgba_to_cpui(c: Rgba8) -> Color {
    let (r, g, b, a) = c.to_f32();
    Color { r, g, b, a }
}

fn cpui_to_rgba(c: Color) -> Rgba8 {
    Rgba8::from_f32(c.r, c.g, c.b, c.a)
}

impl ColorTool {
    fn set_rgba(&mut self, rgba: Rgba8, sync_text: bool) {
        self.rgba = rgba;
        self.picker_color = rgba_to_cpui(rgba);
        self.error = None;
        if sync_text {
            self.text_input = if rgba.a == 255 {
                rgba.hex()
            } else {
                rgba.hex8()
            };
        }
    }
}

fn wcag_row(ui: &mut Ui<'_>, label: impl std::fmt::Display, fg: Rgba8, bg: Rgba8) {
    let ratio = fg.contrast_ratio(bg);
    let pass_aa = ratio >= 4.5;
    let pass_aaa = ratio >= 7.0;
    let pass_large = ratio >= 3.0;
    let grouped = w::page::enter_group_row(ui);
    let panel_bg = crate::theme::group_bg(&ui.theme());

    ui.row()
        .w_fill()
        .px(16)
        .py(10)
        .gap(12)
        .items_center()
        .when(!grouped, |r| {
            r.bg(panel_bg).rounded(crate::theme::RADIUS_PANEL)
        })
        .children(|ui| {
            // Live contrast preview chip (user-data colors)
            ui.row()
                .px(10)
                .py(4)
                .bg(rgba_to_cpui(bg))
                .bordered()
                .rounded_md()
                .children(|ui| {
                    ui.text("Aa").font_bold().text_color(rgba_to_cpui(fg));
                });
            ui.text(label).font_medium();
            ui.spacer();
            ui.text(format_args!("{ratio:.2}:1")).mono().font_semibold();
            if pass_aaa {
                ui.badge("AAA").success();
            } else if pass_aa {
                ui.badge("AA").success();
            } else if pass_large {
                ui.badge(t!("color-wcag-aa-large")).warning();
            } else {
                ui.badge(t!("color-wcag-fail")).danger();
            }
        });
}

impl Tool for ColorTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::group(ui, |ui| {
            w::option_row(
                ui,
                IconName::Palette,
                t!("color-picker-label"),
                None::<&str>,
                |ui| {
                    if ui
                        .color_picker(&mut self.picker_color)
                        .alpha()
                        .presets(&SWATCH_PRESETS)
                        .changed()
                    {
                        self.set_rgba(cpui_to_rgba(self.picker_color), true);
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Pipette,
                t!("color-input-label"),
                None::<&str>,
                |ui| {
                    if ui
                        .text_input(&mut self.text_input)
                        .placeholder(t!("color-input-placeholder"))
                        .w(280)
                        .changed()
                    {
                        if self.text_input.trim().is_empty() {
                            self.error = None;
                        } else {
                            match parse_color(&self.text_input) {
                                Ok(parsed) => self.set_rgba(parsed, false),
                                Err(err) => self.error = Some(err.to_string()),
                            }
                        }
                    }
                },
            );
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        // Swatch preview bar (user-data color)
        let preview_color = rgba_to_cpui(self.rgba);
        ui.row()
            .w_fill()
            .h(56)
            .bg(preview_color)
            .bordered()
            .rounded_lg()
            .children(|_| {});

        // All converted formats
        w::group_section(ui, t!("color-formats"), |ui| {
            w::value_row(ui, "HEX", &self.rgba.hex());
            w::value_row(ui, "HEX8", &self.rgba.hex8());
            w::value_row(ui, "RGB(A)", &self.rgba.rgb_css());
            w::value_row(ui, "HSL(A)", &self.rgba.hsl_css());
            w::value_row(ui, "HSV", &self.rgba.hsv_string());
            w::value_row(ui, "CMYK", &self.rgba.cmyk_string());
            w::value_row(ui, "0xAARRGGBB", &self.rgba.argb_hex());
        });

        // WCAG contrast against white and black
        w::group_section(ui, t!("color-contrast"), |ui| {
            wcag_row(
                ui,
                t!("color-on-white"),
                self.rgba,
                Rgba8::new(255, 255, 255, 255),
            );
            wcag_row(
                ui,
                t!("color-on-black"),
                self.rgba,
                Rgba8::new(0, 0, 0, 255),
            );
        });

        // 10-step tint/shade palette
        let shades = self.rgba.shade_ramp();
        let mut picked_shade: Option<Rgba8> = None;
        w::section(ui, t!("color-shades"), |ui| {
            ui.grid_cols(10).gap(6).children(|ui| {
                for shade in shades {
                    let hex = shade.hex();
                    let (_, resp) = ui
                        .column()
                        .w_fill()
                        .h(40)
                        .bg(rgba_to_cpui(shade))
                        .bordered()
                        .rounded_md()
                        .hover(|s| s.opacity(0.85))
                        .children_with_response(|_| {});
                    if resp.hovered() {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    ui.tooltip(&resp, &hex);
                    if resp.clicked() {
                        picked_shade = Some(shade);
                    }
                }
            });
        });

        if let Some(shade) = picked_shade {
            self.set_rgba(shade, true);
        }
    }

    fn receive(&mut self, text: &str) {
        self.text_input = text.trim().to_owned();
        if let Ok(parsed) = parse_color(&self.text_input) {
            self.set_rgba(parsed, false);
        }
    }

    fn output_text(&self) -> Option<&str> {
        (!self.text_input.is_empty()).then_some(self.text_input.as_str())
    }
}
