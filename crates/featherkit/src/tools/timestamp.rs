//! Bidirectional Unix timestamp and date/time converter across IANA time zones.

use cpui::{IconName, Ui, t};
use featherkit_core::convert::timestamp::{
    COMMON_TIMEZONES, TimestampBreakdown, TimestampUnit, convert_from_date, convert_from_unix,
    now_seconds,
};

use crate::i18n;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ActiveInput {
    #[default]
    Unix,
    Date,
}

/// UI state for the Timestamp Converter tool.
pub struct TimestampTool {
    unix_input: String,
    date_input: String,
    unit: TimestampUnit,
    tz_index: usize,
    active: ActiveInput,
    breakdown: Option<TimestampBreakdown>,
    error: Option<String>,
    dirty: bool,
}

impl Default for TimestampTool {
    fn default() -> Self {
        let now = now_seconds();
        let mut tool = Self {
            unix_input: now.to_string(),
            date_input: String::new(),
            unit: TimestampUnit::Auto,
            tz_index: 0,
            active: ActiveInput::Unix,
            breakdown: None,
            error: None,
            dirty: false,
        };
        tool.recompute();
        if let Some(ref b) = tool.breakdown {
            tool.date_input = b.selected_tz.clone();
        }
        tool
    }
}

impl TimestampTool {
    fn selected_tz(&self) -> &'static str {
        COMMON_TIMEZONES
            .get(self.tz_index)
            .copied()
            .unwrap_or("Local")
    }

    fn recompute(&mut self) {
        self.error = None;
        let tz = self.selected_tz();
        match self.active {
            ActiveInput::Unix => {
                if self.unix_input.trim().is_empty() {
                    self.breakdown = None;
                    return;
                }
                match convert_from_unix(&self.unix_input, self.unit, tz) {
                    Ok(b) => {
                        self.date_input = b.selected_tz.clone();
                        self.breakdown = Some(b);
                    }
                    Err(err) => {
                        self.breakdown = None;
                        self.error = Some(err.to_string());
                    }
                }
            }
            ActiveInput::Date => {
                if self.date_input.trim().is_empty() {
                    self.breakdown = None;
                    return;
                }
                match convert_from_date(&self.date_input, tz) {
                    Ok(b) => {
                        self.unix_input = b.unix_seconds.clone();
                        self.breakdown = Some(b);
                    }
                    Err(err) => {
                        self.breakdown = None;
                        self.error = Some(err.to_string());
                    }
                }
            }
        }
    }
}

impl Tool for TimestampTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        let tz_options: Vec<(usize, &'static str)> = COMMON_TIMEZONES
            .iter()
            .enumerate()
            .map(|(i, &name)| (i, name))
            .collect();

        w::group(ui, |ui| {
            w::option_row(ui, IconName::Clock, t!("ts-unit"), None::<&str>, |ui| {
                let units = [
                    (TimestampUnit::Auto, t!("ts-unit-auto")),
                    (TimestampUnit::Seconds, t!("ts-unit-sec")),
                    (TimestampUnit::Milliseconds, t!("ts-unit-ms")),
                    (TimestampUnit::Microseconds, t!("ts-unit-us")),
                    (TimestampUnit::Nanoseconds, t!("ts-unit-ns")),
                ];
                if ui.select(&mut self.unit, &units).w(180).changed() {
                    self.active = ActiveInput::Unix;
                    self.dirty = true;
                }
                if ui
                    .button(t!("ts-now"))
                    .outline()
                    .icon(IconName::Clock)
                    .clicked()
                {
                    self.unix_input = now_seconds().to_string();
                    self.active = ActiveInput::Unix;
                    self.dirty = true;
                }
            });

            w::option_row(ui, IconName::Globe, t!("ts-timezone"), None::<&str>, |ui| {
                if ui
                    .combobox(&mut self.tz_index, &tz_options)
                    .w(240)
                    .changed()
                {
                    self.dirty = true;
                }
            });
        });

        w::group_section(ui, t!("common-input"), |ui| {
            w::option_row(
                ui,
                IconName::Hash,
                t!("ts-unix-input"),
                None::<&str>,
                |ui| {
                    if ui
                        .text_input(&mut self.unix_input)
                        .placeholder(t!("ts-unix-placeholder"))
                        .clearable()
                        .w(280)
                        .changed()
                    {
                        self.active = ActiveInput::Unix;
                        self.dirty = true;
                    }
                },
            );

            w::option_row(
                ui,
                IconName::Calendar,
                t!("ts-date-input"),
                None::<&str>,
                |ui| {
                    if ui
                        .text_input(&mut self.date_input)
                        .placeholder(t!("ts-date-placeholder"))
                        .clearable()
                        .w(280)
                        .changed()
                    {
                        self.active = ActiveInput::Date;
                        self.dirty = true;
                    }
                },
            );
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if let Some(ref b) = self.breakdown {
            w::group_section(ui, t!("common-output"), |ui| {
                w::value_row(ui, t!("ts-out-local"), &b.local);
                w::value_row(ui, t!("ts-out-selected-tz"), &b.selected_tz);
                w::value_row(ui, t!("ts-out-utc-iso"), &b.utc_iso);
                w::value_row(ui, t!("ts-out-rfc3339"), &b.rfc3339);
                w::value_row(ui, t!("ts-out-rfc2822"), &b.rfc2822);
                w::value_row(ui, t!("ts-out-unix-s"), &b.unix_seconds);
                w::value_row(ui, t!("ts-out-unix-ms"), &b.unix_millis);
                w::value_row(
                    ui,
                    t!("ts-out-relative"),
                    &i18n::relative_time(b.relative_secs),
                );
                w::value_row(
                    ui,
                    t!("ts-out-weekday"),
                    &i18n::weekday(b.weekday).to_string(),
                );
                w::value_row(ui, t!("ts-out-day-of-year"), &b.day_of_year);
                w::value_row(ui, t!("ts-out-iso-week"), &b.iso_week);
            });
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        let trimmed = text.trim();
        if trimmed
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '.')
        {
            self.unix_input = trimmed.to_owned();
            self.active = ActiveInput::Unix;
        } else {
            self.date_input = trimmed.to_owned();
            self.active = ActiveInput::Date;
        }
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        self.breakdown.as_ref().map(|b| b.utc_iso.as_str())
    }
}
