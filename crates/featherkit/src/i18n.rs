//! Embedded Fluent translations for FeatherKit.

use cpui::i18n::{Message, Translations};
use cpui::t;
use featherkit_core::convert::timestamp::{TimeUnit, relative_parts};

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

/// Returns `true` when the active UI language is Chinese.
pub fn is_chinese() -> bool {
    cpui::i18n::language().is_some_and(|tag| tag.starts_with("zh"))
}

/// Localized ISO weekday name (1 = Monday … 7 = Sunday); out-of-range values map to Sunday.
pub fn weekday(iso: u8) -> Message<'static> {
    const IDS: [&str; 7] = [
        "common-weekday-1",
        "common-weekday-2",
        "common-weekday-3",
        "common-weekday-4",
        "common-weekday-5",
        "common-weekday-6",
        "common-weekday-7",
    ];
    msg(IDS[usize::from(iso.clamp(1, 7)) - 1])
}

/// Localized relative time for a signed second delta ("in 1h 30m" / "1 小时 30 分钟后").
pub fn relative_time(delta_seconds: i64) -> String {
    let parts = relative_parts(delta_seconds);
    if parts.is_empty() {
        return t!("common-time-just-now").to_string();
    }
    let span = parts
        .into_iter()
        .map(|(n, unit)| {
            let id = match unit {
                TimeUnit::Year => "common-unit-year",
                TimeUnit::Month => "common-unit-month",
                TimeUnit::Day => "common-unit-day",
                TimeUnit::Hour => "common-unit-hour",
                TimeUnit::Minute => "common-unit-minute",
                TimeUnit::Second => "common-unit-second",
            };
            msg(id).arg("n", n).to_string()
        })
        .collect::<Vec<_>>()
        .join(" ");
    if delta_seconds > 0 {
        t!("common-time-in", span = span).to_string()
    } else {
        t!("common-time-ago", span = span).to_string()
    }
}
