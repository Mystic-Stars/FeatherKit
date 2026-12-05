//! Offscreen UI smoke tests rendering every page and tool in light/dark and wide/narrow layouts.

use cpui::{Context, Offscreen, Theme};
use featherkit::registry::TOOLS;
use featherkit::{FeatherKit, Page, i18n};

fn render_all_pages(width: f32, height: f32, theme: Theme) {
    let mut target = Offscreen::new(width, height, 1.0).expect("offscreen target");
    let mut ctx = Context::new(theme);
    let mut app = FeatherKit::for_test();

    // Home (with smart detection banner active)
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
    render_all_pages(1200.0, 780.0, Theme::light());
    render_all_pages(1200.0, 780.0, Theme::dark());
    render_all_pages(880.0, 620.0, Theme::light());
}
