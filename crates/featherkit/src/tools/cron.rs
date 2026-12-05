//! Cron Expression Parser with upcoming schedule table and field breakdown.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::convert::cron::{CronAnalysis, parse_cron};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the Cron Parser tool.
pub struct CronTool {
    expr: String,
    with_seconds: bool,
    count: u32,
    analysis: Option<CronAnalysis>,
    error: Option<String>,
    dirty: bool,
}

impl Default for CronTool {
    fn default() -> Self {
        let mut tool = Self {
            expr: "*/15 * * * *".to_owned(),
            with_seconds: false,
            count: 10,
            analysis: None,
            error: None,
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl CronTool {
    fn recompute(&mut self) {
        self.error = None;
        if self.expr.trim().is_empty() {
            self.analysis = None;
            return;
        }
        match parse_cron(&self.expr, self.with_seconds, self.count as usize) {
            Ok(a) => self.analysis = Some(a),
            Err(err) => {
                self.analysis = None;
                self.error = Some(err.to_string());
            }
        }
    }
}

impl Tool for CronTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::CalendarCheck,
                t!("cron-expr"),
                None::<&str>,
                |ui| {
                    if ui
                        .text_input(&mut self.expr)
                        .placeholder(t!("cron-expr-placeholder"))
                        .clearable()
                        .w(260)
                        .changed()
                    {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Clock,
                t!("cron-with-seconds"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.with_seconds, "").changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(ui, IconName::Hash, t!("cron-count"), None::<&str>, |ui| {
                if ui.number_input(&mut self.count, 5..=50).w(110).changed() {
                    self.dirty = true;
                }
            });
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        } else if let Some(ref analysis) = self.analysis {
            // Human summary
            w::section(ui, t!("cron-meaning"), |ui| {
                ui.alert(&analysis.description).primary();
            });

            // Upcoming occurrences table
            w::section(ui, t!("cron-next-runs"), |ui| {
                let c_idx = t!("cron-col-index").to_string();
                let c_time = t!("cron-col-time").to_string();
                let c_rel = t!("cron-col-relative").to_string();
                let cols = [
                    TableColumn::new(&c_idx).w(52),
                    TableColumn::new(&c_time).w_fill(),
                    TableColumn::new(&c_rel).w(160),
                ];
                let h = (analysis.occurrences.len() as f32 * 30.0 + 36.0).clamp(120.0, 320.0);
                ui.table(&cols, analysis.occurrences.len())
                    .h(h)
                    .show(|row, i| {
                        let occ = &analysis.occurrences[i];
                        row.text(occ.index);
                        row.text(&occ.local_time).mono();
                        row.text(&occ.relative).muted();
                    });
            });

            // Field breakdown table
            w::section(ui, t!("cron-fields"), |ui| {
                let c_f = t!("cron-col-field").to_string();
                let c_e = t!("cron-col-expr").to_string();
                let c_d = t!("cron-col-desc").to_string();
                let cols = [
                    TableColumn::new(&c_f).w(140),
                    TableColumn::new(&c_e).w(120),
                    TableColumn::new(&c_d).w_fill(),
                ];
                let h = (analysis.fields.len() as f32 * 30.0 + 36.0).clamp(120.0, 240.0);
                ui.table(&cols, analysis.fields.len()).h(h).show(|row, i| {
                    let f = &analysis.fields[i];
                    row.text(f.field).font_medium();
                    row.text(&f.value).mono();
                    row.text(&f.meaning);
                });
            });
        }

        // Syntax cheatsheet card
        w::section(ui, t!("cron-cheatsheet"), |ui| {
            ui.column()
                .w_fill()
                .p(12)
                .bg_surface()
                .bordered()
                .rounded_lg()
                .children(|ui| {
                    ui.text(t!("cron-cheatsheet-body")).mono().text_sm().muted();
                });
        });

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        let trimmed = text.trim();
        self.with_seconds = trimmed.split_whitespace().count() == 6;
        self.expr = trimmed.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        self.analysis.as_ref().map(|a| a.description.as_str())
    }
}
