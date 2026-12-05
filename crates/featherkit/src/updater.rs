//! In-app GitHub Releases updater using native OS HTTPS transport (WinHTTP on Windows, `curl` on Unix).
//!
//! Keeps FeatherKit completely free of async runtimes and TLS crates while respecting system
//! proxies, verifying SHA-256 checksums, and supporting both portable self-replacement and NSIS
//! installer hand-off.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cpui::Ui;
use featherkit_core::update::{
    AssetPlan, GITHUB_LATEST_API_URL, InstallKind, ReleaseAsset, ReleaseInfo, UpdateCheck, Version,
    detect_install_kind_from_paths, evaluate_update, find_expected_sha256, parse_github_release,
    verify_sha256_file,
};

use crate::widgets::job::{Job, ProgressJob};

/// Maximum JSON/text response size accepted from GitHub API / `SHA256SUMS.txt` (2 MiB).
const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;
/// Minimum byte increment between UI progress wakes (~64 KiB).
const PROGRESS_STEP_BYTES: u64 = 64 * 1024;
/// File suffix used while renaming the running portable executable during self-update.
const OLD_BINARY_SUFFIX: &str = "old";
/// File suffix used for the staged new portable executable.
const NEW_BINARY_SUFFIX: &str = "new";

/// Categorized error returned by update check, download, verification, or apply stages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    NoReleases,
    RateLimited,
    Cancelled,
    ChecksumMismatch,
    InvalidBinary,
    HttpStatus(u32),
    Network(String),
    Parse(String),
    Io(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoReleases => write!(f, "No published releases found on GitHub yet."),
            Self::RateLimited => write!(f, "GitHub API rate limit exceeded. Try again later."),
            Self::Cancelled => write!(f, "Download cancelled."),
            Self::ChecksumMismatch => write!(f, "SHA-256 checksum verification failed."),
            Self::InvalidBinary => write!(f, "Downloaded file is not a valid Windows executable."),
            Self::HttpStatus(code) => write!(f, "GitHub returned HTTP {code}."),
            Self::Network(msg) | Self::Parse(msg) | Self::Io(msg) => write!(f, "{msg}"),
        }
    }
}

/// Current stage of an active download job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadPhase {
    Downloading,
    Verifying,
}

/// Incremental progress snapshot emitted by the background download job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub phase: DownloadPhase,
    pub downloaded: u64,
    pub total: Option<u64>,
}

impl DownloadProgress {
    /// Returns a 0.0..=1.0 completion ratio when the total byte size is known.
    pub fn fraction(&self) -> Option<f64> {
        let total = self.total.filter(|&t| t > 0)?;
        Some((self.downloaded as f64 / total as f64).clamp(0.0, 1.0))
    }
}

/// A verified release binary ready to be installed or swapped in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadedUpdate {
    pub path: PathBuf,
    pub kind: InstallKind,
    pub asset_name: String,
    pub verified_sha256: Option<String>,
}

/// Result of applying a downloaded update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// Replacement succeeded or installer launched; the current process should exit now.
    RestartRequired,
    /// Target directory was read-only; the verified file remains in the given folder.
    SavedToFolder(PathBuf),
}

/// High-level state rendered by the Settings page and Update dialog.
#[derive(Debug, Default)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking {
        manual: bool,
    },
    UpToDate {
        latest: Version,
    },
    Available {
        release: Box<ReleaseInfo>,
        plan: AssetPlan,
    },
    Downloading {
        release: Box<ReleaseInfo>,
        plan: AssetPlan,
        progress: DownloadProgress,
    },
    Ready {
        release: Box<ReleaseInfo>,
        downloaded: DownloadedUpdate,
    },
    Error {
        error: UpdateError,
        release: Option<Box<ReleaseInfo>>,
        plan: Option<AssetPlan>,
    },
}

/// Notification produced by [`UpdateManager::poll`] for `app.rs` to react to (toasts / dialog).
#[derive(Debug, Clone)]
pub enum UpdateEvent {
    /// A manual check found that the current version is already the latest.
    UpToDate,
    /// A newer version was discovered (`manual == true` opens the dialog immediately).
    Available { version: String, manual: bool },
    /// A manual check failed (silent startup checks swallow network failures quietly).
    CheckFailed { error: UpdateError },
    /// Download and optional SHA-256 verification finished.
    DownloadReady { version: String },
    /// Download failed or was cancelled.
    DownloadFailed { error: UpdateError },
}

/// Coordinates background GitHub release checks and verified asset downloads.
#[derive(Default)]
pub struct UpdateManager {
    state: UpdateState,
    check_job: Job<(bool, Result<UpdateCheck, UpdateError>)>,
    download_job: ProgressJob<DownloadProgress, Result<DownloadedUpdate, UpdateError>>,
    cancel_flag: Option<Arc<AtomicBool>>,
}

impl UpdateManager {
    /// Returns the current updater state.
    pub fn state(&self) -> &UpdateState {
        &self.state
    }

    /// Replaces the updater state directly (used by offscreen UI smoke tests).
    #[doc(hidden)]
    pub fn set_state_for_test(&mut self, state: UpdateState) {
        self.state = state;
    }

    /// Returns whether an update check is currently in flight.
    pub fn is_checking(&self) -> bool {
        self.check_job.running()
    }

    /// Returns whether a download is currently in flight.
    pub fn is_downloading(&self) -> bool {
        self.download_job.running()
    }

    /// Returns the tag/version string of an available or ready update, if not skipped.
    pub fn badge_version(&self, skipped_version: Option<&str>) -> Option<&str> {
        let release = match &self.state {
            UpdateState::Available { release, .. }
            | UpdateState::Downloading { release, .. }
            | UpdateState::Ready { release, .. } => Some(release.as_ref()),
            _ => None,
        }?;
        if skipped_version.is_some_and(|s| s == release.tag_name) {
            return None;
        }
        Some(release.tag_name.as_str())
    }

    /// Starts a background check against GitHub's latest release endpoint.
    pub fn start_check(&mut self, ui: &Ui<'_>, manual: bool) {
        if self.check_job.running() || self.download_job.running() {
            return;
        }
        self.state = UpdateState::Checking { manual };
        self.check_job
            .spawn(ui, move || (manual, check_latest_release()));
    }

    /// Starts downloading and verifying the currently available release asset.
    pub fn start_download(&mut self, ui: &Ui<'_>) {
        if self.download_job.running() {
            return;
        }
        let (release, plan) = match &self.state {
            UpdateState::Available { release, plan } => (release.clone(), plan.clone()),
            UpdateState::Error {
                release: Some(release),
                plan: Some(plan),
                ..
            } => (release.clone(), plan.clone()),
            _ => return,
        };
        let AssetPlan::Direct { ref asset, .. } = plan else {
            return;
        };

        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Some(Arc::clone(&cancel));
        let initial = DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded: 0,
            total: (asset.size > 0).then_some(asset.size),
        };
        self.state = UpdateState::Downloading {
            release,
            plan: plan.clone(),
            progress: initial,
        };
        self.download_job.spawn(ui, move |report| {
            download_and_verify(&plan, &cancel, report)
        });
    }

    /// Signals an active download to abort cleanly.
    pub fn cancel_download(&mut self) {
        if let Some(flag) = &self.cancel_flag {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Polls in-flight background jobs without blocking and returns any user-visible event.
    pub fn poll(&mut self, skipped_version: Option<&str>) -> Option<UpdateEvent> {
        if let Some((manual, result)) = self.check_job.poll() {
            return match result {
                Ok(UpdateCheck::UpToDate { latest, .. }) => {
                    self.state = UpdateState::UpToDate { latest };
                    manual.then_some(UpdateEvent::UpToDate)
                }
                Ok(UpdateCheck::Available { release, plan, .. }) => {
                    let version = release.tag_name.clone();
                    let is_skipped = !manual && skipped_version.is_some_and(|s| s == version);
                    self.state = UpdateState::Available { release, plan };
                    if is_skipped {
                        None
                    } else {
                        Some(UpdateEvent::Available { version, manual })
                    }
                }
                Err(error) => {
                    if manual {
                        self.state = UpdateState::Error {
                            error: error.clone(),
                            release: None,
                            plan: None,
                        };
                        Some(UpdateEvent::CheckFailed { error })
                    } else {
                        // Silent startup checks fail quietly without leaving an alarming error banner.
                        self.state = UpdateState::Idle;
                        None
                    }
                }
            };
        }

        if let Some(result) = self.download_job.poll() {
            self.cancel_flag = None;
            let (release, plan) = match std::mem::take(&mut self.state) {
                UpdateState::Downloading { release, plan, .. } => (release, plan),
                other => {
                    self.state = other;
                    return None;
                }
            };
            return match result {
                Ok(downloaded) => {
                    let version = release.tag_name.clone();
                    self.state = UpdateState::Ready {
                        release,
                        downloaded,
                    };
                    Some(UpdateEvent::DownloadReady { version })
                }
                Err(UpdateError::Cancelled) => {
                    self.state = UpdateState::Available { release, plan };
                    Some(UpdateEvent::DownloadFailed {
                        error: UpdateError::Cancelled,
                    })
                }
                Err(error) => {
                    self.state = UpdateState::Error {
                        error: error.clone(),
                        release: Some(release),
                        plan: Some(plan),
                    };
                    Some(UpdateEvent::DownloadFailed { error })
                }
            };
        }

        if let Some(&progress) = self.download_job.progress()
            && let UpdateState::Downloading { progress: slot, .. } = &mut self.state
        {
            *slot = progress;
        }

        None
    }

    /// Applies the verified downloaded update (replaces portable binary or launches installer).
    pub fn apply_ready(&mut self) -> Result<ApplyOutcome, UpdateError> {
        let UpdateState::Ready { downloaded, .. } = &self.state else {
            return Err(UpdateError::Io("No downloaded update is ready.".into()));
        };
        apply_update(downloaded)
    }
}

/// Detects whether the running binary is a portable executable or an NSIS installation.
pub fn detect_install_kind() -> InstallKind {
    let Ok(exe) = std::env::current_exe() else {
        return InstallKind::Portable;
    };
    let siblings: Vec<String> = exe
        .parent()
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    let refs: Vec<&str> = siblings.iter().map(String::as_str).collect();
    detect_install_kind_from_paths(&exe, &refs)
}

/// Removes any leftover `<current_exe>.old` file from a prior portable self-update.
pub fn cleanup_old_binary() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let old_path = append_suffix(&exe, OLD_BINARY_SUFFIX);
    if !old_path.exists() {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..6 {
            if fs::remove_file(&old_path).is_ok() || !old_path.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".");
    os.push(suffix);
    PathBuf::from(os)
}

fn check_latest_release() -> Result<UpdateCheck, UpdateError> {
    let body = transport::get_text(GITHUB_LATEST_API_URL, true)?;
    let release = parse_github_release(&body).map_err(|e| UpdateError::Parse(e.to_string()))?;
    evaluate_update(env!("CARGO_PKG_VERSION"), release, detect_install_kind())
        .map_err(|e| UpdateError::Parse(e.to_string()))
}

fn download_and_verify(
    plan: &AssetPlan,
    cancel: &AtomicBool,
    on_progress: &dyn Fn(DownloadProgress),
) -> Result<DownloadedUpdate, UpdateError> {
    let AssetPlan::Direct {
        asset,
        kind,
        checksum_asset,
    } = plan
    else {
        return Err(UpdateError::Io(
            "No direct download asset is available for this platform.".into(),
        ));
    };

    let staging_dir = std::env::temp_dir().join("FeatherKit-update");
    fs::create_dir_all(&staging_dir).map_err(|e| UpdateError::Io(e.to_string()))?;

    let safe_name = sanitize_filename(&asset.name);
    let final_path = staging_dir.join(&safe_name);
    let part_path = staging_dir.join(format!("{safe_name}.part"));
    let _ = fs::remove_file(&part_path);

    let dl_result = transport::download_to_file(
        &asset.download_url,
        &part_path,
        asset.size,
        cancel,
        on_progress,
    );
    if let Err(err) = dl_result {
        let _ = fs::remove_file(&part_path);
        return Err(err);
    }

    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    fs::rename(&part_path, &final_path).map_err(|e| {
        let _ = fs::remove_file(&part_path);
        UpdateError::Io(e.to_string())
    })?;

    on_progress(DownloadProgress {
        phase: DownloadPhase::Verifying,
        downloaded: asset.size,
        total: (asset.size > 0).then_some(asset.size),
    });

    if safe_name.to_ascii_lowercase().ends_with(".exe") && !has_pe_magic(&final_path) {
        let _ = fs::remove_file(&final_path);
        return Err(UpdateError::InvalidBinary);
    }

    let verified_sha256 = verify_against_manifest(&final_path, asset, checksum_asset.as_ref())?;

    Ok(DownloadedUpdate {
        path: final_path,
        kind: *kind,
        asset_name: asset.name.clone(),
        verified_sha256,
    })
}

fn verify_against_manifest(
    file_path: &Path,
    asset: &ReleaseAsset,
    checksum_asset: Option<&ReleaseAsset>,
) -> Result<Option<String>, UpdateError> {
    let Some(manifest_asset) = checksum_asset else {
        return Ok(None);
    };
    let manifest = transport::get_text(&manifest_asset.download_url, false)?;
    let Some(expected) = find_expected_sha256(&manifest, &asset.name) else {
        return Ok(None);
    };
    match verify_sha256_file(file_path, &expected) {
        Ok(hash) => Ok(Some(hash)),
        Err(_) => {
            let _ = fs::remove_file(file_path);
            Err(UpdateError::ChecksumMismatch)
        }
    }
}

fn has_pe_magic(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic).is_ok() && magic == *b"MZ"
}

fn sanitize_filename(name: &str) -> String {
    let base = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("featherkit-update.exe");
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() || clean == "." || clean == ".." {
        "featherkit-update.exe".to_owned()
    } else {
        clean
    }
}

fn apply_update(downloaded: &DownloadedUpdate) -> Result<ApplyOutcome, UpdateError> {
    if !downloaded.path.exists() {
        return Err(UpdateError::Io(
            "Downloaded update file no longer exists.".into(),
        ));
    }

    match downloaded.kind {
        InstallKind::Installer => {
            open::that(&downloaded.path).map_err(|e| UpdateError::Io(e.to_string()))?;
            Ok(ApplyOutcome::RestartRequired)
        }
        InstallKind::Portable => apply_portable_replace(&downloaded.path),
    }
}

fn apply_portable_replace(downloaded_path: &Path) -> Result<ApplyOutcome, UpdateError> {
    let current_exe = std::env::current_exe().map_err(|e| UpdateError::Io(e.to_string()))?;
    let staged_new = append_suffix(&current_exe, NEW_BINARY_SUFFIX);
    let backup_old = append_suffix(&current_exe, OLD_BINARY_SUFFIX);

    // Stage the verified binary next to the running executable so the swap is atomic on the same volume.
    if let Err(err) = fs::copy(downloaded_path, &staged_new) {
        if err.kind() == std::io::ErrorKind::PermissionDenied {
            let dir = downloaded_path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(std::env::temp_dir);
            return Ok(ApplyOutcome::SavedToFolder(dir));
        }
        return Err(UpdateError::Io(err.to_string()));
    }

    if backup_old.exists() {
        let _ = fs::remove_file(&backup_old);
    }

    if let Err(err) = fs::rename(&current_exe, &backup_old) {
        let _ = fs::remove_file(&staged_new);
        if err.kind() == std::io::ErrorKind::PermissionDenied {
            let dir = downloaded_path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(std::env::temp_dir);
            return Ok(ApplyOutcome::SavedToFolder(dir));
        }
        return Err(UpdateError::Io(err.to_string()));
    }

    if let Err(err) = fs::rename(&staged_new, &current_exe) {
        // Roll back the running executable name if placing the new binary fails.
        let _ = fs::rename(&backup_old, &current_exe);
        let _ = fs::remove_file(&staged_new);
        return Err(UpdateError::Io(err.to_string()));
    }

    let _ = fs::remove_file(downloaded_path);

    if let Err(err) = Command::new(&current_exe).spawn() {
        return Err(UpdateError::Io(format!(
            "Updated binary in place, but failed to relaunch: {err}"
        )));
    }

    Ok(ApplyOutcome::RestartRequired)
}

#[cfg(target_os = "windows")]
mod transport {
    use std::ffi::c_void;
    use std::fs::File;
    use std::io::{BufWriter, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};

    use featherkit_core::update::parse_https_url;
    use windows_sys::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
        WINHTTP_DECOMPRESSION_FLAG_DEFLATE, WINHTTP_DECOMPRESSION_FLAG_GZIP, WINHTTP_FLAG_SECURE,
        WINHTTP_OPTION_DECOMPRESSION, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_FLAG_NUMBER64, WINHTTP_QUERY_STATUS_CODE,
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
        WinHttpSetTimeouts,
    };

    use super::{
        DownloadPhase, DownloadProgress, MAX_TEXT_BYTES, PROGRESS_STEP_BYTES, UpdateError,
    };

    struct WinHttpHandle(*mut c_void);

    impl WinHttpHandle {
        fn new(raw: *mut c_void) -> Option<Self> {
            if raw.is_null() { None } else { Some(Self(raw)) }
        }

        fn as_ptr(&self) -> *mut c_void {
            self.0
        }
    }

    impl Drop for WinHttpHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is a valid non-null WinHTTP handle owned by this wrapper.
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn os_err(context: &str) -> UpdateError {
        let err = std::io::Error::last_os_error();
        UpdateError::Network(format!("{context}: {err}"))
    }

    fn open_request(
        url: &str,
        extra_headers: &str,
        enable_decompression: bool,
        receive_timeout_ms: i32,
    ) -> Result<(WinHttpHandle, WinHttpHandle, WinHttpHandle), UpdateError> {
        let parts = parse_https_url(url).map_err(|e| UpdateError::Parse(e.to_string()))?;
        let agent = to_wide(&format!("FeatherKit/{}", env!("CARGO_PKG_VERSION")));

        // SAFETY: Standard WinHTTP session creation using wide NUL-terminated User-Agent.
        let session = unsafe {
            WinHttpHandle::new(WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            ))
            .or_else(|| {
                WinHttpHandle::new(WinHttpOpen(
                    agent.as_ptr(),
                    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                ))
            })
        }
        .ok_or_else(|| os_err("WinHttpOpen"))?;

        // SAFETY: Valid session handle with bounded millisecond timeouts.
        unsafe {
            let _ =
                WinHttpSetTimeouts(session.as_ptr(), 15_000, 15_000, 15_000, receive_timeout_ms);
        }

        let host_w = to_wide(&parts.host);
        // SAFETY: `session` is valid and `host_w` is NUL-terminated UTF-16.
        let connect = WinHttpHandle::new(unsafe {
            WinHttpConnect(session.as_ptr(), host_w.as_ptr(), parts.port, 0)
        })
        .ok_or_else(|| os_err("WinHttpConnect"))?;

        let verb_w = to_wide("GET");
        let path_w = to_wide(&parts.path_and_query);
        // SAFETY: `connect` is valid and strings are NUL-terminated UTF-16.
        let request = WinHttpHandle::new(unsafe {
            WinHttpOpenRequest(
                connect.as_ptr(),
                verb_w.as_ptr(),
                path_w.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            )
        })
        .ok_or_else(|| os_err("WinHttpOpenRequest"))?;

        // Allow HTTPS->HTTPS redirects (e.g. GitHub Release -> objects.githubusercontent.com)
        // while refusing any downgrade to plain HTTP.
        let redirect_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        // SAFETY: Passing a valid pointer and size of `u32` for `WINHTTP_OPTION_REDIRECT_POLICY`.
        unsafe {
            let _ = WinHttpSetOption(
                request.as_ptr(),
                WINHTTP_OPTION_REDIRECT_POLICY,
                (&redirect_policy as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }

        if enable_decompression {
            let decomp: u32 = WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE;
            // SAFETY: Passing a valid pointer and size of `u32` for `WINHTTP_OPTION_DECOMPRESSION`.
            unsafe {
                let _ = WinHttpSetOption(
                    request.as_ptr(),
                    WINHTTP_OPTION_DECOMPRESSION,
                    (&decomp as *const u32).cast(),
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }

        let headers_w = if extra_headers.is_empty() {
            None
        } else {
            Some(to_wide(extra_headers))
        };
        let (hdr_ptr, hdr_len) = match &headers_w {
            Some(w) => (w.as_ptr(), (w.len() - 1) as u32),
            None => (std::ptr::null(), 0),
        };

        // SAFETY: Sending GET request with optional NUL-terminated UTF-16 headers.
        let sent = unsafe {
            WinHttpSendRequest(
                request.as_ptr(),
                hdr_ptr,
                hdr_len,
                std::ptr::null(),
                0,
                0,
                0,
            )
        };
        if sent == 0 {
            return Err(os_err("WinHttpSendRequest"));
        }

        // SAFETY: Waits for HTTP response headers on the sent request.
        if unsafe { WinHttpReceiveResponse(request.as_ptr(), std::ptr::null_mut()) } == 0 {
            return Err(os_err("WinHttpReceiveResponse"));
        }

        let status = query_status_code(request.as_ptr())?;
        check_http_status(status)?;

        Ok((session, connect, request))
    }

    fn query_status_code(request: *mut c_void) -> Result<u32, UpdateError> {
        let mut status: u32 = 0;
        let mut len = std::mem::size_of::<u32>() as u32;
        // SAFETY: Writing numeric status code into `status` (`u32`).
        let ok = unsafe {
            WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                (&mut status as *mut u32).cast(),
                &mut len,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(os_err("WinHttpQueryHeaders(status)"));
        }
        Ok(status)
    }

    fn query_content_length(request: *mut c_void) -> Option<u64> {
        let mut content_len: u64 = 0;
        let mut len = std::mem::size_of::<u64>() as u32;
        // SAFETY: Writing numeric 64-bit content length into `content_len` (`u64`).
        let ok = unsafe {
            WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
                std::ptr::null(),
                (&mut content_len as *mut u64).cast(),
                &mut len,
                std::ptr::null_mut(),
            )
        };
        (ok != 0 && content_len > 0).then_some(content_len)
    }

    fn check_http_status(status: u32) -> Result<(), UpdateError> {
        match status {
            200..=299 => Ok(()),
            404 => Err(UpdateError::NoReleases),
            403 | 429 => Err(UpdateError::RateLimited),
            other => Err(UpdateError::HttpStatus(other)),
        }
    }

    pub fn get_text(url: &str, github_json: bool) -> Result<String, UpdateError> {
        let headers = if github_json {
            "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"
        } else {
            ""
        };
        let (_session, _connect, request) = open_request(url, headers, true, 25_000)?;
        let mut body = Vec::new();
        let mut buf = [0u8; 16 * 1024];
        loop {
            let mut bytes_read: u32 = 0;
            // SAFETY: Reading up to `buf.len()` bytes into stack buffer from valid request handle.
            let ok = unsafe {
                WinHttpReadData(
                    request.as_ptr(),
                    buf.as_mut_ptr().cast(),
                    buf.len() as u32,
                    &mut bytes_read,
                )
            };
            if ok == 0 {
                return Err(os_err("WinHttpReadData"));
            }
            if bytes_read == 0 {
                break;
            }
            if body.len() + bytes_read as usize > MAX_TEXT_BYTES {
                return Err(UpdateError::Parse("Response exceeded safety limit.".into()));
            }
            body.extend_from_slice(&buf[..bytes_read as usize]);
        }
        String::from_utf8(body).map_err(|e| UpdateError::Parse(e.to_string()))
    }

    pub fn download_to_file(
        url: &str,
        dest: &Path,
        total_hint: u64,
        cancel: &AtomicBool,
        on_progress: &dyn Fn(DownloadProgress),
    ) -> Result<(), UpdateError> {
        let (_session, _connect, request) = open_request(url, "", false, 60_000)?;
        let total =
            query_content_length(request.as_ptr()).or((total_hint > 0).then_some(total_hint));

        let file = File::create(dest).map_err(|e| UpdateError::Io(e.to_string()))?;
        let mut writer = BufWriter::new(file);
        let mut buf = [0u8; 32 * 1024];
        let mut downloaded: u64 = 0;
        let mut last_reported: u64 = 0;

        on_progress(DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded: 0,
            total,
        });

        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(UpdateError::Cancelled);
            }
            let mut bytes_read: u32 = 0;
            // SAFETY: Reading up to `buf.len()` bytes into stack buffer from valid request handle.
            let ok = unsafe {
                WinHttpReadData(
                    request.as_ptr(),
                    buf.as_mut_ptr().cast(),
                    buf.len() as u32,
                    &mut bytes_read,
                )
            };
            if ok == 0 {
                return Err(os_err("WinHttpReadData"));
            }
            if bytes_read == 0 {
                break;
            }
            writer
                .write_all(&buf[..bytes_read as usize])
                .map_err(|e| UpdateError::Io(e.to_string()))?;
            downloaded += bytes_read as u64;
            if downloaded - last_reported >= PROGRESS_STEP_BYTES {
                last_reported = downloaded;
                on_progress(DownloadProgress {
                    phase: DownloadPhase::Downloading,
                    downloaded,
                    total,
                });
            }
        }

        writer.flush().map_err(|e| UpdateError::Io(e.to_string()))?;
        on_progress(DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded,
            total: total.or(Some(downloaded)),
        });
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod transport {
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};

    use featherkit_core::update::parse_https_url;

    use super::{DownloadPhase, DownloadProgress, UpdateError};

    pub fn get_text(url: &str, github_json: bool) -> Result<String, UpdateError> {
        parse_https_url(url).map_err(|e| UpdateError::Parse(e.to_string()))?;
        let mut cmd = Command::new("curl");
        cmd.args([
            "-sSL",
            "--max-time",
            "25",
            "-w",
            "\n%{http_code}",
            "-H",
            &format!("User-Agent: FeatherKit/{}", env!("CARGO_PKG_VERSION")),
        ]);
        if github_json {
            cmd.args([
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "X-GitHub-Api-Version: 2022-11-28",
            ]);
        }
        cmd.arg(url);
        let out = cmd
            .output()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        if !out.status.success() {
            return Err(UpdateError::Network(
                String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            ));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code_str) = text.rsplit_once('\n').unwrap_or((&text, "0"));
        let code = code_str.trim().parse::<u32>().unwrap_or(0);
        match code {
            200..=299 => Ok(body.to_owned()),
            404 => Err(UpdateError::NoReleases),
            403 | 429 => Err(UpdateError::RateLimited),
            other => Err(UpdateError::HttpStatus(other)),
        }
    }

    pub fn download_to_file(
        url: &str,
        dest: &Path,
        total_hint: u64,
        cancel: &AtomicBool,
        on_progress: &dyn Fn(DownloadProgress),
    ) -> Result<(), UpdateError> {
        parse_https_url(url).map_err(|e| UpdateError::Parse(e.to_string()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        let total = (total_hint > 0).then_some(total_hint);
        on_progress(DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded: 0,
            total,
        });
        let status = Command::new("curl")
            .args([
                "-fsSL",
                "--max-time",
                "120",
                "-H",
                &format!("User-Agent: FeatherKit/{}", env!("CARGO_PKG_VERSION")),
                "-o",
            ])
            .arg(dest)
            .arg(url)
            .status()
            .map_err(|e| UpdateError::Network(e.to_string()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        if !status.success() {
            return Err(UpdateError::Network(
                "Failed to download release asset.".into(),
            ));
        }
        let downloaded = std::fs::metadata(dest)
            .map(|m| m.len())
            .unwrap_or(total_hint);
        on_progress(DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded,
            total: total.or(Some(downloaded)),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_filename_strips_paths_and_bad_chars() {
        assert_eq!(
            sanitize_filename("FeatherKit-0.2.0-windows-x64-portable.exe"),
            "FeatherKit-0.2.0-windows-x64-portable.exe"
        );
        assert_eq!(sanitize_filename("../evil/app?.exe"), "app_.exe");
        assert_eq!(sanitize_filename(".."), "featherkit-update.exe");
    }

    #[test]
    fn download_progress_fraction_clamps_cleanly() {
        let p = DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded: 512,
            total: Some(1024),
        };
        assert_eq!(p.fraction(), Some(0.5));

        let unknown = DownloadProgress {
            phase: DownloadPhase::Downloading,
            downloaded: 512,
            total: None,
        };
        assert_eq!(unknown.fraction(), None);
    }
}
