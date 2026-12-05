//! Tool trait, runtime context, and factory dispatch for all 26 built-in tools.

pub mod base64_image;
pub mod base64_text;
pub mod color;
pub mod cron;
pub mod escape;
pub mod gzip;
pub mod hash;
pub mod html;
pub mod json_formatter;
pub mod json_path;
pub mod json_yaml;
pub mod jwt;
pub mod list_compare;
pub mod lorem;
pub mod markdown;
pub mod number_base;
pub mod password;
pub mod qr;
pub mod regex;
pub mod sql_formatter;
pub mod text_diff;
pub mod text_utils;
pub mod timestamp;
pub mod url;
pub mod uuid;
pub mod xml_formatter;

use std::path::PathBuf;

use cpui::Ui;

use crate::registry::ToolId;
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

/// Instantiates the tool corresponding to `id` on first open (lazy initialization).
pub fn create(id: ToolId) -> Box<dyn Tool> {
    match id {
        ToolId::JsonYaml => Box::new(json_yaml::JsonYamlTool::default()),
        ToolId::Timestamp => Box::new(timestamp::TimestampTool::default()),
        ToolId::NumberBase => Box::new(number_base::NumberBaseTool::default()),
        ToolId::Cron => Box::new(cron::CronTool::default()),
        ToolId::Base64Text => Box::new(base64_text::Base64TextTool::default()),
        ToolId::Base64Image => Box::new(base64_image::Base64ImageTool::default()),
        ToolId::Url => Box::new(url::UrlTool::default()),
        ToolId::Html => Box::new(html::HtmlTool::default()),
        ToolId::Gzip => Box::new(gzip::GzipTool::default()),
        ToolId::Jwt => Box::new(jwt::JwtTool::default()),
        ToolId::Qr => Box::new(qr::QrTool::default()),
        ToolId::Escape => Box::new(escape::EscapeTool::default()),
        ToolId::JsonFormatter => Box::new(json_formatter::JsonFormatterTool::default()),
        ToolId::SqlFormatter => Box::new(sql_formatter::SqlFormatterTool::default()),
        ToolId::XmlFormatter => Box::new(xml_formatter::XmlFormatterTool::default()),
        ToolId::Hash => Box::new(hash::HashTool::default()),
        ToolId::Uuid => Box::new(uuid::UuidTool::default()),
        ToolId::Lorem => Box::new(lorem::LoremTool::default()),
        ToolId::Password => Box::new(password::PasswordTool::default()),
        ToolId::Color => Box::new(color::ColorTool::default()),
        ToolId::Regex => Box::new(regex::RegexTool::default()),
        ToolId::JsonPath => Box::new(json_path::JsonPathTool::default()),
        ToolId::TextUtils => Box::new(text_utils::TextUtilsTool::default()),
        ToolId::TextDiff => Box::new(text_diff::TextDiffTool::default()),
        ToolId::ListCompare => Box::new(list_compare::ListCompareTool::default()),
        ToolId::Markdown => Box::new(markdown::MarkdownTool::default()),
    }
}
