//! Top-level FeatherKit `cpui::App` implementation.

use std::collections::HashMap;
use std::path::PathBuf;

use cpui::{App, Appearance, IconName, Place, Ui, t};

use crate::actions::Command;
use crate::registry::{ToolId, meta};
use crate::settings::{SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, Settings};
use crate::shell::{dialogs, header, home, settings_page, sidebar};
use crate::theme;
use crate::tools::{self, Tool, ToolCx};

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
    page: Page,
    tools: HashMap<ToolId, Box<dyn Tool>>,
    search: String,
    quick_search: dialogs::QuickSearchState,
    sidebar_w: f32,
    detect: home::DetectState,
    pending_nav: Option<(ToolId, String)>,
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
            page: initial_page,
            tools: HashMap::new(),
            search: String::new(),
            quick_search: dialogs::QuickSearchState::default(),
            sidebar_w,
            detect: home::DetectState::default(),
            pending_nav: None,
            first_frame: true,
        }
    }

    /// Creates an in-memory instance for automated offscreen tests (no disk I/O).
    pub fn for_test() -> Self {
        let settings = Settings::for_test();
        let sidebar_w = settings.sidebar_width;
        Self {
            settings,
            settings_path: None,
            settings_dirty: false,
            page: Page::Home,
            tools: HashMap::new(),
            search: String::new(),
            quick_search: dialogs::QuickSearchState::default(),
            sidebar_w,
            detect: home::DetectState::default(),
            pending_nav: None,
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

    /// Opens a tool and passes sample text into it (used by automated tests).
    pub fn open_tool_with_text(&mut self, id: ToolId, text: &str) {
        self.open_tool(id, Some(text));
    }

    /// Switches the active page programmatically (used by tests and navigation).
    pub fn set_page(&mut self, page: Page) {
        self.page = page;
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
        self.detect = home::DetectState {
            payload: if found {
                text.to_owned()
            } else {
                String::new()
            },
            suggestions,
            dismissed: false,
        };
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
        if self.settings.smart_detect && self.settings.detect_on_startup {
            self.run_clipboard_detection(ui, false);
        }
        if !self.settings.welcome_shown {
            ui.open_dialog(dialogs::WELCOME_DIALOG);
        }
    }

    fn get_or_create_tool(&mut self, id: ToolId) -> &mut Box<dyn Tool> {
        self.tools.entry(id).or_insert_with(|| tools::create(id))
    }

    fn open_tool(&mut self, id: ToolId, payload: Option<&str>) {
        self.page = Page::Tool(id);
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
        if let Page::Tool(id) = self.page {
            let handled = self.get_or_create_tool(id).files_dropped(dropped);
            if !handled {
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
}

impl App for FeatherKit {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if self.first_frame {
            self.apply_startup(ui);
        }

        // Global shortcuts
        if ui.action(Command::FocusSearch) {
            self.quick_search.reset();
            ui.open_dialog(dialogs::QUICK_SEARCH_DIALOG);
        }
        if ui.action(Command::OpenSettings) {
            self.page = Page::Settings;
        }
        if ui.action(Command::GoHome) {
            self.set_page(Page::Home);
        }
        if ui.action(Command::ToggleOnTop) {
            self.settings.always_on_top = !self.settings.always_on_top;
            ui.set_always_on_top(self.settings.always_on_top);
            self.settings_dirty = true;
        }
        if ui.action(Command::CopyOutput)
            && let Page::Tool(id) = self.page
            && let Some(tool) = self.tools.get(&id)
            && let Some(text) = tool.output_text()
        {
            ui.copy_text(text);
            ui.toast(t!("common-copied")).success();
        }

        let prev_page = self.page;
        let prev_sidebar_w = self.sidebar_w;

        let mut home_events = home::HomeEvents::default();
        let mut header_events = header::HeaderEvents::default();
        let mut settings_changed = false;

        let mut sidebar_w = self.sidebar_w;
        ui.resizable(&mut sidebar_w)
            .min(SIDEBAR_MIN_WIDTH)
            .max(SIDEBAR_MAX_WIDTH)
            .first(|ui| {
                sidebar::show(ui, &mut self.page, &mut self.search, false, &self.settings);
            })
            .second(|ui| match self.page {
                Page::Home => {
                    home_events = home::show(ui, &self.settings, &self.detect);
                }
                Page::Settings => {
                    settings_changed = settings_page::show(ui, &mut self.settings);
                }
                Page::Tool(id) => {
                    let info = meta(id);
                    let is_fav = self.settings.is_favorite(id);
                    let pinned = self.settings.always_on_top;

                    ui.column().fill().children(|ui| {
                        header_events = header::tool_header(ui, info, is_fav, pinned);
                        ui.scroll().fill().px(24).py(20).gap(20).children(|ui| {
                            let settings_ref = &self.settings;
                            let nav_slot = &mut self.pending_nav;
                            let tool = self.tools.entry(id).or_insert_with(|| tools::create(id));
                            let mut cx = ToolCx {
                                settings: settings_ref,
                                navigate: nav_slot,
                            };
                            ui.key(("tool", id), |ui| {
                                tool.ui(ui, &mut cx);
                            });
                        });
                    });
                }
            });

        self.sidebar_w = sidebar_w;
        if (self.sidebar_w - prev_sidebar_w).abs() > 0.5 {
            self.settings.sidebar_width = self.sidebar_w;
            self.settings_dirty = true;
        }

        // Sync navigation triggered directly by sidebar_item
        if self.page != prev_page {
            match self.page {
                Page::Tool(id) => {
                    self.settings.push_recent(id);
                    self.settings.last_page = Some(id);
                    self.settings_dirty = true;
                }
                Page::Home => {
                    self.settings.last_page = None;
                    self.settings_dirty = true;
                }
                Page::Settings => {}
            }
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
        if home_events.check_clipboard {
            self.run_clipboard_detection(ui, true);
        }

        // Settings events
        if settings_changed {
            self.settings_dirty = true;
        }

        // Cross-tool navigation requests
        if let Some((target_id, payload)) = self.pending_nav.take() {
            self.open_tool(target_id, Some(&payload));
        }

        // Modal dialogs
        if let Some(id) = dialogs::quick_search_dialog(ui, &mut self.quick_search) {
            self.open_tool(id, None);
        }
        if !self.settings.welcome_shown && dialogs::welcome_dialog(ui, &mut self.settings) {
            self.settings_dirty = true;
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
