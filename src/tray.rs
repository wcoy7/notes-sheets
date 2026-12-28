//! Cross-platform tray & Dock/taskbar integration helpers (zero `unsafe`).
//!
//! - **Omarchy / Linux:** Uses the native `BarWidget.qml` shell plugin.
//! - **macOS:** Supports toggling `LSUIElement` in `Omabinder.app/Contents/Info.plist`
//!   so the app can run hidden from the Dock (takes effect on next launch).
//! - **Windows:** Defines tray menu configuration ready to attach to `tray-icon` + `muda`
//!   once optional native tray crates are enabled.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayMenuSpec {
    pub tooltip: String,
    pub items: Vec<String>,
}

impl Default for TrayMenuSpec {
    fn default() -> Self {
        Self {
            tooltip: "Omabinder".into(),
            items: vec![
                "Show / Hide Omabinder".into(),
                "New Note".into(),
                "New Sheet".into(),
                "Quit".into(),
            ],
        }
    }
}

/// Returns the `Info.plist` path when running inside a macOS `.app` bundle.
pub fn macos_bundle_info_plist() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let contents = exe.parent()?.parent()?;
    if contents.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let plist = contents.join("Info.plist");
    plist.is_file().then_some(plist)
}

/// Toggles macOS `LSUIElement` (hide from Dock) on the current `.app` bundle's `Info.plist`.
/// Uses `plutil` safely without `unsafe` code; returns an informative message for the user.
pub fn set_macos_hide_from_dock(hide: bool) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let plist = macos_bundle_info_plist()
            .ok_or_else(|| "Not running inside an .app bundle (cannot modify Info.plist).".to_string())?;
        let val = if hide { "true" } else { "false" };
        let status = std::process::Command::new("plutil")
            .args(["-replace", "LSUIElement", "-bool", val])
            .arg(&plist)
            .status()
            .map_err(|e| format!("Could not run plutil: {e}"))?;
        if !status.success() {
            return Err("plutil failed to update LSUIElement in Info.plist.".into());
        }
        Ok(if hide {
            "Dock icon hidden (relaunch Omabinder to apply).".into()
        } else {
            "Dock icon restored (relaunch Omabinder to apply).".into()
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = hide;
        Err("Hide-from-Dock is only available on macOS.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tray_menu_contains_core_actions() {
        let spec = TrayMenuSpec::default();
        assert_eq!(spec.tooltip, "Omabinder");
        assert!(spec.items.iter().any(|i| i.contains("Show / Hide")));
        assert!(spec.items.iter().any(|i| i == "Quit"));
    }
}
