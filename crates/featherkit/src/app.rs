//! Top-level FeatherKit `cpui::App` implementation.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use cpui::{App, Appearance, IconName, Place, Ui, t};

use crate::actions::Command;
use crate::i18n;
use crate::registry::{ToolId, meta};
use crate::settings::{SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, Settings};
use crate::shell::{
    dialogs, header, home, settings_page, sidebar, titlebar, update_dialog, welcome, window_chrome,
};
use crate::theme;
use crate::tools::{self, Tool, ToolCx};
use crate::updater::{self, ApplyOutcome, UpdateEvent, UpdateManager};
use crate::widgets;

/// Vertical padding of the scrollable tool body.
const BODY_PAD_Y: f32 = 20.0;

/// Minimum dwell time before a casually browsed sidebar tool is recorded into Recent Tools.
const RECENT_DWELL: Duration = Duration::from_secs(3);

/// Active navigation destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Tool(ToolId),
    Settings,
}

/// Root FeatherKit application state.
pub struct FeatherKit {
    settings: Settings,
    settings_path: Option<PathBuf>,
    settings_dirty: bool,
    headless: bool,
    page: Page,
    tools: HashMap<ToolId, Box<dyn Tool>>,
    quick_search: dialogs::QuickSearchState,
    sidebar_w: f32,
    detect: home::DetectState,
    pending_nav: Option<(ToolId, String)>,
    pending_recent: Option<(ToolId, Instant)>,
    updater: UpdateManager,
    first_frame: bool,
}

impl Default for FeatherKit {
    fn default() -> Self {
        Self::new()
    }
}

impl FeatherKit {
    /// Creates the production application by loading persisted settings from disk.
    pub fn new() -> Self {
        let (settings, settings_path) = Settings::load_default();
        let initial_page = settings.last_page.map_or(Page::Home, Page::Tool);
        let sidebar_w = settings.sidebar_width;
        Self {
            settings,
            settings_path,
            settings_dirty: false,
            headless: false,
            page: initial_page,
            tools: HashMap::new(),
            quick_search: dialogs::QuickSearchState::default(),
            sidebar_w,
            detect: home::DetectState::default(),
            pending_nav: None,
            pending_recent: None,
            updater: UpdateManager::default(),
            first_frame: true,
        }
    }

    /// Creates an in-memory instance for automated offscreen tests (no disk I/O or OS hooks).
    pub fn for_test() -> Self {
        let settings = Settings::for_test();
        let sidebar_w = settings.sidebar_width;
        Self {
            settings,
            settings_path: None,
            settings_dirty: false,
            headless: true,
            page: Page::Home,
            tools: HashMap::new(),
            quick_search: dialogs::QuickSearchState::default(),
            sidebar_w,
            detect: home::DetectState::default(),
            pending_nav: None,
            pending_recent: None,
            updater: UpdateManager::default(),
            first_frame: true,
        }
    }

    /// Returns a reference to the current settings (useful for initial window setup).
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Returns a mutable reference to settings (used by automated tests).
    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// Injects an updater state directly (used by automated offscreen UI tests).
    #[doc(hidden)]
    pub fn set_update_state_for_test(&mut self, state: updater::UpdateState) {
        self.updater.set_state_for_test(state);
    }

    /// Opens a tool and passes sample text into it (used by automated tests).
    pub fn open_tool_with_text(&mut self, id: ToolId, text: &str) {
        self.open_tool(id, Some(text));
    }

    /// Switches the active page programmatically (used by tests and navigation).
    pub fn set_page(&mut self, page: Page) {
        self.page = page;
        self.pending_recent = None;
        if let Page::Tool(id) = page {
            self.settings.push_recent(id);
            self.settings.last_page = Some(id);
            self.settings_dirty = true;
        } else if page == Page::Home {
            self.settings.last_page = None;
            self.settings_dirty = true;
        }
    }

    /// Injects a clipboard detection payload directly (used in tests and manual checks).
    pub fn detect_text(&mut self, text: &str) -> bool {
        let hits = featherkit_core::detect::detect(text);
        let suggestions: Vec<ToolId> = hits
            .into_iter()
            .filter_map(|(key, _)| ToolId::from_key(key))
            .collect();
        let found = !suggestions.is_empty();
        self.detect = home::DetectState::new(if found { text } else { "" }, suggestions);
        found
    }

    fn run_clipboard_detection(&mut self, ui: &mut Ui<'_>, show_empty_toast: bool) {
        let found = ui
            .clipboard_text()
            .is_some_and(|clip| self.detect_text(&clip));
        if !found && show_empty_toast {
            ui.toast(t!("app-detect-none"));
        }
    }

    fn apply_startup(&mut self, ui: &mut Ui<'_>) {
        self.first_frame = false;
        let lang = self
            .settings
            .language
            .as_deref()
            .unwrap_or_else(|| settings_page::resolve_system_language());
        ui.set_language(lang);
        let (light, dark) = theme::build_themes(&self.settings);
        ui.set_themes(light, dark);
        ui.set_appearance(Appearance::from(self.settings.appearance));
        if self.settings.always_on_top {
            ui.set_always_on_top(true);
        }
        if !self.headless {
            window_chrome::attach_and_apply(!self.settings.use_system_titlebar);
            updater::cleanup_old_binary();
            if self.settings.check_updates_on_startup {
                self.updater.start_check(ui, false);
            }
        }
        if self.settings.smart_detect && self.settings.detect_on_startup {
            self.run_clipboard_detection(ui, false);
        }
    }

    fn apply_ready_update(&mut self, ui: &mut Ui<'_>) {
        match self.updater.apply_ready() {
            Ok(ApplyOutcome::RestartRequired) => {
                ui.close_dialog(update_dialog::UPDATE_DIALOG);
                ui.close_window();
            }
            Ok(ApplyOutcome::SavedToFolder(dir)) => {
                ui.close_dialog(update_dialog::UPDATE_DIALOG);
                ui.toast(t!("update-toast-saved", dir = dir.display().to_string()))
                    .success();
                let _ = open::that(dir);
            }
            Err(err) => {
                ui.toast(update_dialog::format_update_error(&err)).danger();
            }
        }
    }

    fn get_or_create_tool(&mut self, id: ToolId) -> &mut Box<dyn Tool> {
        self.tools.entry(id).or_insert_with(|| tools::create(id))
    }

    fn commit_recent(&mut self, id: ToolId) {
        self.settings.push_recent(id);
        self.settings_dirty = true;
    }

    fn flush_pending_recent_if_dwelled(&mut self) {
        if let Some((id, started)) = self.pending_recent
            && started.elapsed() >= RECENT_DWELL
        {
            self.pending_recent = None;
            self.commit_recent(id);
        }
    }

    /// Opens a tool via an explicit intent (quick search, home card, smart detect, file drop,
    /// cross-tool jump) and records it immediately in Recent Tools.
    fn open_tool(&mut self, id: ToolId, payload: Option<&str>) {
        self.flush_pending_recent_if_dwelled();
        self.page = Page::Tool(id);
        self.pending_recent = None;
        self.settings.push_recent(id);
        self.settings.last_page = Some(id);
        self.settings_dirty = true;
        let tool = self.get_or_create_tool(id);
        if let Some(text) = payload {
            tool.receive(text);
        }
    }

    fn route_dropped_files(&mut self, ui: &mut Ui<'_>, dropped: &[PathBuf]) {
        if dropped.is_empty() {
            return;
        }
        if !self.settings.welcome_shown {
            self.settings.welcome_shown = true;
            self.settings_dirty = true;
        }
        if let Page::Tool(id) = self.page {
            let handled = self.get_or_create_tool(id).files_dropped(dropped);
            if handled {
                self.pending_recent = None;
                self.commit_recent(id);
            } else {
                ui.toast(t!("app-drop-unsupported")).warning();
            }
            return;
        }

        // Home or Settings: route based on the first file's extension
        let first = &dropped[0];
        let ext = first
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();

        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" => {
                self.open_tool(ToolId::Base64Image, None);
                self.get_or_create_tool(ToolId::Base64Image)
                    .files_dropped(dropped);
            }
            "json" => self.open_text_file_in(ui, first, ToolId::JsonFormatter),
            "yaml" | "yml" => self.open_text_file_in(ui, first, ToolId::JsonYaml),
            "xml" | "xsd" => self.open_text_file_in(ui, first, ToolId::XmlFormatter),
            "sql" => self.open_text_file_in(ui, first, ToolId::SqlFormatter),
            "md" | "markdown" => self.open_text_file_in(ui, first, ToolId::Markdown),
            _ => {
                self.open_tool(ToolId::Hash, None);
                self.get_or_create_tool(ToolId::Hash).files_dropped(dropped);
            }
        }
    }

    fn open_text_file_in(&mut self, ui: &mut Ui<'_>, path: &PathBuf, id: ToolId) {
        match std::fs::read_to_string(path) {
            Ok(text) => self.open_tool(id, Some(&text)),
            Err(err) => {
                ui.toast(t!("common-read-error"))
                    .danger()
                    .description(err.to_string());
            }
        }
    }

    fn save_settings_if_dirty(&mut self) {
        if !self.settings_dirty {
            return;
        }
        self.settings_dirty = false;
        if let Some(path) = &self.settings_path {
            let _ = self.settings.save_to(path);
        }
    }

    fn show_content(
        &mut self,
        ui: &mut Ui<'_>,
        show_header_pin: bool,
        home_events: &mut home::HomeEvents,
        header_events: &mut header::HeaderEvents,
        settings_events: &mut settings_page::SettingsEvents,
        tool_interacted: &mut bool,
    ) {
        match self.page {
            Page::Home => {
                *home_events = home::show(ui, &self.settings, &self.detect);
            }
            Page::Settings => {
                *settings_events = settings_page::show(ui, &mut self.settings, &self.updater);
            }
            Page::Tool(id) => {
                let info = meta(id);
                let is_fav = self.settings.is_favorite(id);
                let pinned = self.settings.always_on_top;

                ui.column().fill().children(|ui| {
                    *header_events = header::tool_header(ui, info, is_fav, pinned, show_header_pin);
                    let (content, body_resp) = ui.column().fill().children_with_response(|ui| {
                        ui.scroll().fill().px(24).py(BODY_PAD_Y).children(|ui| {
                            let settings_ref = &self.settings;
                            let nav_slot = &mut self.pending_nav;
                            let tool = self.tools.entry(id).or_insert_with(|| tools::create(id));
                            let mut cx = ToolCx {
                                settings: settings_ref,
                                navigate: nav_slot,
                            };
                            let (_, content) =
                                ui.column().w_fill().gap(20).children_with_response(|ui| {
                                    ui.key(("tool", id), |ui| {
                                        tool.ui(ui, &mut cx);
                                    });
                                });
                            content
                        })
                    });
                    widgets::set_viewport(content.rect().y, body_resp.rect().h - 2.0 * BODY_PAD_Y);
                    if body_resp.pressed() || body_resp.clicked() {
                        *tool_interacted = true;
                    }
                });
            }
        }
    }
}

impl App for FeatherKit {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.first_frame {
            self.apply_startup(ui);
        }

        if let Some(event) = self.updater.poll(self.settings.skipped_version.as_deref()) {
            match event {
                UpdateEvent::UpToDate => {
                    ui.toast(t!("update-toast-uptodate")).success();
                }
                UpdateEvent::Available { version, manual } => {
                    if manual {
                        ui.open_dialog(update_dialog::UPDATE_DIALOG);
                    } else {
                        ui.toast(t!("update-toast-available", version = version));
                    }
                }
                UpdateEvent::CheckFailed { error } => {
                    ui.toast(update_dialog::format_update_error(&error))
                        .danger();
                }
                UpdateEvent::DownloadReady { version } => {
                    ui.toast(t!("update-toast-ready", version = version))
                        .success();
                }
                UpdateEvent::DownloadFailed { error } => {
                    if error == updater::UpdateError::Cancelled {
                        ui.toast(t!("update-toast-cancelled"));
                    } else {
                        ui.toast(update_dialog::format_update_error(&error))
                            .danger();
                    }
                }
            }
        }

        let onboarding = !self.settings.welcome_shown;

        // Global shortcuts (disabled while onboarding is open)
        if !onboarding {
            if ui.action(Command::FocusSearch) {
                self.quick_search.reset();
                ui.open_dialog(dialogs::QUICK_SEARCH_DIALOG);
            }
            if ui.action(Command::OpenSettings) {
                self.flush_pending_recent_if_dwelled();
                self.pending_recent = None;
                self.page = Page::Settings;
            }
            if ui.action(Command::GoHome) {
                self.flush_pending_recent_if_dwelled();
                self.set_page(Page::Home);
            }
            if ui.action(Command::ToggleOnTop) {
                self.settings.always_on_top = !self.settings.always_on_top;
                ui.set_always_on_top(self.settings.always_on_top);
                self.settings_dirty = true;
            }
            if ui.action(Command::ToggleSidebar) {
                self.settings.sidebar_collapsed = !self.settings.sidebar_collapsed;
                self.settings_dirty = true;
            }
            if ui.action(Command::CopyOutput)
                && let Page::Tool(id) = self.page
                && let Some(tool) = self.tools.get(&id)
                && let Some(text) = tool.output_text()
            {
                ui.copy_text(text);
                ui.toast(t!("common-copied")).success();
                if self.pending_recent.is_some_and(|(pid, _)| pid == id) {
                    self.pending_recent = None;
                    self.commit_recent(id);
                }
            }
        }

        let use_custom_titlebar =
            !self.settings.use_system_titlebar && window_chrome::supports_frameless();

        let prev_page = self.page;
        let prev_sidebar_w = self.sidebar_w;

        let mut titlebar_events = titlebar::TitleBarEvents::default();
        let mut welcome_events = welcome::WelcomeEvents::default();
        let mut sidebar_events = sidebar::SidebarEvents::default();
        let mut home_events = home::HomeEvents::default();
        let mut header_events = header::HeaderEvents::default();
        let mut settings_events = settings_page::SettingsEvents::default();
        let mut tool_interacted = false;

        let subtitle = if onboarding {
            None
        } else {
            match self.page {
                Page::Home => None,
                Page::Settings => Some(t!("app-settings").to_string()),
                Page::Tool(id) => Some(i18n::msg(meta(id).name_id).to_string()),
            }
        };

        let border_color = ui.theme().border;

        ui.column().fill().children(|ui| {
            if use_custom_titlebar {
                titlebar_events = titlebar::show(
                    ui,
                    self.settings.sidebar_collapsed,
                    self.settings.always_on_top,
                    onboarding,
                    subtitle,
                );
            }

            if onboarding {
                welcome_events = welcome::show(ui, &mut self.settings);
                return;
            }

            let show_brand_header = !use_custom_titlebar;
            let show_header_pin = !use_custom_titlebar;
            let has_update = self
                .updater
                .badge_version(self.settings.skipped_version.as_deref())
                .is_some();

            if self.settings.sidebar_collapsed {
                ui.row().fill().children(|ui| {
                    sidebar_events = sidebar::show(
                        ui,
                        &mut self.page,
                        &self.settings,
                        show_brand_header,
                        has_update,
                    );
                    ui.column().w(1).h_fill().bg(border_color).children(|_| {});
                    ui.column().fill().children(|ui| {
                        self.show_content(
                            ui,
                            show_header_pin,
                            &mut home_events,
                            &mut header_events,
                            &mut settings_events,
                            &mut tool_interacted,
                        );
                    });
                });
            } else {
                let mut sidebar_w = self.sidebar_w;
                ui.resizable(&mut sidebar_w)
                    .min(SIDEBAR_MIN_WIDTH)
                    .max(SIDEBAR_MAX_WIDTH)
                    .first(|ui| {
                        sidebar_events = sidebar::show(
                            ui,
                            &mut self.page,
                            &self.settings,
                            show_brand_header,
                            has_update,
                        );
                    })
                    .second(|ui| {
                        self.show_content(
                            ui,
                            show_header_pin,
                            &mut home_events,
                            &mut header_events,
                            &mut settings_events,
                            &mut tool_interacted,
                        );
                    });
                self.sidebar_w = sidebar_w;
            }
        });

        // Apply title bar events
        if titlebar_events.toggle_pin {
            self.settings.always_on_top = !self.settings.always_on_top;
            ui.set_always_on_top(self.settings.always_on_top);
            self.settings_dirty = true;
        }

        // Apply onboarding welcome screen events
        if welcome_events.settings_changed {
            self.settings_dirty = true;
        }
        if welcome_events.chrome_changed && !self.headless {
            window_chrome::set_borderless(!self.settings.use_system_titlebar);
        }

        // Persist resized sidebar width
        if (self.sidebar_w - prev_sidebar_w).abs() > 0.5 {
            self.settings.sidebar_width = self.sidebar_w;
            self.settings_dirty = true;
        }

        // Sync navigation triggered directly by sidebar items (defer recent recording to avoid
        // casual sidebar clicks polluting Recent Tools)
        if self.page != prev_page {
            self.flush_pending_recent_if_dwelled();
            match self.page {
                Page::Tool(id) => {
                    self.pending_recent = Some((id, Instant::now()));
                    self.settings.last_page = Some(id);
                    self.settings_dirty = true;
                }
                Page::Home => {
                    self.pending_recent = None;
                    self.settings.last_page = None;
                    self.settings_dirty = true;
                }
                Page::Settings => {
                    self.pending_recent = None;
                }
            }
        } else if let Page::Tool(id) = self.page {
            // Promote a browsed tool into Recent once the user interacts with it or dwells on it.
            if let Some((pending_id, started)) = self.pending_recent
                && pending_id == id
                && (tool_interacted || started.elapsed() >= RECENT_DWELL)
            {
                self.pending_recent = None;
                self.commit_recent(id);
            }
        }

        // Sidebar Recent dropdown events
        if let Some(id) = sidebar_events.open_recent {
            self.open_tool(id, None);
        }
        if let Some(cat) = sidebar_events.toggle_category {
            self.settings.toggle_category(cat);
            self.settings_dirty = true;
        }
        if sidebar_events.clear_recent {
            self.settings.recent.clear();
            self.pending_recent = None;
            self.settings_dirty = true;
            ui.toast(t!("settings-clear-recent-done")).success();
        }

        // Header button events
        if let Page::Tool(id) = self.page {
            if header_events.toggle_favorite {
                self.settings.toggle_favorite(id);
                self.settings_dirty = true;
            }
            if header_events.toggle_pin {
                self.settings.always_on_top = !self.settings.always_on_top;
                ui.set_always_on_top(self.settings.always_on_top);
                self.settings_dirty = true;
            }
        }

        // Home events
        if let Some(id) = home_events.open_tool {
            self.open_tool(id, None);
        }
        if let Some((id, payload)) = home_events.open_with_payload {
            self.open_tool(id, Some(&payload));
        }
        if home_events.dismiss_detect {
            self.detect.dismissed = true;
        }
        if titlebar_events.open_search || sidebar_events.open_search {
            self.quick_search.reset();
            ui.open_dialog(dialogs::QUICK_SEARCH_DIALOG);
        }
        if home_events.check_clipboard {
            self.run_clipboard_detection(ui, true);
        }

        // Settings events
        if settings_events.changed {
            self.settings_dirty = true;
        }
        if settings_events.chrome_changed && !self.headless {
            window_chrome::set_borderless(!self.settings.use_system_titlebar);
        }
        if settings_events.replay_welcome {
            self.settings.welcome_shown = false;
            self.settings_dirty = true;
        }
        if settings_events.check_updates {
            self.updater.start_check(ui, true);
        }
        if settings_events.open_update_dialog {
            ui.open_dialog(update_dialog::UPDATE_DIALOG);
        }
        if settings_events.apply_update {
            self.apply_ready_update(ui);
        }

        // Cross-tool navigation requests
        if let Some((target_id, payload)) = self.pending_nav.take() {
            self.open_tool(target_id, Some(&payload));
        }

        // Quick search modal dialog
        if !onboarding
            && let Some(id) =
                dialogs::quick_search_dialog(ui, &mut self.quick_search, &self.settings)
        {
            self.open_tool(id, None);
        }

        // Software update modal dialog
        if !onboarding && let Some(action) = update_dialog::show(ui, &self.updater) {
            match action {
                update_dialog::UpdateDialogAction::StartDownload => {
                    self.updater.start_download(ui);
                }
                update_dialog::UpdateDialogAction::CancelDownload => {
                    self.updater.cancel_download();
                }
                update_dialog::UpdateDialogAction::ApplyReady => {
                    self.apply_ready_update(ui);
                }
                update_dialog::UpdateDialogAction::SkipVersion(tag) => {
                    self.settings.skipped_version = Some(tag);
                    self.settings_dirty = true;
                }
                update_dialog::UpdateDialogAction::OpenUrl(url) => {
                    let _ = open::that(url);
                }
            }
        }

        // File drop hover overlay
        if ui.files_hovering() {
            let t = ui.theme();
            ui.overlay(Place::Fill)
                .center()
                .p(32)
                .bg(t.scrim)
                .children(|ui| {
                    ui.column()
                        .p(28)
                        .gap(12)
                        .center()
                        .bg_surface()
                        .border(2, t.accent)
                        .rounded_lg()
                        .children(|ui| {
                            ui.icon(IconName::Upload).size(32).text_color(t.accent);
                            ui.heading(t!("app-drop-hint"));
                        });
                });
        }

        let dropped: Vec<PathBuf> = ui.dropped_files().to_vec();
        self.route_dropped_files(ui, &dropped);

        self.save_settings_if_dirty();
    }
}
