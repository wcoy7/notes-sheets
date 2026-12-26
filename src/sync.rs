//! Keeps sheets in step with a local folder carried by OneDrive, Dropbox, iCloud Drive,
//! Google Drive, or any folder you choose. Each sheet is stored as `<id>.nsheet.json`.
//!
//! Modeled on `taylorotwell/tables`'s local-first 3-way hash sync:
//! - The app always reads/writes its own local `workbook.json` so startup is instant and offline works.
//! - A background thread compares the local sheets against the folder and against the last agreed
//!   FNV-1a hash per sheet, distinguishing local edits from remote edits and keeping both on conflict.

use crate::model::{Sheet, Workbook};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, SystemTime};

const EXT: &str = "nsheet.json";
const TICK: Duration = Duration::from_secs(2);
const SETTLE: Duration = Duration::from_millis(700);
const SUBFOLDER: &str = "Notes Sheets";

/// Map of `sheet_id -> FNV-1a content hash` when local state and the sync folder last agreed.
pub type Synced = BTreeMap<u64, u64>;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SyncConfig {
    pub dir: Option<PathBuf>,
    #[serde(default)]
    pub synced: Synced,
}

impl SyncConfig {
    pub fn storage_path() -> Option<PathBuf> {
        Workbook::storage_path().and_then(|p| p.parent().map(|d| d.join("sync.json")))
    }

    pub fn load() -> Self {
        let Some(path) = Self::storage_path() else {
            return Self::default();
        };
        let Ok(data) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&data).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::storage_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[derive(Clone)]
pub struct Snapshot {
    pub dir: PathBuf,
    pub synced: Synced,
    pub sheets: BTreeMap<u64, String>,
}

impl Snapshot {
    pub fn from_workbook(wb: &Workbook, dir: PathBuf, synced: Synced) -> Self {
        let mut sheets = BTreeMap::new();
        for s in &wb.sheets {
            if let Ok(json) = serde_json::to_string_pretty(s) {
                sheets.insert(s.id, json);
            }
        }
        Self { dir, synced, sheets }
    }
}

pub enum Msg {
    Saved(Option<Snapshot>),
    Choose(PathBuf),
    SyncNow,
    #[allow(dead_code)]
    Flush(Sender<()>),
}

pub enum SyncEvent {
    Work(Work),
    Chosen(Result<PathBuf, String>),
}

pub struct Work {
    pub dir: PathBuf,
    pub synced: Synced,
    pub changes: Vec<Change>,
    pub trouble: Option<String>,
}

pub struct Change {
    pub id: u64,
    pub had: Option<String>,
    pub to: To,
}

pub enum To {
    Take(Sheet),
    /// Remote version wins the original ID; local version is kept as a second `"<Title> (copy)"` sheet.
    KeepBoth(Sheet),
    Remove,
}

type Stamp = (Option<SystemTime>, u64);

#[derive(Default)]
pub struct Syncer {
    seen: BTreeMap<String, Stamp>,
    files: BTreeMap<u64, (Stamp, Option<Sheet>)>,
    pub synced: Synced,
    pub trouble: Option<String>,
    pub again: bool,
}

impl Syncer {
    pub fn new(synced: Synced) -> Self {
        Self {
            synced,
            again: true,
            ..Self::default()
        }
    }

    pub fn round(&mut self, snap: &Snapshot, now: bool) -> Option<Work> {
        self.again = false;
        let before = (self.synced.clone(), self.trouble.clone());
        let changes = match self.compare(snap, now) {
            Ok(changes) => changes,
            Err(e) => {
                self.trouble = Some(explain(&e).into());
                Vec::new()
            }
        };
        let changed = !changes.is_empty() || before != (self.synced.clone(), self.trouble.clone());
        changed.then(|| Work {
            dir: snap.dir.clone(),
            synced: self.synced.clone(),
            changes,
            trouble: self.trouble.clone(),
        })
    }

    fn compare(&mut self, snap: &Snapshot, now: bool) -> io::Result<Vec<Change>> {
        let found = scan(&snap.dir)?;
        if found != self.seen {
            self.seen = found;
            if !now {
                self.again = true;
                return Ok(Vec::new());
            }
        }
        if self.adopt_strays(&snap.dir)? {
            self.again = true;
            return Ok(Vec::new());
        }
        self.read(&snap.dir);
        self.trouble = None;
        if self.files.values().any(|(_, f)| f.is_none()) {
            self.trouble = Some("Some sheets can't be read yet (still downloading?)".into());
        }
        if self.files.is_empty() {
            // Empty folder guard: treat as reset/new folder and upload rather than deleting local sheets.
            self.synced.clear();
        }

        let mut changes = Vec::new();
        let mut gone = Vec::new();
        let ids: BTreeSet<u64> = snap
            .sheets
            .keys()
            .chain(self.files.keys())
            .chain(self.synced.keys())
            .copied()
            .collect();

        for id in ids {
            let there = match self.files.get(&id) {
                Some((_, None)) => continue,
                Some((_, Some(sheet))) => Some(sheet.clone()),
                None => None,
            };
            let had = snap.sheets.get(&id).cloned();
            let here: Option<Sheet> = had.as_deref().and_then(|s| serde_json::from_str(s).ok());
            if had.is_some() && here.is_none() {
                continue;
            }
            let (a, b) = (here.as_ref().map(hash_sheet), there.as_ref().map(hash_sheet));
            let base = self.synced.get(&id).copied();
            if a == b {
                match a {
                    Some(h) => {
                        self.synced.insert(id, h);
                    }
                    None => {
                        self.synced.remove(&id);
                    }
                }
                continue;
            }
            let ours = b == base || (b.is_none() && a != base);
            let theirs = a == base || (a.is_none() && b != base);
            match (here, there) {
                (Some(_), _) if ours => self.write(&snap.dir, id, had.as_deref(), a)?,
                (None, _) if ours => gone.push(id),
                (_, Some(there)) if theirs => changes.push(Change {
                    id,
                    had,
                    to: To::Take(there),
                }),
                (_, None) => changes.push(Change {
                    id,
                    had,
                    to: To::Remove,
                }),
                (_, Some(there)) => changes.push(Change {
                    id,
                    had,
                    to: To::KeepBoth(there),
                }),
            }
        }

        for id in gone {
            if self.unchanged(&snap.dir, id) {
                let path = file_path(&snap.dir, id);
                let _ = std::fs::remove_file(path);
                self.seen.remove(&file_name(id));
                self.files.remove(&id);
                self.synced.remove(&id);
            }
        }
        Ok(changes)
    }

    fn read(&mut self, dir: &Path) {
        let mut files = BTreeMap::new();
        for (fname, stamp) in &self.seen {
            // macOS iCloud Drive placeholder for an undownloaded file: `.<id>.nsheet.json.icloud`
            if let Some(rest) = fname.strip_prefix('.') {
                if let Some(id_str) = rest.split('.').next() {
                    if let Ok(id) = id_str.parse::<u64>() {
                        files.insert(id, (*stamp, None));
                    }
                }
                continue;
            }
            let Some(id) = stem(fname).and_then(|s| s.parse::<u64>().ok()) else {
                continue;
            };
            let kept = self.files.remove(&id);
            let entry = kept
                .filter(|(s, f)| s == stamp && f.is_some())
                .unwrap_or_else(|| {
                    let text = std::fs::read_to_string(dir.join(fname)).ok();
                    let parsed = text.as_deref().and_then(|t| serde_json::from_str::<Sheet>(t).ok());
                    (*stamp, parsed)
                });
            files.insert(id, entry);
        }
        self.files = files;
    }

    /// Adopts conflicted-copy files (e.g. `1 (conflicted copy).nsheet.json` from Dropbox or
    /// `1-DESKTOP.nsheet.json` from OneDrive) under a fresh numeric ID so no edits are lost.
    fn adopt_strays(&mut self, dir: &Path) -> io::Result<bool> {
        let mut any = false;
        let stray_names: Vec<String> = self
            .seen
            .keys()
            .filter(|n| !n.starts_with('.'))
            .filter(|n| stem(n).and_then(|s| s.parse::<u64>().ok()).is_none())
            .cloned()
            .collect();
        if stray_names.is_empty() {
            return Ok(false);
        }
        let mut next_id = self
            .seen
            .keys()
            .filter_map(|n| stem(n).and_then(|s| s.parse::<u64>().ok()))
            .max()
            .unwrap_or(0)
            .max(10_000)
            + 1;
        for fname in stray_names {
            let from = dir.join(&fname);
            let Ok(text) = std::fs::read_to_string(&from) else {
                continue;
            };
            let Ok(mut sheet) = serde_json::from_str::<Sheet>(&text) else {
                continue;
            };
            let new_id = next_id;
            next_id += 1;
            sheet.id = new_id;
            if !sheet.title.ends_with(" (copy)") {
                sheet.title = copy_title(&sheet.title);
            }
            if let Ok(json) = serde_json::to_string_pretty(&sheet) {
                let to = file_path(dir, new_id);
                if !to.exists() {
                    write_whole(&to, json.as_bytes())?;
                }
                let _ = std::fs::remove_file(&from);
                any = true;
            }
        }
        Ok(any)
    }

    fn unchanged(&mut self, dir: &Path, id: u64) -> bool {
        let same = stamp(&file_path(dir, id)).ok().as_ref() == self.seen.get(&file_name(id));
        self.again |= !same;
        same
    }

    fn write(&mut self, dir: &Path, id: u64, json: Option<&str>, hash: Option<u64>) -> io::Result<()> {
        let (Some(json), Some(hash)) = (json, hash) else {
            return Ok(());
        };
        if !self.unchanged(dir, id) {
            return Ok(());
        }
        let path = file_path(dir, id);
        write_whole(&path, json.as_bytes())?;
        let st = stamp(&path)?;
        self.seen.insert(file_name(id), st);
        self.files.insert(id, (st, serde_json::from_str(json).ok()));
        self.synced.insert(id, hash);
        Ok(())
    }
}

pub fn file_name(id: u64) -> String {
    format!("{id}.{EXT}")
}

fn stem(name: &str) -> Option<&str> {
    name.strip_suffix(&format!(".{EXT}"))
}

fn file_path(dir: &Path, id: u64) -> PathBuf {
    dir.join(file_name(id))
}

fn stamp(path: &Path) -> io::Result<Stamp> {
    let meta = std::fs::metadata(path)?;
    Ok((meta.modified().ok(), meta.len()))
}

fn scan(dir: &Path) -> io::Result<BTreeMap<String, Stamp>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let is_sheet = match name.strip_prefix('.') {
            Some(rest) => rest.ends_with(&format!(".{EXT}.icloud")),
            None => name.ends_with(&format!(".{EXT}")),
        };
        if is_sheet {
            if let Ok(st) = stamp(&entry.path()) {
                found.insert(name, st);
            }
        }
    }
    Ok(found)
}

/// Atomic temp-file write + rename so cloud sync daemons never observe half-written files.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let part = path.with_file_name(format!(".notes-sheets-{}.tmp", std::process::id()));
    std::fs::write(&part, bytes)
        .and_then(|()| std::fs::rename(&part, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&part);
        })
}

pub fn copy_title(title: &str) -> String {
    let t = if title.trim().is_empty() { "Untitled Sheet" } else { title };
    format!("{t} (copy)")
}

/// Deterministic FNV-1a hash over sheet contents (ignoring volatile `time_label`).
pub fn hash_sheet(sheet: &Sheet) -> u64 {
    let mut copy = sheet.clone();
    copy.time_label.clear();
    let bytes = serde_json::to_vec(&copy).unwrap_or_default();
    bytes
        .into_iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

fn explain(e: &io::Error) -> &'static str {
    match e.kind() {
        io::ErrorKind::NotFound => "Sync folder not found",
        io::ErrorKind::PermissionDenied => "No permission for sync folder",
        io::ErrorKind::StorageFull => "The disk is full",
        _ => "Can't access sync folder right now",
    }
}

/// Resolves the target directory inside a chosen cloud root (`<dir>/Notes Sheets`).
pub fn settle_on(dir: &Path) -> io::Result<PathBuf> {
    let my_drive = dir.join("My Drive");
    let base = if my_drive.is_dir() && is_google_drive_root(dir) {
        my_drive
    } else {
        dir.to_path_buf()
    };
    let already = base.file_name().is_some_and(|n| n == SUBFOLDER)
        || scan(&base).map(|m| !m.is_empty()).unwrap_or(false);
    let target = if already { base } else { base.join(SUBFOLDER) };
    std::fs::create_dir_all(&target)?;
    Ok(target)
}

fn is_google_drive_root(dir: &Path) -> bool {
    let s = dir.to_string_lossy().to_lowercase();
    s.contains("google") && s.contains("drive")
}

/// Auto-detects synced cloud folders on Windows, macOS, and Linux.
pub fn drives() -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    let mut push_unique = |label: String, path: PathBuf| {
        if !path.is_dir() {
            return;
        }
        let norm = path.to_string_lossy().to_lowercase();
        if found.iter().any(|(_, p)| p.to_string_lossy().to_lowercase() == norm) {
            return;
        }
        found.push((label, path));
    };

    #[cfg(target_os = "windows")]
    {
        // OneDrive
        for (var, default_label) in [
            ("OneDriveConsumer", "OneDrive"),
            ("OneDriveCommercial", "OneDrive (Work)"),
            ("OneDrive", "OneDrive"),
        ] {
            if let Some(v) = std::env::var_os(var) {
                let p = PathBuf::from(v);
                let label = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .filter(|n| n.to_lowercase().starts_with("onedrive"))
                    .unwrap_or_else(|| default_label.to_string());
                push_unique(label, p);
            }
        }
        if let Some(profile) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
            push_unique("OneDrive".into(), profile.join("OneDrive"));
            // iCloud Drive for Windows
            push_unique("iCloud Drive".into(), profile.join("iCloudDrive"));
            push_unique("iCloud Drive".into(), profile.join("iCloud Drive"));
            // Google Drive for Desktop
            push_unique("Google Drive".into(), profile.join("Google Drive").join("My Drive"));
            push_unique("Google Drive".into(), profile.join("Google Drive"));
        }
        // Dropbox via info.json (supports custom locations + personal & business accounts)
        for env_var in ["LOCALAPPDATA", "APPDATA"] {
            if let Some(base) = std::env::var_os(env_var).map(PathBuf::from) {
                let info = base.join("Dropbox").join("info.json");
                if let Ok(text) = std::fs::read_to_string(info) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(p) = val.pointer("/personal/path").and_then(|v| v.as_str()) {
                            push_unique("Dropbox".into(), PathBuf::from(p));
                        }
                        if let Some(p) = val.pointer("/business/path").and_then(|v| v.as_str()) {
                            push_unique("Dropbox (Business)".into(), PathBuf::from(p));
                        }
                    }
                }
            }
        }
        if let Some(profile) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
            push_unique("Dropbox".into(), profile.join("Dropbox"));
        }
        let gdrive = PathBuf::from(r"G:\My Drive");
        if gdrive.is_dir() {
            push_unique("Google Drive".into(), gdrive);
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            push_unique(
                "iCloud Drive".into(),
                home.join("Library/Mobile Documents/com~apple~CloudDocs"),
            );
            let cloud = home.join("Library/CloudStorage");
            if let Ok(entries) = std::fs::read_dir(cloud) {
                let mut paths: Vec<(String, PathBuf)> = entries
                    .flatten()
                    .filter_map(|e| Some((e.file_name().into_string().ok()?, e.path())))
                    .filter(|(n, p)| !n.starts_with('.') && p.is_dir())
                    .collect();
                paths.sort();
                for (name, p) in paths {
                    let friendly = match name.split('-').next().unwrap_or(&name) {
                        "GoogleDrive" => "Google Drive".to_string(),
                        other => other.to_string(),
                    };
                    push_unique(friendly, p);
                }
            }
            push_unique("Dropbox".into(), home.join("Dropbox"));
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            push_unique("Dropbox".into(), home.join("Dropbox"));
            push_unique("Nextcloud".into(), home.join("Nextcloud"));
            push_unique("Syncthing".into(), home.join("Sync"));
            push_unique("pCloud".into(), home.join("pCloudDrive"));
            push_unique("MEGA".into(), home.join("MEGA"));
            push_unique("OneDrive".into(), home.join("OneDrive"));
            push_unique("Google Drive".into(), home.join("Google Drive"));
            push_unique("Google Drive".into(), home.join("GoogleDrive"));
            push_unique("Proton Drive".into(), home.join("Proton Drive"));
        }
    }

    found
}

/// Human-friendly label for the active sync folder.
pub fn place_label(dir: &Path) -> String {
    let parts: Vec<String> = dir
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let lower_joined = parts.join("/").to_lowercase();
    if lower_joined.contains("com~apple~clouddocs") || lower_joined.contains("iclouddrive") || lower_joined.contains("icloud drive") {
        return "iCloud Drive".into();
    }
    if lower_joined.contains("onedrive") {
        return "OneDrive".into();
    }
    if lower_joined.contains("dropbox") {
        return "Dropbox".into();
    }
    if lower_joined.contains("nextcloud") {
        return "Nextcloud".into();
    }
    if lower_joined.contains("google drive")
        || lower_joined.contains("googledrive")
        || lower_joined.contains("my drive")
    {
        return "Google Drive".into();
    }
    match parts.as_slice() {
        [.., parent, last] if last == SUBFOLDER && parent != "/" && !parent.ends_with(':') => {
            parent.clone()
        }
        [.., last] => last.clone(),
        [] => "Folder".into(),
    }
}

pub struct SyncHandle {
    pub tx: Sender<Msg>,
    pub rx: Receiver<SyncEvent>,
}

/// Starts the background sync thread. The UI polls `rx` from Rune's `poll` hook and is woken
/// via `waker` whenever new sync results arrive.
pub fn start(initial: Option<Snapshot>, waker: rune::Waker) -> SyncHandle {
    let (msg_tx, inbox) = channel::<Msg>();
    let (ev_tx, ev_rx) = channel::<SyncEvent>();
    std::thread::spawn(move || {
        let mut snap = initial;
        let mut syncer = snap
            .as_ref()
            .map(|s| Syncer::new(s.synced.clone()))
            .unwrap_or_default();
        loop {
            let first = if snap.is_none() {
                inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                inbox.recv_timeout(if syncer.again { SETTLE } else { TICK })
            };
            let mut flushed = Vec::new();
            let mut force_now = false;
            let mut next = match first {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            while let Some(msg) = next {
                match msg {
                    Msg::Saved(new_snap) => {
                        let old_dir = snap.as_ref().map(|s| s.dir.as_path());
                        let new_dir = new_snap.as_ref().map(|s| s.dir.as_path());
                        if old_dir != new_dir {
                            let synced = new_snap.as_ref().map(|s| s.synced.clone()).unwrap_or_default();
                            syncer = Syncer::new(synced);
                        } else if let Some(ns) = &new_snap {
                            // Keep syncer's view of accepted hashes in sync with UI mutations
                            for (&k, &v) in &ns.synced {
                                syncer.synced.entry(k).or_insert(v);
                            }
                        }
                        snap = new_snap;
                    }
                    Msg::Choose(picked) => {
                        let res = settle_on(&picked).map_err(|e| explain(&e).to_string());
                        let _ = ev_tx.send(SyncEvent::Chosen(res));
                        waker();
                    }
                    Msg::SyncNow => {
                        force_now = true;
                    }
                    Msg::Flush(done) => {
                        flushed.push(done);
                        force_now = true;
                    }
                }
                next = inbox.try_recv().ok();
            }
            if let Some(current) = &snap {
                if let Some(work) = syncer.round(current, force_now) {
                    let _ = ev_tx.send(SyncEvent::Work(work));
                    waker();
                }
            }
            for done in flushed {
                let _ = done.send(());
            }
        }
    });
    SyncHandle { tx: msg_tx, rx: ev_rx }
}

pub fn pick_folder_dialog() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Sta",
                "-Command",
                concat!(
                    "Add-Type -AssemblyName System.Windows.Forms; ",
                    "$d = New-Object System.Windows.Forms.FolderBrowserDialog; ",
                    "$d.Description = 'Keep Notes Sheets in a folder (OneDrive, Dropbox, iCloud Drive, etc.)'; ",
                    "$d.ShowNewFolderButton = $true; ",
                    "if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { ",
                    "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; ",
                    "Write-Output $d.SelectedPath }"
                ),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("osascript")
            .args([
                "-e",
                r#"POSIX path of (choose folder with prompt "Keep Notes Sheets in a folder")"#,
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
    #[cfg(target_os = "linux")]
    {
        crate::platform::pick_folder("Keep Notes Sheets in a folder").ok().flatten()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

pub fn open_folder_in_shell(dir: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(dir).spawn();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        crate::platform::open_in_desktop(dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("notes-sheets-sync-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn make_snap(dir: &Path, sheets: &[Sheet], synced: Synced) -> Snapshot {
        let mut map = BTreeMap::new();
        for s in sheets {
            map.insert(s.id, serde_json::to_string_pretty(s).unwrap());
        }
        Snapshot {
            dir: dir.to_path_buf(),
            synced,
            sheets: map,
        }
    }

    #[test]
    fn uploads_local_and_pulls_remote() {
        let tmp = TempDir::new("basic");
        let mut s1 = Sheet::new(1, "Budget", "Just now");
        s1.set_cell(0, 0, "Rent", Default::default());

        let mut a = Syncer::default();
        let snap_a = make_snap(&tmp.0, &[s1.clone()], Synced::new());
        let w = a.round(&snap_a, true).unwrap();
        assert!(w.changes.is_empty());
        assert!(file_path(&tmp.0, 1).exists());

        // Second device starts empty and pulls sheet 1
        let mut b = Syncer::default();
        let snap_b = make_snap(&tmp.0, &[], Synced::new());
        let wb = b.round(&snap_b, true).unwrap();
        assert_eq!(wb.changes.len(), 1);
        match &wb.changes[0].to {
            To::Take(sheet) => assert_eq!(sheet.title, "Budget"),
            _ => panic!("expected Take"),
        }
    }

    #[test]
    fn detects_conflict_and_keeps_both() {
        let tmp = TempDir::new("conflict");
        let mut base = Sheet::new(1, "Trip", "Now");
        base.set_cell(0, 0, "Lisbon", Default::default());
        let base_hash = hash_sheet(&base);
        write_whole(&file_path(&tmp.0, 1), serde_json::to_string(&base).unwrap().as_bytes()).unwrap();

        // Remote edit
        let mut remote = base.clone();
        remote.set_cell(0, 0, "Porto", Default::default());
        write_whole(&file_path(&tmp.0, 1), serde_json::to_string(&remote).unwrap().as_bytes()).unwrap();

        // Local edit
        let mut local = base.clone();
        local.set_cell(0, 0, "Madeira", Default::default());

        let mut synced = Synced::new();
        synced.insert(1, base_hash);
        let mut syncer = Syncer::new(synced.clone());
        let snap = make_snap(&tmp.0, &[local], synced);
        let w = syncer.round(&snap, true).unwrap();
        assert_eq!(w.changes.len(), 1);
        match &w.changes[0].to {
            To::KeepBoth(sheet) => assert_eq!(sheet.get_raw(crate::formula::CellPos::new(0, 0)), "Porto"),
            _ => panic!("expected KeepBoth"),
        }
    }

    #[test]
    fn place_labels_and_settle_on() {
        #[cfg(windows)]
        {
            assert_eq!(place_label(Path::new(r"C:\Users\me\OneDrive\Notes Sheets")), "OneDrive");
            assert_eq!(place_label(Path::new(r"C:\Users\me\Dropbox\Notes Sheets")), "Dropbox");
            assert_eq!(place_label(Path::new(r"C:\Users\me\iCloudDrive\Notes Sheets")), "iCloud Drive");
            assert_eq!(place_label(Path::new(r"G:\My Drive\Notes Sheets")), "Google Drive");
            assert_eq!(place_label(Path::new(r"C:\Sync\Finances\Notes Sheets")), "Finances");
        }
        #[cfg(not(windows))]
        {
            assert_eq!(place_label(Path::new("/home/me/OneDrive/Notes Sheets")), "OneDrive");
            assert_eq!(place_label(Path::new("/home/me/Dropbox/Notes Sheets")), "Dropbox");
            assert_eq!(place_label(Path::new("/home/me/Nextcloud/Notes Sheets")), "Nextcloud");
            assert_eq!(place_label(Path::new("/home/me/Google Drive/Notes Sheets")), "Google Drive");
            assert_eq!(place_label(Path::new("/home/me/Sync/Finances/Notes Sheets")), "Finances");
        }

        let tmp = TempDir::new("settle");
        let chosen = settle_on(&tmp.0).unwrap();
        assert_eq!(chosen, tmp.0.join(SUBFOLDER));
        assert!(chosen.is_dir());
    }
}
