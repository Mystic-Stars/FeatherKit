//! Offscreen UI smoke tests and optional visual screenshot capture (`FEATHERKIT_SCREENSHOTS=1`).

use std::fs;
use std::path::Path;

use cpui::{Appearance, Context, Offscreen, Theme};
use featherkit::registry::{TOOLS, ToolId};
use featherkit::settings::AppearancePref;
use featherkit::{FeatherKit, Page, i18n, theme};
use featherkit_core::encode::qr::encode_rgba_png;

fn render_all_pages(width: f32, height: f32, appearance: AppearancePref) {
    let mut app = FeatherKit::for_test();
    app.settings_mut().appearance = appearance;
    let (light, dark) = theme::build_themes(app.settings());
    let mut target = Offscreen::new(width, height, 1.0).expect("offscreen target");
    let mut ctx = Context::new(light);
    ctx.set_themes(light, dark);
    ctx.set_appearance(Appearance::from(appearance));

    // Home (with smart detection banner active)
    app.settings_mut().smart_detect = true;
    assert!(app.detect_text(r#"{"featherkit": true, "tools": 26}"#));
    app.set_page(Page::Home);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }

    // Settings
    app.set_page(Page::Settings);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }

    // Every registered tool
    for meta in TOOLS {
        app.set_page(Page::Tool(meta.id));
        for _ in 0..3 {
            ctx.frame(&mut target, &mut app);
        }
    }
}

#[test]
fn smoke_render_light_dark_wide_and_narrow() {
    i18n::translations().install();
    render_all_pages(1200.0, 780.0, AppearancePref::Light);
    render_all_pages(1200.0, 780.0, AppearancePref::Dark);
    render_all_pages(880.0, 620.0, AppearancePref::Light);
}

fn save_snapshot(target: &Offscreen, path: &Path) {
    let snap = target.snapshot();
    let mut rgba = Vec::with_capacity(snap.pixels.len() * 4);
    for &px in &snap.pixels {
        rgba.push(((px >> 16) & 0xff) as u8);
        rgba.push(((px >> 8) & 0xff) as u8);
        rgba.push((px & 0xff) as u8);
        rgba.push(255);
    }
    let png_bytes = encode_rgba_png(snap.width, snap.height, &rgba).expect("encode png");
    fs::write(path, png_bytes).expect("write screenshot");
}

#[test]
fn capture_visual_audit_screenshots_if_requested() {
    if std::env::var_os("FEATHERKIT_SCREENSHOTS").is_none() {
        return;
    }

    i18n::translations().install();
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    fs::create_dir_all(&out_dir).expect("create screenshots dir");

    let capture = |name: &str,
                   w: f32,
                   h: f32,
                   lang: &str,
                   pref: AppearancePref,
                   setup: &dyn Fn(&mut FeatherKit)| {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some(lang.to_owned());
        app.settings_mut().appearance = pref;
        app.settings_mut().smart_detect = true;
        app.settings_mut().favorites = vec![ToolId::JsonFormatter, ToolId::Jwt, ToolId::Color];
        app.settings_mut().recent = vec![ToolId::Base64Text, ToolId::Timestamp, ToolId::Regex];
        setup(&mut app);

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(w, h, 1.0).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::from(pref));
        for _ in 0..4 {
            ctx.frame(&mut target, &mut app);
        }
        save_snapshot(&target, &out_dir.join(name));
    };

    capture(
        "01_home_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.detect_text(r#"{"name":"FeatherKit","tools":26}"#);
            app.set_page(Page::Home);
        },
    );

    capture(
        "02_home_dark_en.png",
        1200.0,
        780.0,
        "en-US",
        AppearancePref::Dark,
        &|app| {
            app.detect_text("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig");
            app.set_page(Page::Home);
        },
    );

    capture(
        "03_json_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.open_tool_with_text(
                ToolId::JsonFormatter,
                r#"{"app":"FeatherKit","version":"0.1.0","lightweight":true,"features":["CPUI","Offline","Fast"]}"#,
            );
        },
    );

    capture(
        "04_settings_dark_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.set_page(Page::Settings);
        },
    );

    capture(
        "05_color_light_en.png",
        1200.0,
        780.0,
        "en-US",
        AppearancePref::Light,
        &|app| {
            app.open_tool_with_text(ToolId::Color, "#4F46E5");
        },
    );

    capture(
        "06_markdown_dark_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.set_page(Page::Tool(ToolId::Markdown));
        },
    );

    capture(
        "07_narrow_json_light_zh.png",
        880.0,
        620.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.open_tool_with_text(
                ToolId::JsonFormatter,
                r#"{"responsive":true,"width":880,"mode":"stacked"}"#,
            );
        },
    );
}
