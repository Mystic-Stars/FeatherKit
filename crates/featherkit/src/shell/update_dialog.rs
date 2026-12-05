//! Modal dialog for viewing GitHub Release updates, download progress, SHA-256 verification, and install actions.

use cpui::{IconName, Ui, t};
use featherkit_core::update::{
    AssetPlan, GITHUB_RELEASES_URL, InstallKind, ReleaseInfo, format_bytes,
};

use crate::updater::{DownloadPhase, UpdateError, UpdateManager, UpdateState};

/// Dialog key for the Software Update modal.
pub const UPDATE_DIALOG: (&str, &str) = ("app", "software-update");

/// User action emitted by [`show`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateDialogAction {
    StartDownload,
    CancelDownload,
    ApplyReady,
    SkipVersion(String),
    OpenUrl(String),
}

/// Converts an [`UpdateError`] into a localized user-facing string.
pub fn format_update_error(err: &UpdateError) -> String {
    match err {
        UpdateError::NoReleases => t!("update-err-no-releases").to_string(),
        UpdateError::RateLimited => t!("update-err-rate-limit").to_string(),
        UpdateError::Cancelled => t!("update-toast-cancelled").to_string(),
        UpdateError::ChecksumMismatch => t!("update-err-checksum").to_string(),
        UpdateError::InvalidBinary => t!("update-err-invalid-binary").to_string(),
        UpdateError::HttpStatus(status) => t!("update-err-http", status = *status).to_string(),
        UpdateError::Network(detail) | UpdateError::Parse(detail) | UpdateError::Io(detail) => {
            t!("update-err-generic", detail = detail).to_string()
        }
    }
}

/// Renders the Software Update dialog whenever [`UPDATE_DIALOG`] is open.
pub fn show(ui: &mut Ui<'_>, updater: &UpdateManager) -> Option<UpdateDialogAction> {
    let mut action: Option<UpdateDialogAction> = None;
    let mut close = false;
    let current_ver = env!("CARGO_PKG_VERSION");

    ui.dialog(UPDATE_DIALOG)
        .title(t!("update-dialog-title"))
        .children(|ui| match updater.state() {
            UpdateState::Available { release, plan } => {
                release_header(ui, current_ver, release, Some(plan));
                release_notes(ui, &release.body);
                ui.row()
                    .w_fill()
                    .pt(4)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        if ui
                            .button(t!("update-open-github"))
                            .link()
                            .small()
                            .icon_end(IconName::ExternalLink)
                            .clicked()
                        {
                            action = Some(UpdateDialogAction::OpenUrl(release.html_url.clone()));
                        }
                        if ui
                            .button(t!("update-skip-version"))
                            .ghost()
                            .small()
                            .clicked()
                        {
                            action =
                                Some(UpdateDialogAction::SkipVersion(release.tag_name.clone()));
                            close = true;
                        }
                        ui.spacer();
                        if ui.button(t!("update-later")).outline().clicked() {
                            close = true;
                        }
                        match plan {
                            AssetPlan::Direct { .. } => {
                                if ui
                                    .button(t!("update-download-btn"))
                                    .primary()
                                    .icon(IconName::Download)
                                    .clicked()
                                {
                                    action = Some(UpdateDialogAction::StartDownload);
                                }
                            }
                            AssetPlan::ManualOnly => {
                                if ui
                                    .button(t!("update-open-download"))
                                    .primary()
                                    .icon_end(IconName::ExternalLink)
                                    .clicked()
                                {
                                    action =
                                        Some(UpdateDialogAction::OpenUrl(release.html_url.clone()));
                                    close = true;
                                }
                            }
                        }
                    });
            }
            UpdateState::Downloading {
                release,
                plan,
                progress,
            } => {
                release_header(ui, current_ver, release, Some(plan));
                let asset_name = match plan {
                    AssetPlan::Direct { asset, .. } => asset.name.as_str(),
                    AssetPlan::ManualOnly => release.tag_name.as_str(),
                };
                ui.column()
                    .w_fill()
                    .p(14)
                    .gap(10)
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| match progress.phase {
                        DownloadPhase::Downloading => {
                            ui.row().w_fill().items_center().gap(8).children(|ui| {
                                ui.text(t!("update-downloading", name = asset_name))
                                    .font_medium()
                                    .w_fill()
                                    .truncate();
                                let bytes_label = match progress.total {
                                    Some(total) if total > 0 => t!(
                                        "update-downloading-bytes",
                                        downloaded = format_bytes(progress.downloaded),
                                        total = format_bytes(total)
                                    )
                                    .to_string(),
                                    _ => t!(
                                        "update-downloading-unknown",
                                        downloaded = format_bytes(progress.downloaded)
                                    )
                                    .to_string(),
                                };
                                ui.text(bytes_label).text_sm().muted().mono();
                            });
                            if let Some(frac) = progress.fraction() {
                                ui.row().w_fill().gap(10).items_center().children(|ui| {
                                    ui.progress(frac).w_fill();
                                    ui.text(format_args!("{:.0}%", frac * 100.0))
                                        .text_sm()
                                        .muted()
                                        .mono();
                                });
                            } else {
                                ui.row().gap(8).items_center().children(|ui| {
                                    ui.spinner();
                                    ui.text(t!(
                                        "update-downloading-unknown",
                                        downloaded = format_bytes(progress.downloaded)
                                    ))
                                    .text_sm()
                                    .muted();
                                });
                            }
                        }
                        DownloadPhase::Verifying => {
                            ui.row().gap(10).items_center().children(|ui| {
                                ui.spinner();
                                ui.text(t!("update-verifying")).font_medium();
                            });
                        }
                    });
                ui.row()
                    .w_fill()
                    .pt(4)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        ui.spacer();
                        if ui
                            .button(t!("update-cancel"))
                            .outline()
                            .disabled(progress.phase == DownloadPhase::Verifying)
                            .clicked()
                        {
                            action = Some(UpdateDialogAction::CancelDownload);
                        }
                    });
            }
            UpdateState::Ready {
                release,
                downloaded,
            } => {
                release_header(ui, current_ver, release, None);
                let desc = match downloaded.kind {
                    InstallKind::Portable => t!("update-ready-desc-portable"),
                    InstallKind::Installer => t!("update-ready-desc-installer"),
                };
                ui.alert(desc)
                    .title(t!(
                        "update-ready-title",
                        version = release.tag_name.as_str()
                    ))
                    .success();
                if let Some(hash) = &downloaded.verified_sha256 {
                    let short = &hash[..hash.len().min(16)];
                    let success_color = ui.theme().success;
                    ui.row().gap(6).items_center().children(|ui| {
                        ui.icon(IconName::ShieldCheck)
                            .size(15)
                            .text_color(success_color);
                        ui.text(t!("update-ready-sha256", hash = format!("{short}…")))
                            .text_sm()
                            .muted()
                            .mono();
                    });
                }
                ui.row()
                    .w_fill()
                    .pt(4)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        if ui
                            .button(t!("update-open-github"))
                            .link()
                            .small()
                            .icon_end(IconName::ExternalLink)
                            .clicked()
                        {
                            action = Some(UpdateDialogAction::OpenUrl(release.html_url.clone()));
                        }
                        ui.spacer();
                        if ui.button(t!("update-later")).outline().clicked() {
                            close = true;
                        }
                        if ui
                            .button(t!("settings-update-install"))
                            .primary()
                            .icon(IconName::Rocket)
                            .clicked()
                        {
                            action = Some(UpdateDialogAction::ApplyReady);
                        }
                    });
            }
            UpdateState::Error {
                error,
                release,
                plan,
            } => {
                if let Some(rel) = release {
                    release_header(ui, current_ver, rel, plan.as_ref());
                }
                ui.alert(format_update_error(error))
                    .title(t!("common-error"))
                    .danger();
                let url = release
                    .as_ref()
                    .map(|r| r.html_url.clone())
                    .unwrap_or_else(|| GITHUB_RELEASES_URL.to_owned());
                ui.row()
                    .w_fill()
                    .pt(4)
                    .gap(8)
                    .items_center()
                    .children(|ui| {
                        if ui
                            .button(t!("update-open-download"))
                            .link()
                            .small()
                            .icon_end(IconName::ExternalLink)
                            .clicked()
                        {
                            action = Some(UpdateDialogAction::OpenUrl(url));
                        }
                        ui.spacer();
                        if ui.button(t!("update-later")).outline().clicked() {
                            close = true;
                        }
                        if matches!(plan, Some(AssetPlan::Direct { .. }))
                            && ui
                                .button(t!("update-retry"))
                                .primary()
                                .icon(IconName::Refresh)
                                .clicked()
                        {
                            action = Some(UpdateDialogAction::StartDownload);
                        }
                    });
            }
            UpdateState::UpToDate { latest } => {
                ui.alert(t!(
                    "settings-update-desc-uptodate",
                    version = latest.to_string()
                ))
                .success();
                ui.row().w_fill().pt(4).children(|ui| {
                    ui.spacer();
                    if ui.button(t!("update-later")).outline().clicked() {
                        close = true;
                    }
                });
            }
            UpdateState::Checking { .. } => {
                ui.row().py(12).gap(10).items_center().children(|ui| {
                    ui.spinner();
                    ui.text(t!("settings-update-desc-checking")).muted();
                });
            }
            UpdateState::Idle => {
                close = true;
            }
        });

    if close {
        ui.close_dialog(UPDATE_DIALOG);
    }

    action
}

fn release_header(
    ui: &mut Ui<'_>,
    current_ver: &str,
    release: &ReleaseInfo,
    plan: Option<&AssetPlan>,
) {
    ui.column().w_fill().gap(8).children(|ui| {
        ui.text(t!(
            "update-available-title",
            version = release.tag_name.as_str()
        ))
        .font_semibold();
        ui.flow().w_fill().gap(6).items_center().children(|ui| {
            ui.badge(t!(
                "update-current-to-latest",
                current = current_ver,
                latest = release.tag_name.as_str()
            ))
            .primary()
            .icon(IconName::Tag);

            if let Some(AssetPlan::Direct {
                asset,
                kind,
                checksum_asset,
            }) = plan
            {
                let kind_label = match kind {
                    InstallKind::Portable => t!("update-kind-portable"),
                    InstallKind::Installer => t!("update-kind-installer"),
                };
                if asset.size > 0 {
                    ui.badge(format!("{kind_label} · {}", format_bytes(asset.size)));
                } else {
                    ui.badge(kind_label);
                }
                if checksum_asset.is_some() {
                    ui.badge(t!("update-sha256-available"))
                        .success()
                        .icon(IconName::ShieldCheck);
                }
            }
        });
    });
}

fn release_notes(ui: &mut Ui<'_>, body: &str) {
    let trimmed = body.trim();
    ui.column().w_fill().gap(6).children(|ui| {
        ui.text(t!("update-notes-label"))
            .text_sm()
            .font_semibold()
            .muted();
        ui.scroll()
            .w_fill()
            .max_h(190)
            .p(12)
            .gap(4)
            .bg_muted()
            .rounded_md()
            .children(|ui| {
                if trimmed.is_empty() {
                    ui.text(t!("update-notes-empty")).text_sm().muted();
                } else {
                    for line in trimmed.lines() {
                        let clean = line.trim_end();
                        if clean.is_empty() {
                            ui.column().h(4).children(|_| {});
                        } else if let Some(h) = clean
                            .strip_prefix("### ")
                            .or_else(|| clean.strip_prefix("## "))
                            .or_else(|| clean.strip_prefix("# "))
                        {
                            ui.text(h).text_sm().font_semibold();
                        } else {
                            ui.text(clean).text_sm().selectable();
                        }
                    }
                }
            });
    });
}
