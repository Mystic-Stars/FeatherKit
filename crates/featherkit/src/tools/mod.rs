//! Tool trait, runtime context, and factory dispatch.

pub mod base64_text;

use std::path::PathBuf;

use cpui::{Ui, t};

use crate::registry::{ToolId, meta};
use crate::settings::Settings;

/// Context passed from the shell into every tool's [`Tool::ui`] call.
pub struct ToolCx<'a> {
    /// Current user settings (read-only).
    pub settings: &'a Settings,
    /// Optional request to navigate to another tool and pass it text (e.g. JWT -> JSON Formatter).
    pub navigate: &'a mut Option<(ToolId, String)>,
}

/// Interface implemented by every FeatherKit tool.
pub trait Tool {
    /// Draws the tool body inside the scrollable main pane (header is rendered by the shell).
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>);

    /// Receives text forwarded by smart detection or cross-tool navigation.
    fn receive(&mut self, _text: &str) {}

    /// Handles files dropped onto the application window while this tool is active.
    /// Returns `true` if the tool consumed the dropped files.
    fn files_dropped(&mut self, _paths: &[PathBuf]) -> bool {
        false
    }

    /// Returns the primary copyable output text for the global `Ctrl+Shift+C` shortcut.
    fn output_text(&self) -> Option<&str> {
        None
    }
}

/// Temporary placeholder rendered for tools scheduled for later phases.
struct PlaceholderTool {
    id: ToolId,
}

impl Tool for PlaceholderTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let info = meta(self.id);
        ui.column().w_fill().py(48).center().children(|ui| {
            ui.empty(t!("app-coming-soon"))
                .icon(info.icon)
                .description(t!("app-coming-soon-desc"));
        });
    }
}

/// Instantiates the tool corresponding to `id` on first open (lazy initialization).
pub fn create(id: ToolId) -> Box<dyn Tool> {
    match id {
        ToolId::Base64Text => Box::new(base64_text::Base64TextTool::default()),
        other => Box::new(PlaceholderTool { id: other }),
    }
}
