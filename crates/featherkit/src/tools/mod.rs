//! Tool trait, runtime context, and factory dispatch.

pub mod base64_text;
pub mod hash;
pub mod html;
pub mod json_formatter;
pub mod json_yaml;
pub mod jwt;
pub mod number_base;
pub mod regex;
pub mod text_utils;
pub mod timestamp;
pub mod url;
pub mod uuid;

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
        ToolId::JsonFormatter => Box::new(json_formatter::JsonFormatterTool::default()),
        ToolId::JsonYaml => Box::new(json_yaml::JsonYamlTool::default()),
        ToolId::Url => Box::new(url::UrlTool::default()),
        ToolId::Html => Box::new(html::HtmlTool::default()),
        ToolId::Jwt => Box::new(jwt::JwtTool::default()),
        ToolId::Hash => Box::new(hash::HashTool::default()),
        ToolId::Uuid => Box::new(uuid::UuidTool::default()),
        ToolId::Timestamp => Box::new(timestamp::TimestampTool::default()),
        ToolId::NumberBase => Box::new(number_base::NumberBaseTool::default()),
        ToolId::Regex => Box::new(regex::RegexTool::default()),
        ToolId::TextUtils => Box::new(text_utils::TextUtilsTool::default()),
        other => Box::new(PlaceholderTool { id: other }),
    }
}
