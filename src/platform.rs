//! Omarchy / Linux desktop glue.
//!
//! Everything here follows the XDG base-directory and user-dirs specs so the
//! app keeps its settings and data entirely inside the user's home:
//!
//! * settings  → `$XDG_CONFIG_HOME/omabinder` (default `~/.config/omabinder`)
//! * data      → `$XDG_DATA_HOME/omabinder`   (default `~/.local/share/omabinder`)
//! * downloads → `xdg-user-dir DOWNLOAD`     (default `~/Downloads`)
//!
//! File and folder pickers go through the XDG desktop portal (Rune's
//! `native-file-dialog` feature), clipboard through `wl-copy` / `wl-paste`
//! (with `xclip` / `xsel` fallbacks on X11), and the "Omarchy" theme skin
//! reads the live palette Omarchy writes to
//! `$XDG_STATE_HOME/omarchy/current/theme/colors.toml`.

use std::path::{Path, PathBuf};

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

/// Sanitizes a user-controlled document title for safe use as a single filename stem
/// (prevents path traversal via `/`, `\`, `..`, or control characters).
pub fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
            ' ' => '-',
            _ => '_',
        })
        .collect();
    let trimmed = cleaned.trim_matches(['-', '_', '.']).to_lowercase();
    let stem: String = trimmed.chars().take(80).collect();
    if stem.is_empty() {
        "export".to_string()
    } else {
        stem
    }
}

fn xdg_dir(var: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home_dir().map(|h| h.join(fallback)))
}

pub fn config_home() -> Option<PathBuf> {
    xdg_dir("XDG_CONFIG_HOME", ".config")
}

pub fn data_home() -> Option<PathBuf> {
    xdg_dir("XDG_DATA_HOME", ".local/share")
}

pub fn state_home() -> Option<PathBuf> {
    xdg_dir("XDG_STATE_HOME", ".local/state")
}

/// Where settings live: OS-native config directory for Omabinder.
pub fn app_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return Some(home_dir()?.join("Library/Application Support/omabinder"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(app_data) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(app_data).join("omabinder"));
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(config_home()?.join("omabinder"))
    }
}

/// Where the workbook and sync state live: OS-native data directory for Omabinder.
pub fn app_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return Some(home_dir()?.join("Library/Application Support/omabinder"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(local_data) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(local_data).join("omabinder"));
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(data_home()?.join("omabinder"))
    }
}

/// The user's Downloads folder per `~/.config/user-dirs.dirs`, falling back to `~/Downloads`.
pub fn downloads_dir() -> Option<PathBuf> {
    let home = home_dir()?;
    if let Some(cfg) = config_home() {
        if let Ok(text) = std::fs::read_to_string(cfg.join("user-dirs.dirs")) {
            if let Some(p) = parse_user_dirs(&text, "XDG_DOWNLOAD_DIR", &home) {
                return Some(p);
            }
        }
    }
    Some(home.join("Downloads"))
}

fn parse_user_dirs(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix(key) else { continue };
        let Some(val) = rest.trim_start().strip_prefix('=') else { continue };
        let val = val.trim().trim_matches('"');
        let path = if let Some(tail) = val.strip_prefix("$HOME") {
            home.join(tail.trim_start_matches('/'))
        } else {
            PathBuf::from(val)
        };
        // A Downloads dir equal to $HOME means "disabled" per xdg-user-dirs.
        if path.is_absolute() && path != home {
            return Some(path);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// File dialogs (XDG desktop portal)
// ---------------------------------------------------------------------------

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    struct ThreadWaker(std::thread::Thread);
    impl Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }

    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

/// Shows the portal's Open dialog and waits for the answer. `filters` are
/// `(label, extensions)` pairs; the portal always offers "All files" too.
pub fn pick_file(title: &str, filters: &[(&str, &[&str])]) -> Result<Option<PathBuf>, String> {
    let options = rune::FileDialogOptions {
        title: title.to_string(),
        directory: home_dir(),
        filters: filters
            .iter()
            .map(|(label, exts)| (label.to_string(), exts.iter().map(|e| e.to_string()).collect()))
            .collect(),
        ..Default::default()
    };
    block_on(rune::FileDialogs::native().open(options)).map_err(|e| e.to_string())
}

/// Shows the portal's folder chooser and waits for the answer.
pub fn pick_folder(title: &str) -> Result<Option<PathBuf>, String> {
    let options = rune::FileDialogOptions {
        title: title.to_string(),
        directory: home_dir(),
        ..Default::default()
    };
    block_on(rune::FileDialogs::native().open_folder(options)).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Clipboard (wl-clipboard on Wayland, xclip / xsel on X11)
// ---------------------------------------------------------------------------

fn on_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

pub fn clipboard_write(text: &str) -> bool {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let candidates: &[(&str, &[&str])] = if on_wayland() {
        &[("wl-copy", &[]), ("xclip", &["-selection", "clipboard"]), ("xsel", &["--clipboard", "--input"])]
    } else {
        &[("xclip", &["-selection", "clipboard"]), ("xsel", &["--clipboard", "--input"])]
    };
    for (cmd, args) in candidates {
        let Ok(mut child) = Command::new(cmd)
            .args(*args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        if child.wait().map(|s| s.success()).unwrap_or(false) {
            return true;
        }
    }
    false
}

pub fn clipboard_read() -> Option<String> {
    use std::process::{Command, Stdio};
    let candidates: &[(&str, &[&str])] = if on_wayland() {
        &[
            ("wl-paste", &["--no-newline", "--type", "text/plain"]),
            ("wl-paste", &["--no-newline"]),
            ("xclip", &["-selection", "clipboard", "-o"]),
        ]
    } else {
        &[("xclip", &["-selection", "clipboard", "-o"]), ("xsel", &["--clipboard", "--output"])]
    };
    for (cmd, args) in candidates {
        let Ok(out) = Command::new(cmd).args(*args).stderr(Stdio::null()).output() else {
            continue;
        };
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).to_string();
            return (!s.is_empty()).then_some(s);
        }
    }
    None
}

pub fn open_in_desktop(path: &Path) {
    let _ = std::process::Command::new("xdg-open")
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

/// Attempts to toggle native OS fullscreen for the active window.
/// On Hyprland / Omarchy this dispatches `hyprctl dispatch fullscreen 0`.
/// Other platforms remain a safe no-op until `rune` exposes `set_fullscreen` publicly.
pub fn toggle_os_fullscreen(_enter: bool) {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
            let _ = std::process::Command::new("hyprctl")
                .args(["dispatch", "fullscreen", "0"])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
    }
}

// ---------------------------------------------------------------------------
// Omarchy theme
// ---------------------------------------------------------------------------

/// The subset of an Omarchy `colors.toml` the app paints with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OmarchyPalette {
    pub dark: bool,
    pub accent: u32,
    pub background: u32,
    pub dark_background: u32,
    pub darker_background: u32,
    pub lighter_background: u32,
    pub foreground: u32,
    pub muted: u32,
    pub selection: u32,
    pub red: u32,
}

fn parse_hex(s: &str) -> Option<u32> {
    let h = s.trim().trim_matches('"').trim_matches('\'').trim_start_matches('#');
    match h.len() {
        6 => u32::from_str_radix(h, 16).ok(),
        8 => u32::from_str_radix(&h[..6], 16).ok(),
        3 => {
            let v = u32::from_str_radix(h, 16).ok()?;
            let (r, g, b) = ((v >> 8) & 0xF, (v >> 4) & 0xF, v & 0xF);
            Some((r * 17) << 16 | (g * 17) << 8 | (b * 17))
        }
        _ => None,
    }
}

pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let x = ((a >> shift) & 0xFF) as f32;
        let y = ((b >> shift) & 0xFF) as f32;
        ((x + (y - x) * t).round() as u32).min(255)
    };
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

fn luminance(c: u32) -> f32 {
    let r = ((c >> 16) & 0xFF) as f32;
    let g = ((c >> 8) & 0xFF) as f32;
    let b = (c & 0xFF) as f32;
    (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0
}

pub fn parse_omarchy_colors(text: &str) -> Option<OmarchyPalette> {
    let mut map = std::collections::HashMap::new();
    let mut mode: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim();
        let v = v.trim();
        if k == "mode" {
            mode = Some(v.trim_matches('"').to_ascii_lowercase());
        } else if let Some(c) = parse_hex(v.split_whitespace().next().unwrap_or("")) {
            map.insert(k.to_string(), c);
        }
    }
    let background = *map.get("background")?;
    let foreground = *map.get("foreground")?;
    let dark = match mode.as_deref() {
        Some("light") => false,
        Some("dark") => true,
        _ => luminance(background) < 0.5,
    };
    let get = |k: &str, fallback: u32| map.get(k).copied().unwrap_or(fallback);
    let accent = map
        .get("accent")
        .or_else(|| map.get("blue"))
        .copied()
        .unwrap_or(if dark { 0x3EA66B } else { 0x2E7D4F });
    let (deeper, lighter) = if dark { (0x000000, 0xFFFFFF) } else { (0xFFFFFF, 0x000000) };
    Some(OmarchyPalette {
        dark,
        accent,
        background,
        dark_background: get("dark_background", mix(background, deeper, 0.18)),
        darker_background: get("darker_background", mix(background, deeper, 0.35)),
        lighter_background: get("lighter_background", mix(background, lighter, 0.08)),
        foreground,
        muted: get("muted", mix(foreground, background, 0.45)),
        selection: get("selection", mix(accent, background, 0.7)),
        red: get("red", if dark { 0xF87171 } else { 0xB42318 }),
    })
}

pub fn omarchy_colors_path() -> Option<PathBuf> {
    Some(state_home()?.join("omarchy/current/theme/colors.toml"))
}

/// True when running on an Omarchy desktop (its live theme palette exists).
pub fn omarchy_present() -> bool {
    omarchy_colors_path().is_some_and(|p| p.is_file())
}

mod live {
    use super::OmarchyPalette;
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub static PALETTE: RwLock<Option<OmarchyPalette>> = RwLock::new(None);
    pub static CHANGED: AtomicBool = AtomicBool::new(false);
    pub static LOADED: AtomicBool = AtomicBool::new(false);

    pub fn store(p: Option<OmarchyPalette>) -> bool {
        let mut slot = PALETTE.write().unwrap_or_else(|e| e.into_inner());
        LOADED.store(true, Ordering::Release);
        if *slot != p {
            *slot = p;
            true
        } else {
            false
        }
    }
}

fn load_omarchy_palette() -> Option<OmarchyPalette> {
    let text = std::fs::read_to_string(omarchy_colors_path()?).ok()?;
    parse_omarchy_colors(&text)
}

/// The current Omarchy palette (loaded on first use, kept fresh by [`watch_omarchy_theme`]).
pub fn omarchy_palette() -> Option<OmarchyPalette> {
    use std::sync::atomic::Ordering;
    if !live::LOADED.load(Ordering::Acquire) {
        live::store(load_omarchy_palette());
    }
    *live::PALETTE.read().unwrap_or_else(|e| e.into_inner())
}

/// Returns true once after the Omarchy theme changed on disk.
pub fn take_omarchy_theme_changed() -> bool {
    live::CHANGED.swap(false, std::sync::atomic::Ordering::AcqRel)
}

/// Watches Omarchy's current theme (`omarchy theme set …`) and wakes the UI when it changes.
pub fn watch_omarchy_theme(waker: rune::Waker) {
    let Some(path) = omarchy_colors_path() else { return };
    let _ = std::thread::Builder::new()
        .name("omarchy-theme-watch".into())
        .spawn(move || {
            let stamp = |p: &Path| {
                std::fs::metadata(p)
                    .and_then(|m| m.modified())
                    .ok()
            };
            // `current/theme` is replaced wholesale on theme switch, so watch the dir too.
            let dir = path.parent().map(Path::to_path_buf);
            let mut last = (stamp(&path), dir.as_deref().and_then(stamp));
            loop {
                std::thread::sleep(std::time::Duration::from_millis(1200));
                let now = (stamp(&path), dir.as_deref().and_then(stamp));
                if now == last {
                    continue;
                }
                last = now;
                if live::store(load_omarchy_palette()) {
                    live::CHANGED.store(true, std::sync::atomic::Ordering::Release);
                    waker();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_user_dirs_download() {
        let home = Path::new("/home/u");
        let text = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"$HOME/Dl\"\n";
        assert_eq!(parse_user_dirs(text, "XDG_DOWNLOAD_DIR", home), Some(PathBuf::from("/home/u/Dl")));
        assert_eq!(parse_user_dirs("XDG_DOWNLOAD_DIR=\"$HOME/\"", "XDG_DOWNLOAD_DIR", home), None);
    }

    #[test]
    fn parses_omarchy_colors() {
        let text = "mode = \"dark\"\n\naccent = \"#ff9f0a\"\nbackground = \"#1c1c1e\"\nforeground = \"#f5f5f7\"\nred = \"#ff5f4a\"\n";
        let p = parse_omarchy_colors(text).unwrap();
        assert!(p.dark);
        assert_eq!(p.accent, 0xFF9F0A);
        assert_eq!(p.background, 0x1C1C1E);
        assert_eq!(p.red, 0xFF5F4A);
    }

    #[test]
    fn infers_light_mode_without_mode_key() {
        let p = parse_omarchy_colors("background = \"#fafafa\"\nforeground = \"#222222\"\n").unwrap();
        assert!(!p.dark);
    }

    #[test]
    fn mix_endpoints() {
        assert_eq!(mix(0x000000, 0xFFFFFF, 0.0), 0x000000);
        assert_eq!(mix(0x000000, 0xFFFFFF, 1.0), 0xFFFFFF);
    }
}
