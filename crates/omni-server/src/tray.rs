use std::sync::Arc;
use std::time::Duration;

use image::imageops::FilterType;
use omni_core::VERSION;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

use crate::state::AppState;

const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../web/logo.png");

fn decode_tray_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let decoded =
        image::load_from_memory_with_format(TRAY_ICON_PNG, image::ImageFormat::Png).ok()?;
    let rgba = if decoded.width() == 32 && decoded.height() == 32 {
        decoded.into_rgba8()
    } else {
        decoded
            .resize_exact(32, 32, FilterType::Lanczos3)
            .into_rgba8()
    };
    let (width, height) = rgba.dimensions();
    Some((rgba.into_raw(), width, height))
}

fn load_tray_icon() -> Option<tray_icon::Icon> {
    if let Some((rgba, width, height)) = decode_tray_rgba()
        && let Ok(icon) = tray_icon::Icon::from_rgba(rgba, width, height)
    {
        return Some(icon);
    }
    let fallback = [234u8, 88, 12, 255].repeat(16 * 16);
    tray_icon::Icon::from_rgba(fallback, 16, 16).ok()
}

fn open_url_in_browser(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn copy_text_to_clipboard(text: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        let _ = cb.set_text(text.to_owned());
    }
}

fn active_mcp_url(state: &AppState) -> String {
    let tun = state.tunnel.status();
    if tun.active
        && let Some(u) = tun.mcp_url
        && !u.trim().is_empty()
    {
        return u;
    }
    let cfg = state.config_snapshot();
    let tok = state.mcp_token_value();
    format!("http://127.0.0.1:{}/{}/mcp", cfg.server.port, tok)
}

fn cleanup_own_pid_file(state: &AppState) {
    let pid_file = state.base_dir.join("omni.pid");
    if let Ok(raw) = std::fs::read_to_string(&pid_file)
        && raw.trim().parse::<u32>().ok() == Some(std::process::id())
    {
        let _ = std::fs::remove_file(&pid_file);
    }
}

#[cfg(windows)]
fn pump_windows_messages() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(not(windows))]
fn pump_windows_messages() {}

pub fn start_tray_if_enabled(
    state: Arc<AppState>,
    shutdown_tx: tokio::sync::watch::Sender<bool>,
) {
    let cfg = state.config_snapshot();
    if !cfg.features.tray_enabled {
        return;
    }
    let admin_port = cfg.admin.port;
    let mcp_port = cfg.server.port;
    let shutdown_rx = shutdown_tx.subscribe();

    std::thread::Builder::new()
        .name("omni-tray".to_owned())
        .spawn(move || {
            let Some(icon) = load_tray_icon() else {
                return;
            };

            let menu = Menu::new();
            let status_item = MenuItem::new(format!("Gemini Omni v{VERSION} (Aktif)"), false, None);
            let open_dashboard_item = MenuItem::new(
                format!("Buka Dashboard (http://127.0.0.1:{admin_port}/)"),
                true,
                None,
            );
            let copy_mcp_item = MenuItem::new("Salin URL MCP Aktif", true, None);
            let separator = PredefinedMenuItem::separator();
            let exit_item = MenuItem::new("Exit / Hentikan Gemini Omni", true, None);

            let open_id = open_dashboard_item.id().clone();
            let copy_id = copy_mcp_item.id().clone();
            let exit_id = exit_item.id().clone();

            let _ = menu.append(&status_item);
            let _ = menu.append(&open_dashboard_item);
            let _ = menu.append(&copy_mcp_item);
            let _ = menu.append(&separator);
            let _ = menu.append(&exit_item);

            let tooltip =
                format!("Gemini Omni v{VERSION} - Aktif (Dashboard :{admin_port} | MCP :{mcp_port})");
            let tray = match tray_icon::TrayIconBuilder::new()
                .with_tooltip(tooltip)
                .with_icon(icon)
                .with_menu(Box::new(menu))
                .build()
            {
                Ok(t) => t,
                Err(_) => return,
            };

            let menu_rx = MenuEvent::receiver();
            let dashboard_url = format!("http://127.0.0.1:{admin_port}/");

            loop {
                pump_windows_messages();

                if *shutdown_rx.borrow() {
                    drop(tray);
                    break;
                }

                while let Ok(ev) = menu_rx.try_recv() {
                    if ev.id == open_id {
                        open_url_in_browser(&dashboard_url);
                    } else if ev.id == copy_id {
                        let url = active_mcp_url(&state);
                        copy_text_to_clipboard(&url);
                    } else if ev.id == exit_id {
                        cleanup_own_pid_file(&state);
                        let _ = shutdown_tx.send(true);
                        drop(tray);
                        std::thread::spawn(|| {
                            std::thread::sleep(Duration::from_secs(5));
                            std::process::exit(0);
                        });
                        return;
                    }
                }

                std::thread::sleep(Duration::from_millis(40));
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::decode_tray_rgba;

    #[test]
    fn tray_icon_decodes_to_32x32_rgba() {
        let (rgba, width, height) =
            decode_tray_rgba().expect("web/logo.png must decode and resize to 32x32");
        assert_eq!((width, height), (32, 32));
        assert_eq!(rgba.len(), 32 * 32 * 4);
    }
}
