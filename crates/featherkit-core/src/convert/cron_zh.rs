//! Simplified-Chinese phrasing for croner's schedule describer.

use croner::describe::Language;

/// Chinese [`Language`] for `Cron::describe_lang`; run the output through [`polish`].
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Chinese;

impl Language for Chinese {
    fn every_minute(&self) -> &'static str {
        "每分钟"
    }
    fn every_second_phrase(&self) -> &'static str {
        "每秒"
    }
    fn every_x_minutes(&self, step: u16) -> String {
        format!("每 {step} 分钟")
    }
    fn every_x_seconds(&self, step: u16) -> String {
        format!("每 {step} 秒")
    }
    fn every_x_hours(&self, step: u16) -> String {
        format!("每 {step} 小时")
    }
    fn every_minute_of_every_x_hours(&self, step: u16) -> String {
        format!("每 {step} 小时内的每分钟")
    }

    fn at_time(&self, time: &str) -> String {
        format!("在 {time}")
    }
    fn at_time_and_every_x_seconds(&self, time: &str, step: u16) -> String {
        format!("在 {time}，每 {step} 秒")
    }
    fn at_time_at_second(&self, time: &str, second: &str) -> String {
        format!("在 {time} 的第 {second} 秒")
    }

    /// croner joins time parts smallest unit first ("minute 0, of hour 9"); Chinese reads
    /// largest first ("9 时的第 0 分钟").
    fn at_phrase(&self, phrase: &str) -> String {
        phrase.rsplit(", ").collect::<Vec<_>>().join("的")
    }
    fn on_phrase(&self, phrase: &str) -> String {
        format!("每逢{phrase}")
    }
    fn in_phrase(&self, phrase: &str) -> String {
        if phrase.starts_with('每') {
            phrase.to_owned()
        } else {
            format!("仅限 {phrase}")
        }
    }

    fn second_phrase(&self, s: &str) -> String {
        format!("第 {s} 秒")
    }
    fn minute_phrase(&self, s: &str) -> String {
        format!("第 {s} 分钟")
    }
    fn minute_past_every_hour_phrase(&self, s: &str) -> String {
        format!("每小时的{s}")
    }
    fn hour_phrase(&self, s: &str) -> String {
        format!("{s} 时")
    }
    fn year_phrase(&self, s: &str) -> String {
        format!("{s} 年")
    }

    fn day_phrase(&self, s: &str) -> String {
        format!("每月 {s} 日")
    }
    fn the_last_day_of_the_month(&self) -> &'static str {
        "每月最后一天"
    }
    fn the_weekday_nearest_day(&self, day: &str) -> String {
        format!("每月最接近 {day} 日的工作日")
    }
    fn the_last_weekday_of_the_month(&self, day: &str) -> String {
        format!("每月最后一个{day}")
    }
    fn the_nth_weekday_of_the_month(&self, n: u8, day: &str) -> String {
        format!("每月第 {n} 个{day}")
    }

    fn dom_and_dow_if_also(&self, dow: &str) -> String {
        format!("（且为{dow}）")
    }
    fn dom_and_dow_if_also_one_of(&self, dow: &str) -> String {
        format!("（且为{dow}之一）")
    }

    fn list_conjunction_and(&self) -> &'static str {
        "和"
    }
    fn list_conjunction_or(&self) -> &'static str {
        "或"
    }
    fn list_conjunction_and_comma(&self) -> &'static str {
        "和"
    }

    fn day_of_week_names(&self) -> [&'static str; 7] {
        ["周日", "周一", "周二", "周三", "周四", "周五", "周六"]
    }
    fn month_names(&self) -> [&'static str; 12] {
        [
            "1 月", "2 月", "3 月", "4 月", "5 月", "6 月", "7 月", "8 月", "9 月", "10 月",
            "11 月", "12 月",
        ]
    }

    fn every_past_phrase(&self, every: &str, hours: &str) -> String {
        format!("{hours}的{every}")
    }
    fn past_hour_phrase(&self, s: &str) -> String {
        format!("{s} 时")
    }
    fn every_x_months(&self, step: u16) -> String {
        format!("每 {step} 个月")
    }
    fn every_x_years(&self, step: u16) -> String {
        format!("每 {step} 年")
    }
}

/// Converts croner's English-style separators into Chinese punctuation.
pub(crate) fn polish(raw: &str) -> String {
    let s = raw
        .replace(", 和 ", "和")
        .replace(", ", "，")
        .replace(" 或 ", "，或")
        .replace("每逢每月", "每月");
    let mut s = tighten_conjunction(&s, " 和 ", "和");
    if s.ends_with('.') {
        s.pop();
        s.push('。');
    }
    s
}

/// Replaces `spaced` with `tight` unless both neighbours are ASCII digits ("9 和 18" stays).
fn tighten_conjunction(s: &str, spaced: &str, tight: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find(spaced) {
        let (head, tail) = rest.split_at(pos);
        let after = &tail[spaced.len()..];
        let digits = head.chars().next_back().is_some_and(|c| c.is_ascii_digit())
            && after.chars().next().is_some_and(|c| c.is_ascii_digit());
        out.push_str(head);
        out.push_str(if digits { spaced } else { tight });
        rest = after;
    }
    out.push_str(rest);
    out
}
