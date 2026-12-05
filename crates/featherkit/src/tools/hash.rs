//! Hash / Checksum & HMAC generator for text and streaming files.

use std::path::PathBuf;

use cpui::{FileDialog, IconName, Ui, t};
use featherkit_core::CoreResult;
use featherkit_core::generate::hash::{
    HashAlgorithm, HashEntry, HashOptions, digests_match, hash_bytes, hash_file,
};

use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SourceTab {
    #[default]
    Text,
    File,
}

/// UI state for the Hash / Checksum tool.
pub struct HashTool {
    tab: SourceTab,
    enabled: [bool; 8],
    uppercase: bool,
    hmac_enabled: bool,
    hmac_key: String,
    text_input: String,
    file_path: Option<PathBuf>,
    file_size: u64,
    expected: String,
    results: Vec<HashEntry>,
    error: Option<String>,
    dirty: bool,
    file_job: w::ProgressJob<f64, CoreResult<Vec<HashEntry>>>,
}

impl Default for HashTool {
    fn default() -> Self {
        Self {
            tab: SourceTab::Text,
            // Default: MD5, SHA-1, SHA-256, SHA-512 enabled
            enabled: [true, true, true, false, true, false, false, false],
            uppercase: false,
            hmac_enabled: false,
            hmac_key: String::new(),
            text_input: String::new(),
            file_path: None,
            file_size: 0,
            expected: String::new(),
            results: Vec::new(),
            error: None,
            dirty: false,
            file_job: w::ProgressJob::default(),
        }
    }
}

impl HashTool {
    fn build_options(&self) -> HashOptions {
        let algorithms = HashAlgorithm::ALL
            .iter()
            .zip(self.enabled.iter())
            .filter_map(|(&alg, &on)| on.then_some(alg))
            .collect();
        HashOptions {
            algorithms,
            uppercase: self.uppercase,
            hmac_enabled: self.hmac_enabled,
            hmac_key: self.hmac_key.clone(),
        }
    }

    fn recompute(&mut self, ui: &Ui<'_>) {
        self.error = None;
        let opts = self.build_options();
        match self.tab {
            SourceTab::Text => {
                if self.text_input.is_empty() {
                    self.results.clear();
                } else {
                    self.results = hash_bytes(self.text_input.as_bytes(), &opts);
                }
            }
            SourceTab::File => {
                let Some(path) = self.file_path.clone() else {
                    self.results.clear();
                    return;
                };
                self.file_job
                    .spawn(ui, move |report| hash_file(&path, &opts, report));
            }
        }
    }

    fn set_file(&mut self, path: PathBuf) {
        self.file_size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        self.file_path = Some(path);
        self.tab = SourceTab::File;
        self.dirty = true;
    }
}

impl Tool for HashTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        if let Some(res) = self.file_job.poll() {
            match res {
                Ok(entries) => {
                    self.results = entries;
                    self.error = None;
                }
                Err(err) => {
                    self.results.clear();
                    self.error = Some(err.to_string());
                }
            }
        }

        let open_key = ("hash", "open-file");
        if let Some(paths) = ui.file_dialog_result(open_key)
            && let Some(path) = paths.first()
        {
            self.set_file(path.clone());
        }

        let tabs = [
            (SourceTab::Text, t!("hash-tab-text")),
            (SourceTab::File, t!("hash-tab-file")),
        ];
        if ui.tabs(&mut self.tab, &tabs).line().changed() {
            self.dirty = true;
        }

        w::group(ui, |ui| {
            w::option_row(
                ui,
                IconName::Hash,
                t!("hash-algorithms"),
                None::<&str>,
                |_| {},
            );
            ui.flow()
                .w_fill()
                .px(16)
                .pb(12)
                .gap_x(16)
                .gap_y(8)
                .children(|ui| {
                    for (i, &alg) in HashAlgorithm::ALL.iter().enumerate() {
                        let disabled = self.hmac_enabled && !alg.supports_hmac();
                        if ui
                            .checkbox(&mut self.enabled[i], alg.label())
                            .disabled(disabled)
                            .changed()
                        {
                            self.dirty = true;
                        }
                    }
                });

            w::option_row(
                ui,
                IconName::Type,
                t!("common-uppercase"),
                None::<&str>,
                |ui| {
                    if ui.switch(&mut self.uppercase, "").changed() {
                        self.dirty = true;
                    }
                },
            );

            w::option_row(
                ui,
                IconName::Key,
                t!("hash-hmac"),
                Some(t!("hash-hmac-desc")),
                |ui| {
                    if ui.switch(&mut self.hmac_enabled, "").changed() {
                        self.dirty = true;
                    }
                },
            );

            if self.hmac_enabled {
                w::option_row(
                    ui,
                    IconName::Lock,
                    t!("hash-hmac-key"),
                    None::<&str>,
                    |ui| {
                        if ui
                            .text_input(&mut self.hmac_key)
                            .placeholder(t!("hash-hmac-key-placeholder"))
                            .w(280)
                            .changed()
                        {
                            self.dirty = true;
                        }
                    },
                );
            }
        });

        match self.tab {
            SourceTab::Text => {
                let spec = w::IoSpec::new("hash-text")
                    .allow_open(true)
                    .allow_swap(false);
                if w::input_panel(ui, &spec, t!("common-input"), &mut self.text_input, 6) {
                    self.dirty = true;
                }
            }
            SourceTab::File => {
                let panel_bg = crate::theme::group_bg(&ui.theme());
                ui.column()
                    .w_fill()
                    .p(16)
                    .gap(10)
                    .bg(panel_bg)
                    .rounded(crate::theme::RADIUS_PANEL)
                    .children(|ui| {
                        ui.row().w_fill().items_center().gap(12).children(|ui| {
                            if ui
                                .button(t!("hash-pick-file"))
                                .primary()
                                .icon(IconName::FileOpen)
                                .loading(self.file_job.running())
                                .clicked()
                            {
                                ui.show_file_dialog(open_key, FileDialog::open_file());
                            }
                            if let Some(ref path) = self.file_path {
                                let name =
                                    path.file_name().and_then(|s| s.to_str()).unwrap_or("file");
                                let size = w::format_byte_size(self.file_size as usize);
                                ui.text(t!("hash-file-selected", name = name, size = size))
                                    .font_medium()
                                    .truncate();
                            } else {
                                ui.text(t!("hash-file-hint")).text_sm().muted();
                            }
                        });
                        if self.file_job.running() {
                            let prog = self.file_job.progress().copied().unwrap_or(0.0);
                            ui.row().w_fill().gap(10).items_center().children(|ui| {
                                ui.progress(prog).w_fill();
                                ui.text(format_args!("{:.0}%", prog * 100.0))
                                    .text_sm()
                                    .muted();
                            });
                        }
                    });
            }
        }

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        // Verify expected digest input
        let expected_trimmed = self.expected.trim().to_owned();
        let any_match = !expected_trimmed.is_empty()
            && self
                .results
                .iter()
                .any(|e| digests_match(&e.digest, &expected_trimmed));

        w::section(ui, t!("hash-verify"), |ui| {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text_input(&mut self.expected)
                    .placeholder(t!("hash-verify-placeholder"))
                    .clearable()
                    .w_fill();
                if !expected_trimmed.is_empty() && !self.results.is_empty() {
                    if any_match {
                        ui.badge(t!("hash-matched")).success().icon(IconName::Check);
                    } else {
                        ui.badge(t!("hash-no-match")).danger().icon(IconName::Error);
                    }
                }
            });
        });

        // Results
        if !self.results.is_empty() {
            w::group_section(ui, t!("common-output"), |ui| {
                for entry in &self.results {
                    let matched = digests_match(&entry.digest, &expected_trimmed);
                    let badge = matched.then(|| t!("hash-matched"));
                    w::value_row_with_badge(
                        ui,
                        entry.algorithm.label(),
                        &entry.digest,
                        badge,
                        matched,
                    );
                }
            });
        }

        if self.dirty {
            self.recompute(ui);
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.tab = SourceTab::Text;
        self.text_input = text.to_owned();
        self.dirty = true;
    }

    fn files_dropped(&mut self, paths: &[PathBuf]) -> bool {
        if let Some(first) = paths.first() {
            self.set_file(first.clone());
            true
        } else {
            false
        }
    }

    fn output_text(&self) -> Option<&str> {
        self.results.first().map(|e| e.digest.as_str())
    }
}
