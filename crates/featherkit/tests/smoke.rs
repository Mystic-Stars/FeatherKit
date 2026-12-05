//! Offscreen UI smoke tests rendering every page and tool in light and dark themes.

use cpui::{Context, Offscreen, Theme};
use featherkit::registry::TOOLS;
use featherkit::{FeatherKit, Page, i18n};

fn render_all_pages(theme: Theme) {
    let mut target = Offscreen::new(1200.0, 780.0, 1.0).expect("offscreen target");
    let mut ctx = Context::new(theme);
    let mut app = FeatherKit::for_test();

    // Home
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
fn smoke_render_light_and_dark() {
    i18n::translations().install();
    render_all_pages(Theme::light());
    render_all_pages(Theme::dark());
}
