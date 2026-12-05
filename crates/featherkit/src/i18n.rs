//! Embedded Fluent translations for FeatherKit.

use cpui::i18n::{Message, Translations};

/// Returns the application's translation catalog (`en-US` source/fallback + `zh-CN`).
pub fn translations() -> Translations {
    Translations::new()
        .add("en-US", include_str!("../../../locales/en-US/app.ftl"))
        .add("en-US", include_str!("../../../locales/en-US/tools.ftl"))
        .add("zh-CN", include_str!("../../../locales/zh-CN/app.ftl"))
        .add("zh-CN", include_str!("../../../locales/zh-CN/tools.ftl"))
}

/// Looks up a dynamic message identifier (such as `ToolMeta::name_id`).
pub fn msg(id: &'static str) -> Message<'static> {
    Message::new(id)
}
