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
    } else if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
        Some("omabinder-macos-aarch64.tar.gz")
    } else if cfg!(target_os = "macos") && cfg!(target_arch = "x86_64") {
        Some("omabinder-macos-x86_64.tar.gz")
    } else if cfg!(target_os = "windows") && cfg!(target_arch = "x86_64") {
        Some("omabinder-windows-x86_64.zip")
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
            .filter(|u| validate_download_url(u))
    };
    let checksums_url = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .map(|a| a.browser_download_url.clone())
        .filter(|u| validate_download_url(u));

    Ok(Some(ReleaseInfo {
        version,
        html_url: release.html_url,
        archive_name: expected,
        archive_url,
        checksums_url,
    }))
}

const TRUSTED_DOWNLOAD_PREFIX: &str = "https://github.com/wcoy7/omabinder/releases/download/";
const GITHUB_REPO: &str = "wcoy7/omabinder";

pub fn validate_download_url(url: &str) -> bool {
    url.starts_with(TRUSTED_DOWNLOAD_PREFIX) && !url.contains("..") && !url.chars().any(char::is_whitespace)
}

fn random_hex_128() -> String {
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut buf = [0u8; 16];
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(&mut buf).is_ok() {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let mut s = String::with_capacity(32);
                for b in buf {
                    s.push(HEX[(b >> 4) as usize] as char);
                    s.push(HEX[(b & 0x0F) as usize] as char);
                }
                return s;
            }
        }
    }
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let h1 = RandomState::new().build_hasher().finish();
    let h2 = RandomState::new().build_hasher().finish();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let a = h1 ^ nanos ^ (std::process::id() as u64);
    let b = h2 ^ nanos.rotate_left(17);
    format!("{a:016x}{b:016x}")
}

struct StagingDir(PathBuf);

impl StagingDir {
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn create_private_staging_dir() -> Result<StagingDir, String> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_dir())
        .unwrap_or_else(std::env::temp_dir);

    for _ in 0..16 {
        let candidate = base.join(format!("omabinder-update-{}", random_hex_128()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&candidate) {
            Ok(()) => {
                verify_private_dir(&candidate)?;
                return Ok(StagingDir(candidate));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Could not create secure staging directory: {e}")),
        }
    }
    Err("Could not allocate a unique staging directory.".into())
}

fn verify_private_dir(path: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| format!("Could not inspect staging directory: {e}"))?;
    if !meta.file_type().is_dir() || meta.file_type().is_symlink() {
        return Err("Staging path is not a regular directory.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o077 != 0 {
            return Err("Staging directory permissions are too permissive.".into());
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use std::os::unix::fs::MetadataExt;
            if let Some(my_uid) = current_uid() {
                if meta.uid() != my_uid {
                    return Err("Staging directory is not owned by the current user.".into());
                }
            } else {
                return Err("Could not determine current user ID for staging directory check.".into());
            }
        }
    }
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn current_uid() -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    // Use the running process owner. `$HOME` can belong to another user in
    // containers and CI, which made the staging-directory check fail closed
    // against a directory this process had just created.
    #[cfg(target_os = "linux")]
    {
        if let Ok(meta) = std::fs::metadata("/proc/self") {
            return Some(meta.uid());
        }
    }
    let out = std::process::Command::new("id").arg("-u").output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

fn write_new_private_file(dest: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(mode);
    }
    let mut file = opts
        .open(dest)
        .map_err(|e| format!("Refusing to write to existing or unsafe path: {e}"))?;
    file.write_all(bytes)
        .map_err(|e| format!("Failed to write file: {e}"))
}

fn download_to_file(url: &str, dest: &Path) -> Result<(), String> {
    if !validate_download_url(url) {
        return Err(format!("Refusing untrusted download URL: {url}"));
    }
    let ua = format!("omabinder/{CURRENT_VERSION}");
    let bytes = ureq::get(url)
        .header("User-Agent", &ua)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?
        .into_body()
        .read_to_vec()
        .map_err(|e| format!("Failed to read download: {e}"))?;
    write_new_private_file(dest, &bytes, 0o600)
}

fn verify_attestation(archive_path: &Path) -> Result<(), String> {
    let output = std::process::Command::new("gh")
        .args(["attestation", "verify"])
        .arg(archive_path)
        .args(["--repo", GITHUB_REPO])
        .output()
        .map_err(|_| {
            "Independent verification requires GitHub CLI (`gh`). Install `github-cli` to use in-app auto-updates.".to_string()
        })?;
    if !output.status.success() {
        return Err("Build provenance attestation failed; update aborted.".into());
    }
    Ok(())
}

fn expected_sha256_for(sums_path: &Path, archive_name: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(sums_path)
        .map_err(|e| format!("Could not read SHA256SUMS.txt: {e}"))?;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        let clean_name = name.trim_start_matches('*').trim_start_matches("./");
        if clean_name == archive_name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(hash.to_ascii_lowercase());
        }
    }
    Err(format!("SHA256SUMS.txt does not contain an entry for {archive_name}."))
}

fn verify_archive_checksum(archive_path: &Path, sums_path: &Path, archive_name: &str) -> Result<(), String> {
    let expected = expected_sha256_for(sums_path, archive_name)?;
    let actual_out = if cfg!(target_os = "macos") {
        std::process::Command::new("shasum")
            .args(["-a", "256"])
            .arg(archive_path)
            .output()
            .map_err(|e| format!("Could not run shasum: {e}"))?
    } else if cfg!(target_os = "windows") {
        std::process::Command::new("certutil")
            .args(["-hashfile"])
            .arg(archive_path)
            .arg("SHA256")
            .output()
            .map_err(|e| format!("Could not run certutil: {e}"))?
    } else {
        std::process::Command::new("sha256sum")
            .arg(archive_path)
            .output()
            .map_err(|e| format!("Could not run sha256sum: {e}"))?
    };
    if !actual_out.status.success() {
        return Err("Checksum tool failed; update aborted.".into());
    }
    let stdout = String::from_utf8_lossy(&actual_out.stdout);
    let actual = stdout
        .lines()
        .find_map(|line| {
            let candidate = line.split_whitespace().next().unwrap_or("");
            (candidate.len() == 64 && candidate.chars().all(|c| c.is_ascii_hexdigit()))
                .then(|| candidate.to_ascii_lowercase())
        })
        .ok_or_else(|| "Could not parse SHA-256 digest from checksum tool output.".to_string())?;
    if actual != expected {
        return Err("Checksum verification failed; update aborted.".into());
    }
    Ok(())
}

fn extract_zip_safely(zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|e| format!("Could not open update zip: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Invalid zip archive: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Corrupt zip entry: {e}"))?;
        let Some(rel_path) = entry.enclosed_name() else {
            return Err("Zip archive contains an unsafe path; update aborted.".into());
        };
        let out_path = dest_dir.join(rel_path);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| format!("Could not create extracted directory: {e}"))?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Could not create extracted parent directory: {e}"))?;
            }
            let mut out_file = std::fs::File::create(&out_path)
                .map_err(|e| format!("Could not create extracted file: {e}"))?;
            std::io::copy(&mut entry, &mut out_file)
                .map_err(|e| format!("Could not extract file contents: {e}"))?;
        }
    }
    Ok(())
}

fn download_and_install(info: &ReleaseInfo) -> Result<(), String> {
    let (Some(archive_url), Some(checksums_url)) = (&info.archive_url, &info.checksums_url) else {
        return Err(format!(
            "No trusted prebuilt binary for this platform. Download manually at {}",
            info.html_url
        ));
    };
    if platform_archive_name() != Some(info.archive_name.as_str()) {
        return Err("Unexpected archive name for this platform; update aborted.".into());
    }
    if !validate_download_url(archive_url) || !validate_download_url(checksums_url) {
        return Err("Untrusted release asset URL; update aborted.".into());
    }

    let staging = create_private_staging_dir()?;
    let tmp_dir = staging.path();
    let archive_path = tmp_dir.join(&info.archive_name);
    let sums_path = tmp_dir.join("SHA256SUMS.txt");

    download_to_file(archive_url, &archive_path)?;
    download_to_file(checksums_url, &sums_path)?;

    // Independently verify build provenance before trusting the archive or checksums.
    verify_attestation(&archive_path)?;

    verify_archive_checksum(&archive_path, &sums_path, &info.archive_name)?;

    if info.archive_name.ends_with(".zip") {
        extract_zip_safely(&archive_path, tmp_dir)?;
    } else {
        let extract = std::process::Command::new("tar")
            .args(["-xzf", &info.archive_name, "--no-same-owner"])
            .current_dir(tmp_dir)
            .output()
            .map_err(|e| format!("Could not run tar: {e}"))?;
        if !extract.status.success() {
            return Err("Failed to extract update archive.".into());
        }
    }

    let pkg_dir_name = info
        .archive_name
        .trim_end_matches(".tar.gz")
        .trim_end_matches(".zip");
    let exe_name = if cfg!(target_os = "windows") {
        "omabinder.exe"
    } else {
        "omabinder"
    };
    let new_bin = tmp_dir.join(pkg_dir_name).join(exe_name);
    if !new_bin.is_file() {
        return Err(format!("Update archive is missing the {exe_name} binary."));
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
}

fn replace_executable(new_bin: &Path, target: &Path) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "Current executable has no parent directory.".to_string())?;
    let bytes = std::fs::read(new_bin)
        .map_err(|e| format!("Could not read verified binary: {e}"))?;
    let staged: PathBuf = parent.join(format!(".omabinder.update.{}", random_hex_128()));
    write_new_private_file(&staged, &bytes, 0o755)
        .map_err(|e| format!("Could not stage updated binary (check permissions): {e}"))?;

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

    #[test]
    fn validates_download_urls_strictly() {
        assert!(validate_download_url(
            "https://github.com/wcoy7/omabinder/releases/download/v0.5.0/omabinder-linux-x86_64.tar.gz"
        ));
        assert!(!validate_download_url(
            "http://github.com/wcoy7/omabinder/releases/download/v0.5.0/omabinder-linux-x86_64.tar.gz"
        ));
        assert!(!validate_download_url(
            "https://evil.example/wcoy7/omabinder/releases/download/v0.5.0/a.tar.gz"
        ));
        assert!(!validate_download_url(
            "https://github.com/wcoy7/omabinder/releases/download/v0.5.0/../other.tar.gz"
        ));
    }

    #[test]
    fn creates_unique_private_staging_dir_and_rejects_overwrite() {
        let d1 = create_private_staging_dir().unwrap();
        let d2 = create_private_staging_dir().unwrap();
        assert_ne!(d1.path(), d2.path());
        verify_private_dir(d1.path()).unwrap();

        let f = d1.path().join("asset.bin");
        write_new_private_file(&f, b"hello", 0o600).unwrap();
        assert!(write_new_private_file(&f, b"overwrite", 0o600).is_err());
    }
}
