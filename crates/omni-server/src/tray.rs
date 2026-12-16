use std::sync::Arc;

use crate::state::AppState;

pub fn start_tray_if_enabled(state: Arc<AppState>) {
    let enabled = state.config.read().expect("cfg").features.tray_enabled;
    if !enabled {
        return;
    }
    std::thread::Builder::new()
        .name("omni-tray".to_owned())
        .spawn(move || {
            let rgba = [56u8, 189, 248, 255].repeat(16 * 16);
            if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, 16, 16) {
                let _tray = tray_icon::TrayIconBuilder::new()
                    .with_tooltip("Gemini Omni")
                    .with_icon(icon)
                    .build();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(60));
                }
            }
        })
        .ok();
}
