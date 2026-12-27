//! Background update checker and atomic self-updater backed by GitHub Releases.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES_API_URL: &str = "https://api.github.com/repos/wcoy7/omabinder/releases/latest";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
    pub archive_name: String,
    pub archive_url: Option<String>,
    pub checksums_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading(String),
    Installed(String),
    Error(String),
}

pub enum UpdateMsg {
    Check { silent: bool },
    Install(ReleaseInfo),
}

pub enum UpdateEvent {
    Status(UpdateStatus, bool),
}

pub struct UpdaterHandle {
    pub tx: Sender<UpdateMsg>,
    pub rx: Receiver<UpdateEvent>,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

fn platform_archive_name() -> Option<&'static str> {
    if cfg!(target_os = "linux") && cfg!(target_arch = "x86_64") {
        Some("omabinder-linux-x86_64.tar.gz")
    } else if cfg!(target_os = "linux") && cfg!(target_arch = "aarch64") {
        Some("omabinder-linux-aarch64.tar.gz")
    } else {
        None
    }
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let base = clean.split(['-', '+']).next()?;
    let mut parts = base.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub fn start(waker: rune::Waker) -> UpdaterHandle {
    let (msg_tx, inbox) = channel::<UpdateMsg>();
    let (ev_tx, ev_rx) = channel::<UpdateEvent>();

    std::thread::spawn(move || {
        while let Ok(msg) = inbox.recv() {
            match msg {
                UpdateMsg::Check { silent } => {
                    if !silent {
                        let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Checking, false));
                        waker();
                    }
                    match check_latest_release() {
                        Ok(Some(info)) => {
                            let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Available(info), silent));
                            waker();
                        }
                        Ok(None) => {
                            if !silent {
                                let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::UpToDate, false));
                                waker();
                            }
                        }
                        Err(err) => {
                            if !silent {
                                let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Error(err), false));
                                waker();
                            }
                        }
                    }
                }
                UpdateMsg::Install(info) => {
                    let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Downloading(info.version.clone()), false));
                    waker();
                    match download_and_install(&info) {
                        Ok(()) => {
                            let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Installed(info.version), false));
                        }
                        Err(err) => {
                            let _ = ev_tx.send(UpdateEvent::Status(UpdateStatus::Error(err), false));
                        }
                    }
                    waker();
                }
            }
        }
    });

    UpdaterHandle { tx: msg_tx, rx: ev_rx }
}

fn check_latest_release() -> Result<Option<ReleaseInfo>, String> {
    let ua = format!("omabinder/{CURRENT_VERSION}");
    let body = ureq::get(RELEASES_API_URL)
        .header("User-Agent", &ua)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not check for updates: {e}"))?
        .into_body()
        .read_to_string()
        .map_err(|e| format!("Could not read update response: {e}"))?;

    let release: GhRelease = serde_json::from_str(&body)
        .map_err(|e| format!("Could not parse release metadata: {e}"))?;

    let version = release.tag_name.trim().trim_start_matches('v').to_string();
    if !is_newer_version(&version, CURRENT_VERSION) {
        return Ok(None);
    }

    let expected = platform_archive_name().unwrap_or("").to_string();
    let archive_url = if expected.is_empty() {
        None
    } else {
        release
            .assets
            .iter()
            .find(|a| a.name == expected)
            .map(|a| a.browser_download_url.clone())
    };
    let checksums_url = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .map(|a| a.browser_download_url.clone());

    Ok(Some(ReleaseInfo {
        version,
        html_url: release.html_url,
        archive_name: expected,
        archive_url,
        checksums_url,
    }))
}

fn download_to_file(url: &str, dest: &Path) -> Result<(), String> {
    let ua = format!("omabinder/{CURRENT_VERSION}");
    let bytes = ureq::get(url)
        .header("User-Agent", &ua)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?
        .into_body()
        .read_to_vec()
        .map_err(|e| format!("Failed to read download: {e}"))?;
    std::fs::write(dest, bytes).map_err(|e| format!("Failed to save download: {e}"))
}

fn download_and_install(info: &ReleaseInfo) -> Result<(), String> {
    let (Some(archive_url), Some(checksums_url)) = (&info.archive_url, &info.checksums_url) else {
        return Err(format!(
            "No prebuilt binary for this platform. Download manually at {}",
            info.html_url
        ));
    };

    let tmp_dir = std::env::temp_dir().join(format!("omabinder-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Could not create temp directory: {e}"))?;

    let result = (|| -> Result<(), String> {
        let archive_path = tmp_dir.join(&info.archive_name);
        let sums_path = tmp_dir.join("SHA256SUMS.txt");

        download_to_file(archive_url, &archive_path)?;
        download_to_file(checksums_url, &sums_path)?;

        let check = std::process::Command::new("sha256sum")
            .args(["--check", "--ignore-missing", "SHA256SUMS.txt"])
            .current_dir(&tmp_dir)
            .output()
            .map_err(|e| format!("Could not run sha256sum: {e}"))?;
        if !check.status.success() {
            return Err("Checksum verification failed; update aborted.".into());
        }

        let extract = std::process::Command::new("tar")
            .args(["-xzf", &info.archive_name])
            .current_dir(&tmp_dir)
            .output()
            .map_err(|e| format!("Could not run tar: {e}"))?;
        if !extract.status.success() {
            return Err("Failed to extract update archive.".into());
        }

        let pkg_dir_name = info.archive_name.trim_end_matches(".tar.gz");
        let new_bin = tmp_dir.join(pkg_dir_name).join("omabinder");
        if !new_bin.is_file() {
            return Err("Update archive is missing the omabinder binary.".into());
        }

        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Could not locate current executable: {e}"))?;
        replace_executable(&new_bin, &current_exe)?;

        let new_icon = tmp_dir.join(pkg_dir_name).join("share").join("omabinder.png");
        if new_icon.is_file() {
            if let Some(icon_dest) = crate::platform::data_home()
                .map(|d| d.join("icons/hicolor/512x512/apps/omabinder.png"))
                .filter(|p| p.parent().is_some_and(Path::is_dir))
            {
                let _ = std::fs::copy(&new_icon, icon_dest);
            }
        }
        Ok(())
    })();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    result
}

fn replace_executable(new_bin: &Path, target: &Path) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "Current executable has no parent directory.".to_string())?;
    let staged: PathBuf = parent.join(format!(".omabinder.update.{}", std::process::id()));
    std::fs::copy(new_bin, &staged)
        .map_err(|e| format!("Could not stage updated binary (check permissions): {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&staged, perms)
            .map_err(|e| format!("Could not mark updated binary executable: {e}"))?;
    }

    if let Err(e) = std::fs::rename(&staged, target) {
        let _ = std::fs::remove_file(&staged);
        return Err(format!("Could not replace running binary: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert_eq!(parse_semver("v0.2.0"), Some((0, 2, 0)));
        assert_eq!(parse_semver("1.4.12"), Some((1, 4, 12)));
        assert_eq!(parse_semver("not-a-version"), None);
        assert!(is_newer_version("v0.2.1", "0.2.0"));
        assert!(is_newer_version("0.3.0", "0.2.9"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.1.9", "0.2.0"));
    }
}
