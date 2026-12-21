use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AutostartStatus {
    pub supported: bool,
    pub enabled: bool,
    pub shortcut_path: Option<String>,
    pub start_script_path: Option<String>,
    pub note: Option<String>,
}

#[cfg(windows)]
fn windows_startup_shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup")
            .join("GeminiOmni.lnk"),
    )
}

#[cfg(windows)]
fn resolve_start_script(base_dir: &Path) -> Option<PathBuf> {
    let candidate = base_dir.join("scripts").join("start.ps1");
    if candidate.is_file() {
        return Some(candidate);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let beside = parent.join("scripts").join("start.ps1");
        if beside.is_file() {
            return Some(beside);
        }
    }
    None
}

pub fn get_autostart_status(base_dir: &Path) -> AutostartStatus {
    #[cfg(windows)]
    {
        let shortcut = windows_startup_shortcut_path();
        let enabled = shortcut.as_ref().is_some_and(|p| p.is_file());
        let start_script = resolve_start_script(base_dir);
        AutostartStatus {
            supported: shortcut.is_some(),
            enabled,
            shortcut_path: shortcut.map(|p| p.display().to_string()),
            start_script_path: start_script.map(|p| p.display().to_string()),
            note: Some(
                "Menjalankan Gemini Omni dan Tailscale Funnel otomatis saat Windows login."
                    .to_owned(),
            ),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = base_dir;
        AutostartStatus {
            supported: false,
            enabled: false,
            shortcut_path: None,
            start_script_path: None,
            note: Some(
                "Auto-startup toggle otomatis tersedia untuk Windows. Di macOS/Linux gunakan launchd atau systemd --user sesuai README."
                    .to_owned(),
            ),
        }
    }
}

pub fn set_autostart_enabled(base_dir: &Path, enabled: bool) -> Result<AutostartStatus, String> {
    #[cfg(windows)]
    {
        let Some(shortcut_path) = windows_startup_shortcut_path() else {
            return Err("APPDATA environment variable is missing; cannot resolve Startup folder."
                .to_owned());
        };

        if !enabled {
            if shortcut_path.exists() {
                std::fs::remove_file(&shortcut_path).map_err(|e| {
                    format!(
                        "failed to remove startup shortcut {}: {e}",
                        shortcut_path.display()
                    )
                })?;
            }
            return Ok(get_autostart_status(base_dir));
        }

        if let Some(parent) = shortcut_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!("failed to ensure Startup directory {}: {e}", parent.display())
            })?;
        }

        let (target_path, arguments, working_dir) = if let Some(script) =
            resolve_start_script(base_dir)
        {
            let root = script
                .parent()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
                .unwrap_or_else(|| base_dir.to_path_buf());
            (
                "powershell.exe".to_owned(),
                format!(
                    "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\"",
                    script.display()
                ),
                root.display().to_string(),
            )
        } else {
            let exe = std::env::current_exe()
                .map_err(|e| format!("cannot locate gemini-omni executable: {e}"))?;
            (
                exe.display().to_string(),
                format!("serve --data-dir \"{}\"", base_dir.display()),
                base_dir.display().to_string(),
            )
        };

        let ps_cmd = "$ws = New-Object -ComObject WScript.Shell; \
            $sc = $ws.CreateShortcut($env:OMNI_AS_LINK); \
            $sc.TargetPath = $env:OMNI_AS_TARGET; \
            $sc.Arguments = $env:OMNI_AS_ARGS; \
            $sc.WorkingDirectory = $env:OMNI_AS_CWD; \
            $sc.WindowStyle = 7; \
            $sc.Description = 'Gemini Omni Local AI Gateway, MCP Server & Tailscale Funnel'; \
            $sc.Save()";

        let out = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                ps_cmd,
            ])
            .env("OMNI_AS_LINK", shortcut_path.as_os_str())
            .env("OMNI_AS_TARGET", &target_path)
            .env("OMNI_AS_ARGS", &arguments)
            .env("OMNI_AS_CWD", &working_dir)
            .output()
            .map_err(|e| format!("failed to launch powershell.exe for shortcut creation: {e}"))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            return Err(format!("failed to create Windows autostart shortcut: {stderr}"));
        }

        if !shortcut_path.is_file() {
            return Err(format!(
                "autostart shortcut was not created at {}",
                shortcut_path.display()
            ));
        }

        Ok(get_autostart_status(base_dir))
    }

    #[cfg(not(windows))]
    {
        let _ = (base_dir, enabled);
        Err("Windows autostart shortcut toggle is only supported on Windows. Use launchd (macOS) or systemd --user (Linux).".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_status_is_well_formed() {
        let dir = std::env::temp_dir();
        let st = get_autostart_status(&dir);
        #[cfg(windows)]
        {
            assert!(st.supported);
            assert!(
                st.shortcut_path
                    .as_deref()
                    .unwrap_or("")
                    .ends_with("GeminiOmni.lnk")
            );
        }
        #[cfg(not(windows))]
        {
            assert!(!st.supported);
        }
    }
}
