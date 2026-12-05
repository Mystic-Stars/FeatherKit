//! GitHub Release update metadata parsing, SemVer comparison, asset selection, and SHA-256 verification.
//!
//! All network transport and OS process launching live in the desktop crate (`featherkit`);
//! this module stays pure, deterministic, and offline-testable.

use std::cmp::Ordering;
use std::fmt;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{CoreError, CoreResult};

/// GitHub repository owner for FeatherKit.
pub const GITHUB_OWNER: &str = "Mystic-Stars";
/// GitHub repository name for FeatherKit.
pub const GITHUB_REPO: &str = "FeatherKit";
/// Canonical GitHub repository URL.
pub const GITHUB_REPO_URL: &str = "https://github.com/Mystic-Stars/FeatherKit";
/// GitHub Releases index URL.
pub const GITHUB_RELEASES_URL: &str = "https://github.com/Mystic-Stars/FeatherKit/releases";
/// GitHub latest release web page URL.
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://github.com/Mystic-Stars/FeatherKit/releases/latest";
/// GitHub REST API endpoint returning the latest published release.
pub const GITHUB_LATEST_API_URL: &str =
    "https://api.github.com/repos/Mystic-Stars/FeatherKit/releases/latest";
/// GitHub Issues URL for bug reports and feature requests.
pub const GITHUB_ISSUES_URL: &str = "https://github.com/Mystic-Stars/FeatherKit/issues";
/// Changelog document on GitHub.
pub const GITHUB_CHANGELOG_URL: &str =
    "https://github.com/Mystic-Stars/FeatherKit/blob/master/CHANGELOG.md";
/// Third-party notices document on GitHub.
pub const GITHUB_NOTICES_URL: &str =
    "https://github.com/Mystic-Stars/FeatherKit/blob/master/THIRD-PARTY-NOTICES.md";
/// Expected checksum manifest filename attached to every release.
pub const SHA256SUMS_ASSET_NAME: &str = "SHA256SUMS.txt";

/// Parsed Semantic Version (`major.minor.patch[-pre]`) implementing SemVer 2.0.0 ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl Version {
    /// Parses a version string such as `"0.1.0"`, `"v1.2.3"`, or `"v1.2.3-rc.1+build.5"`.
    pub fn parse(raw: &str) -> CoreResult<Self> {
        let trimmed = raw.trim();
        let without_v = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        // Strip optional build metadata (+...) which does not affect precedence.
        let core_and_pre = without_v.split('+').next().unwrap_or("");
        let (core, pre) = match core_and_pre.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_owned())),
            Some(_) => {
                return Err(CoreError::invalid_input(format!(
                    "Invalid prerelease version: {raw}"
                )));
            }
            None => (core_and_pre, None),
        };

        let mut parts = core.split('.');
        let major = parse_part(parts.next(), raw)?;
        let minor = parse_part(parts.next(), raw)?;
        let patch = parse_part(parts.next(), raw)?;
        if parts.next().is_some() {
            return Err(CoreError::invalid_input(format!(
                "Invalid version format: {raw}"
            )));
        }

        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

fn parse_part(part: Option<&str>, raw: &str) -> CoreResult<u64> {
    let s = part.ok_or_else(|| CoreError::invalid_input(format!("Invalid version: {raw}")))?;
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CoreError::invalid_input(format!("Invalid version: {raw}")));
    }
    s.parse::<u64>()
        .map_err(|_| CoreError::invalid_input(format!("Version number overflow: {raw}")))
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| compare_prerelease(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// SemVer 2.0.0 prerelease precedence: absence of prerelease > presence of prerelease.
fn compare_prerelease(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(lhs), Some(rhs)) => {
            let mut l_ids = lhs.split('.');
            let mut r_ids = rhs.split('.');
            loop {
                match (l_ids.next(), r_ids.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(l), Some(r)) => {
                        let ord = match (l.parse::<u64>(), r.parse::<u64>()) {
                            (Ok(ln), Ok(rn)) => ln.cmp(&rn),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => l.cmp(r),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

/// How the running FeatherKit executable was distributed/installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    /// Standalone single-file executable that can be replaced in place.
    Portable,
    /// Installed via Windows NSIS setup wizard.
    Installer,
}

/// Classifies the current installation mode from the executable path and sibling filenames.
pub fn detect_install_kind_from_paths(exe_path: &Path, sibling_names: &[&str]) -> InstallKind {
    let has_uninstaller = sibling_names.iter().any(|name| {
        let lower = name.to_ascii_lowercase();
        lower.starts_with("uninstall") && lower.ends_with(".exe")
    });
    if has_uninstaller {
        return InstallKind::Installer;
    }

    let path_lower = exe_path.to_string_lossy().to_ascii_lowercase();
    if path_lower.contains("\\programs\\featherkit\\")
        || path_lower.contains("\\program files\\featherkit\\")
        || path_lower.contains("\\program files (x86)\\featherkit\\")
    {
        return InstallKind::Installer;
    }

    InstallKind::Portable
}

/// A single downloadable file attached to a GitHub Release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
}

/// Normalized metadata for a GitHub Release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: Version,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub published_at: String,
    pub prerelease: bool,
    pub draft: bool,
    pub assets: Vec<ReleaseAsset>,
}

/// How an available update should be downloaded and applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetPlan {
    /// Download `asset`, optionally verify with `checksum_asset`, and apply according to `kind`.
    Direct {
        asset: ReleaseAsset,
        kind: InstallKind,
        checksum_asset: Option<ReleaseAsset>,
    },
    /// No compatible direct asset found; open the GitHub Release page instead.
    ManualOnly,
}

/// Outcome of comparing the running version against the latest GitHub Release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheck {
    UpToDate {
        current: Version,
        latest: Version,
    },
    Available {
        current: Version,
        release: Box<ReleaseInfo>,
        plan: AssetPlan,
    },
}

/// Parsed HTTPS URL components used by the native HTTP transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpsUrlParts {
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
}

/// Validates an HTTPS URL and extracts host, port, and request target path/query.
pub fn parse_https_url(raw: &str) -> CoreResult<HttpsUrlParts> {
    let parsed = url::Url::parse(raw)
        .map_err(|err| CoreError::invalid_input(format!("Invalid URL '{raw}': {err}")))?;
    if parsed.scheme() != "https" {
        return Err(CoreError::invalid_input(format!(
            "Only HTTPS URLs are permitted: {raw}"
        )));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| CoreError::invalid_input(format!("URL missing host: {raw}")))?
        .to_owned();
    let port = parsed.port_or_known_default().unwrap_or(443);
    let mut path_and_query = parsed.path().to_owned();
    if path_and_query.is_empty() {
        path_and_query.push('/');
    }
    if let Some(query) = parsed.query() {
        path_and_query.push('?');
        path_and_query.push_str(query);
    }
    Ok(HttpsUrlParts {
        host,
        port,
        path_and_query,
    })
}

#[derive(Deserialize)]
struct RawRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

#[derive(Deserialize)]
struct RawAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parses the JSON payload returned by GitHub's `/repos/{owner}/{repo}/releases/latest` endpoint.
pub fn parse_github_release(json: &str) -> CoreResult<ReleaseInfo> {
    let raw: RawRelease = serde_json::from_str(json).map_err(|err| {
        CoreError::parse(
            format!("Failed to parse GitHub release JSON: {err}"),
            None,
            None,
        )
    })?;
    let version = Version::parse(&raw.tag_name)?;
    parse_https_url(&raw.html_url)?;

    let mut assets = Vec::with_capacity(raw.assets.len());
    for asset in raw.assets {
        if parse_https_url(&asset.browser_download_url).is_ok() {
            assets.push(ReleaseAsset {
                name: asset.name,
                download_url: asset.browser_download_url,
                size: asset.size,
            });
        }
    }

    let title = raw
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| raw.tag_name.clone());

    Ok(ReleaseInfo {
        tag_name: raw.tag_name,
        version,
        name: title,
        body: raw.body.unwrap_or_default(),
        html_url: raw.html_url,
        published_at: raw.published_at.unwrap_or_default(),
        prerelease: raw.prerelease,
        draft: raw.draft,
        assets,
    })
}

/// Picks the best Windows x64 update asset for `install_kind` along with `SHA256SUMS.txt` if attached.
pub fn select_windows_asset(release: &ReleaseInfo, install_kind: InstallKind) -> AssetPlan {
    let checksum_asset = release
        .assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower == "sha256sums.txt" || lower == "checksums.txt" || lower.ends_with(".sha256")
        })
        .cloned();

    let is_exe = |a: &&ReleaseAsset| a.name.to_ascii_lowercase().ends_with(".exe");
    let is_msi = |a: &&ReleaseAsset| a.name.to_ascii_lowercase().ends_with(".msi");
    let is_installer_name = |name: &str| {
        let lower = name.to_ascii_lowercase();
        lower.contains("setup") || lower.contains("installer")
    };
    let is_portable_name = |name: &str| {
        let lower = name.to_ascii_lowercase();
        lower.contains("portable") || (!is_installer_name(&lower) && lower.ends_with(".exe"))
    };
    let is_not_arm64 = |a: &&ReleaseAsset| {
        let lower = a.name.to_ascii_lowercase();
        !lower.contains("arm64") && !lower.contains("aarch64")
    };

    let portable = release
        .assets
        .iter()
        .find(|a| is_exe(a) && is_not_arm64(a) && a.name.to_ascii_lowercase().contains("portable"))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| is_exe(a) && is_not_arm64(a) && is_portable_name(&a.name))
        })
        .cloned();

    let installer = release
        .assets
        .iter()
        .find(|a| is_exe(a) && is_not_arm64(a) && is_installer_name(&a.name))
        .or_else(|| release.assets.iter().find(|a| is_msi(a) && is_not_arm64(a)))
        .cloned();

    let chosen = match install_kind {
        InstallKind::Portable => portable
            .map(|a| (a, InstallKind::Portable))
            .or_else(|| installer.map(|a| (a, InstallKind::Installer))),
        InstallKind::Installer => installer
            .map(|a| (a, InstallKind::Installer))
            .or_else(|| portable.map(|a| (a, InstallKind::Portable))),
    };

    match chosen {
        Some((asset, kind)) => AssetPlan::Direct {
            asset,
            kind,
            checksum_asset,
        },
        None => AssetPlan::ManualOnly,
    }
}

/// Evaluates whether `release` is newer than `current_version` and prepares the asset plan.
pub fn evaluate_update(
    current_version: &str,
    release: ReleaseInfo,
    install_kind: InstallKind,
) -> CoreResult<UpdateCheck> {
    let current = Version::parse(current_version)?;
    if release.draft || release.version <= current {
        return Ok(UpdateCheck::UpToDate {
            current,
            latest: release.version,
        });
    }
    let plan = select_windows_asset(&release, install_kind);
    Ok(UpdateCheck::Available {
        current,
        release: Box::new(release),
        plan,
    })
}

/// Parses a `SHA256SUMS.txt` file into `(lowercase_hex_digest, filename)` pairs.
pub fn parse_sha256sums(text: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(rest) = parts.next() else {
            continue;
        };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let name = rest.trim_start();
        let name = name.strip_prefix('*').unwrap_or(name);
        let name = name
            .strip_prefix("./")
            .or_else(|| name.strip_prefix(".\\"))
            .unwrap_or(name);
        if !name.is_empty() {
            entries.push((hash.to_ascii_lowercase(), name.to_owned()));
        }
    }
    entries
}

/// Looks up the expected lowercase SHA-256 hex digest for `filename` inside a checksum manifest.
pub fn find_expected_sha256(sums_text: &str, filename: &str) -> Option<String> {
    let target = filename.to_ascii_lowercase();
    parse_sha256sums(sums_text)
        .into_iter()
        .find(|(_, name)| {
            let candidate = name.rsplit(['/', '\\']).next().unwrap_or(name);
            candidate.to_ascii_lowercase() == target
        })
        .map(|(hash, _)| hash)
}

/// Computes lowercase hex SHA-256 of `bytes` and compares it against `expected_hex`.
pub fn verify_sha256_bytes(bytes: &[u8], expected_hex: &str) -> CoreResult<String> {
    let expected = normalize_sha256(expected_hex)?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual = format_hex(&hasher.finalize());
    if actual != expected {
        return Err(CoreError::invalid_input(format!(
            "SHA-256 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(actual)
}

/// Streams a file on disk to compute its SHA-256 and verifies it against `expected_hex`.
pub fn verify_sha256_file(path: &Path, expected_hex: &str) -> CoreResult<String> {
    let expected = normalize_sha256(expected_hex)?;
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    let actual = format_hex(&hasher.finalize());
    if actual != expected {
        return Err(CoreError::invalid_input(format!(
            "SHA-256 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(actual)
}

fn normalize_sha256(hex: &str) -> CoreResult<String> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(CoreError::invalid_input(format!(
            "Invalid SHA-256 digest: {trimmed}"
        )));
    }
    Ok(trimmed.to_ascii_lowercase())
}

fn format_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Formats a byte count into a compact human-readable label (`"1.8 MB"`, `"640 KB"`).
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parsing_and_ordering() {
        let v010 = Version::parse("v0.1.0").unwrap();
        let v020_rc1 = Version::parse("0.2.0-rc.1").unwrap();
        let v020_rc2 = Version::parse("0.2.0-rc.2+meta").unwrap();
        let v020 = Version::parse("V0.2.0").unwrap();
        let v100 = Version::parse("1.0.0").unwrap();

        assert_eq!(v010.to_string(), "0.1.0");
        assert_eq!(v020_rc1.to_string(), "0.2.0-rc.1");
        assert!(v010 < v020_rc1);
        assert!(v020_rc1 < v020_rc2);
        assert!(v020_rc2 < v020);
        assert!(v020 < v100);

        assert!(Version::parse("").is_err());
        assert!(Version::parse("1.2").is_err());
        assert!(Version::parse("1.2.3.4").is_err());
        assert!(Version::parse("1.2.x").is_err());
        assert!(Version::parse("1.2.3-").is_err());
    }

    #[test]
    fn parse_release_and_select_assets() {
        let payload = r###"{
            "tag_name": "v0.2.0",
            "name": "FeatherKit 0.2.0",
            "body": "## Changes\n- Added GitHub updater",
            "html_url": "https://github.com/Mystic-Stars/FeatherKit/releases/tag/v0.2.0",
            "published_at": "2026-12-06T08:00:00Z",
            "prerelease": false,
            "draft": false,
            "assets": [
                {
                    "name": "FeatherKit-0.2.0-windows-x64-portable.exe",
                    "browser_download_url": "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.2.0/FeatherKit-0.2.0-windows-x64-portable.exe",
                    "size": 5242880
                },
                {
                    "name": "FeatherKit-0.2.0-windows-x64-setup.exe",
                    "browser_download_url": "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.2.0/FeatherKit-0.2.0-windows-x64-setup.exe",
                    "size": 4194304
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.2.0/SHA256SUMS.txt",
                    "size": 220
                }
            ]
        }"###;

        let release = parse_github_release(payload).unwrap();
        assert_eq!(release.version, Version::parse("0.2.0").unwrap());
        assert_eq!(release.assets.len(), 3);

        let portable_check =
            evaluate_update("0.1.0", release.clone(), InstallKind::Portable).unwrap();
        match portable_check {
            UpdateCheck::Available {
                plan:
                    AssetPlan::Direct {
                        asset,
                        kind,
                        checksum_asset,
                    },
                ..
            } => {
                assert_eq!(kind, InstallKind::Portable);
                assert!(asset.name.contains("portable"));
                assert_eq!(checksum_asset.unwrap().name, "SHA256SUMS.txt");
            }
            other => panic!("unexpected portable check: {other:?}"),
        }

        let installer_check =
            evaluate_update("0.1.0", release.clone(), InstallKind::Installer).unwrap();
        match installer_check {
            UpdateCheck::Available {
                plan: AssetPlan::Direct { asset, kind, .. },
                ..
            } => {
                assert_eq!(kind, InstallKind::Installer);
                assert!(asset.name.contains("setup"));
            }
            other => panic!("unexpected installer check: {other:?}"),
        }

        let same_check = evaluate_update("0.2.0", release, InstallKind::Portable).unwrap();
        assert!(matches!(same_check, UpdateCheck::UpToDate { .. }));
    }

    #[test]
    fn fallback_when_preferred_asset_missing() {
        let release = ReleaseInfo {
            tag_name: "v0.3.0".into(),
            version: Version::parse("0.3.0").unwrap(),
            name: "v0.3.0".into(),
            body: String::new(),
            html_url: "https://github.com/Mystic-Stars/FeatherKit/releases/tag/v0.3.0".into(),
            published_at: String::new(),
            prerelease: false,
            draft: false,
            assets: vec![ReleaseAsset {
                name: "FeatherKit-0.3.0-windows-x64-setup.exe".into(),
                download_url: "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.3.0/FeatherKit-0.3.0-windows-x64-setup.exe".into(),
                size: 1234,
            }],
        };

        // Portable install must recognize the fallback asset is an installer, not a portable exe.
        let plan = select_windows_asset(&release, InstallKind::Portable);
        assert!(matches!(
            plan,
            AssetPlan::Direct {
                kind: InstallKind::Installer,
                ..
            }
        ));
    }

    #[test]
    fn sha256sums_parsing_and_verification() {
        let data = b"hello featherkit";
        let expected = "7a1d4f6215c26eb5ec4841c7d85a08088267d392784819598d7303505926f14a";
        // Compute exact expected digest dynamically with verify helper round-trip
        let mut h = Sha256::new();
        h.update(data);
        let actual = format_hex(&h.finalize());
        assert_ne!(actual, expected);

        let manifest = format!(
            "# checksums\n{actual}  FeatherKit-0.2.0-windows-x64-portable.exe\n{expected} *./FeatherKit-0.2.0-windows-x64-setup.exe\n"
        );
        assert_eq!(
            find_expected_sha256(&manifest, "FeatherKit-0.2.0-windows-x64-portable.exe").as_deref(),
            Some(actual.as_str())
        );
        assert_eq!(
            find_expected_sha256(&manifest, "featherkit-0.2.0-windows-x64-setup.exe").as_deref(),
            Some(expected)
        );
        assert!(find_expected_sha256(&manifest, "missing.exe").is_none());

        assert_eq!(verify_sha256_bytes(data, &actual).unwrap(), actual);
        assert!(verify_sha256_bytes(data, expected).is_err());
        assert!(verify_sha256_bytes(data, "not-a-hash").is_err());
    }

    #[test]
    fn install_kind_detection_rules() {
        assert_eq!(
            detect_install_kind_from_paths(
                Path::new(r"C:\Users\dev\Desktop\FeatherKit.exe"),
                &["FeatherKit.exe"]
            ),
            InstallKind::Portable
        );
        assert_eq!(
            detect_install_kind_from_paths(
                Path::new(r"D:\Tools\FeatherKit\featherkit.exe"),
                &["featherkit.exe", "uninstall.exe"]
            ),
            InstallKind::Installer
        );
        assert_eq!(
            detect_install_kind_from_paths(
                Path::new(r"C:\Users\dev\AppData\Local\Programs\FeatherKit\featherkit.exe"),
                &["featherkit.exe"]
            ),
            InstallKind::Installer
        );
    }

    #[test]
    fn https_url_validation() {
        let parts = parse_https_url(
            "https://api.github.com/repos/Mystic-Stars/FeatherKit/releases/latest?per_page=1",
        )
        .unwrap();
        assert_eq!(parts.host, "api.github.com");
        assert_eq!(parts.port, 443);
        assert_eq!(
            parts.path_and_query,
            "/repos/Mystic-Stars/FeatherKit/releases/latest?per_page=1"
        );
        assert!(parse_https_url("http://example.com/file.exe").is_err());
        assert!(parse_https_url("file:///C:/evil.exe").is_err());
    }

    #[test]
    fn byte_formatting() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024 + 512 * 1024), "3.5 MB");
    }
}
