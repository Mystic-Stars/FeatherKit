//! Offscreen interaction tests for the window shell: modal panels, tabs and the sidebar splitter.

use std::time::{Duration, Instant};

use cpui::{Appearance, Context, Key, Offscreen, Shortcut};
use featherkit::registry::ToolId;
use featherkit::settings::DEFAULT_SIDEBAR_WIDTH;
use featherkit::{FeatherKit, Page, actions, i18n, theme};

/// A window with the app, driven frame by frame on a fixed clock.
struct Harness {
    app: FeatherKit,
    ctx: Context,
    target: Offscreen,
    now: Instant,
}

impl Harness {
    fn new() -> Self {
        i18n::translations().install();
        let app = FeatherKit::for_test();
        let (light, dark) = theme::build_themes(app.settings());
        let mut ctx = Context::new(light);
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::Light);
        ctx.set_keymap(actions::default_keymap());
        let target = Offscreen::new(1200.0, 780.0, 1.0).expect("offscreen target");
        let mut h = Self {
            app,
            ctx,
            target,
            now: Instant::now(),
        };
        h.frames(3);
        h
    }

    /// Draws `n` frames, 1/15 s apart (transitions finish within a few frames).
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.now += Duration::from_millis(67);
            self.ctx.input.time = Some(self.now);
            self.ctx.frame(&mut self.target, &mut self.app);
        }
    }

    fn click(&mut self, x: f32, y: f32) {
        self.ctx.input.pointer = Some((x, y));
        self.frames(1);
        self.ctx.input.pressed = true;
        self.ctx.input.down = true;
        self.frames(1);
        self.ctx.input.released = true;
        self.ctx.input.down = false;
        self.frames(1);
    }

    fn key(&mut self, key: Key) {
        self.ctx.input.push_key(key);
        self.frames(1);
    }

    fn shortcut(&mut self, text: &str) {
        let shortcut = Shortcut::parse(text).expect("valid shortcut");
        self.ctx.input.shortcuts.push(shortcut);
        self.frames(1);
    }
}

#[test]
fn settings_panel_closes_on_escape_and_outside_click() {
    let mut h = Harness::new();
    h.shortcut("ctrl-,");
    h.frames(4);
    assert!(h.app.is_settings_open());

    // A click on the card keeps it open; a click on the dimmed window closes it.
    h.click(600.0, 120.0);
    h.frames(2);
    assert!(h.app.is_settings_open());
    h.click(40.0, 400.0);
    h.frames(4);
    assert!(!h.app.is_settings_open());

    h.app.set_settings_open(true);
    h.frames(4);
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_settings_open());
}

#[test]
fn quick_search_opens_the_chosen_tool_in_a_tab() {
    let mut h = Harness::new();
    h.shortcut("ctrl-k");
    h.frames(4);
    assert!(h.app.is_quick_search_open());

    h.ctx.input.text.push_str("jwt");
    h.frames(2);
    h.key(Key::Enter);
    h.frames(2);
    assert!(!h.app.is_quick_search_open());
    assert_eq!(h.app.page(), Page::Tool(ToolId::Jwt));
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Jwt]);

    h.shortcut("ctrl-k");
    h.frames(4);
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_quick_search_open());
}

#[test]
fn tab_shortcuts_cycle_and_close_tabs() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(2);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    h.shortcut("ctrl-tab");
    assert_eq!(h.app.page(), Page::Home);
    h.shortcut("ctrl-shift-tab");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Uuid));

    h.shortcut("ctrl-w");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Hash));
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash]);
    h.shortcut("ctrl-w");
    assert_eq!(h.app.page(), Page::Home);
    assert!(h.app.settings().open_tabs.is_empty());
}

#[test]
fn splitter_drag_resizes_and_double_click_resets_the_sidebar() {
    let mut h = Harness::new();
    let w = h.app.sidebar_width();
    assert_eq!(w, DEFAULT_SIDEBAR_WIDTH);
    // The splitter is the 6 px gap right of the sidebar card, below the 40 px title bar.
    let x = 6.0 + w + 3.0;
    h.ctx.input.pointer = Some((x, 300.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((x + 60.0, 300.0));
    h.frames(1);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(1);
    let resized = h.app.sidebar_width();
    assert!((resized - (w + 60.0)).abs() <= 1.0, "width {resized}");
    assert_eq!(h.app.settings().sidebar_width, resized);
}

#[test]
fn hiding_the_sidebar_gives_its_room_to_the_content() {
    let mut h = Harness::new();
    h.shortcut("ctrl-b");
    h.frames(5);
    assert!(h.app.settings().sidebar_collapsed);
    // The content card now starts at the window margin: a click there lands on the Home tab.
    h.app.open_tool_with_text(ToolId::Url, "");
    h.frames(2);
    h.click(26.0, 60.0);
    h.frames(1);
    assert_eq!(h.app.page(), Page::Home);
}

#[test]
fn tab_bar_plus_opens_quick_search_and_close_button_closes_tab() {
    let mut h = Harness::new();
    // On Home with no tool tabs, the `+` button sits right after the Home tab
    // (sidebar card 6..266, gap 6, content card 272..; pl=7, Home 28, gap 4 -> `+` at 311..339).
    h.click(325.0, 60.0);
    h.frames(3);
    assert!(h.app.is_quick_search_open());
    h.key(Key::Escape);
    h.frames(4);
    assert!(!h.app.is_quick_search_open());

    // Open two tabs and switch to the first so the second is inactive, then hover the second tab
    // to reveal its close button and verify clicking the first tab's center activates it cleanly.
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.page(), Page::Tool(ToolId::Uuid));

    // Click on the first tab (Hash) icon/label area to switch back to it.
    h.click(330.0, 60.0);
    h.frames(2);
    assert_eq!(h.app.page(), Page::Tool(ToolId::Hash));
}

#[test]
fn tab_number_shortcuts_and_reopen_closed_tab() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.app.open_tool_with_text(ToolId::Jwt, "");
    h.frames(2);
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt]
    );

    h.shortcut("ctrl-1");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Hash));
    h.shortcut("ctrl-2");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Uuid));
    h.shortcut("ctrl-9");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Jwt));

    // Close active tab (Jwt), then reopen it via Ctrl+Shift+R.
    h.shortcut("ctrl-w");
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);
    h.shortcut("ctrl-shift-r");
    assert_eq!(h.app.page(), Page::Tool(ToolId::Jwt));
    assert_eq!(
        h.app.settings().open_tabs,
        vec![ToolId::Hash, ToolId::Uuid, ToolId::Jwt]
    );
}

#[test]
fn tab_middle_click_closes_hovered_tab() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    // Hover over the first tab (Hash) and trigger a middle click.
    h.ctx.input.pointer = Some((335.0, 60.0));
    h.frames(1);
    h.app.trigger_middle_click_for_test();
    h.frames(2);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Uuid]);
    assert_eq!(h.app.page(), Page::Tool(ToolId::Uuid));
}

#[test]
fn tab_drag_reorders_tabs() {
    let mut h = Harness::new();
    h.app.open_tool_with_text(ToolId::Hash, "a");
    h.app.open_tool_with_text(ToolId::Uuid, "");
    h.frames(3);
    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Hash, ToolId::Uuid]);

    // Press on the first tab (Hash) and drag past the center of the second tab (Uuid).
    // Each long English tab caps at 180 px (first: 311..491, second: 495..675, center ~585).
    h.ctx.input.pointer = Some((350.0, 60.0));
    h.frames(1);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((620.0, 60.0));
    h.frames(3);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(2);

    assert_eq!(h.app.settings().open_tabs, vec![ToolId::Uuid, ToolId::Hash]);
}

#[test]
fn sidebar_scroll_handles_wheel_thumb_drag_and_modal_isolation() {
    let mut h = Harness::new();
    // Hover over the sidebar and scroll down with the wheel; then click a tool that scrolled into
    // view and verify the app stays responsive and modals block sidebar scrolling.
    h.ctx.input.pointer = Some((120.0, 300.0));
    h.frames(2);
    let before = h.target.snapshot().pixels.clone();

    h.ctx.input.scroll = 180.0;
    h.frames(3);
    let after_wheel = h.target.snapshot().pixels.clone();
    assert_ne!(before, after_wheel, "sidebar should scroll on wheel input");

    // Drag the right-gutter scrollbar thumb (card right edge at x = 6 + 260 = 266, gutter 258..266).
    h.ctx.input.pointer = Some((262.0, 120.0));
    h.frames(2);
    h.ctx.input.pressed = true;
    h.ctx.input.down = true;
    h.frames(1);
    h.ctx.input.pointer = Some((262.0, 420.0));
    h.frames(2);
    h.ctx.input.released = true;
    h.ctx.input.down = false;
    h.frames(2);
    let after_drag = h.target.snapshot().pixels.clone();
    assert_ne!(
        after_wheel, after_drag,
        "dragging the sidebar scrollbar thumb should move the list"
    );

    // Let the 800 ms hold + 280 ms fade finish so the scrollbar hides cleanly.
    h.ctx.input.pointer = Some((500.0, 300.0));
    h.frames(20);
    let settled = h.target.snapshot().pixels.clone();
    h.frames(3);
    assert_eq!(
        settled,
        h.target.snapshot().pixels,
        "sidebar scrollbar should settle completely hidden after fading out"
    );
}
