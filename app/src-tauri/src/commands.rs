use crate::core::{self, Core};
use crate::model::Snapshot;
use crate::store;
use crate::tray::TrayMenuState;
use crate::winmgr;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

#[derive(Debug, Serialize)]
pub struct ToastResult {
    pub ok: bool,
    pub reason: Option<String>,
}

#[tauri::command]
pub async fn get_snapshot(app: AppHandle, core: State<'_, Arc<Core>>) -> Result<Snapshot, String> {
    let existing = core.snapshot.lock().ok().and_then(|g| g.clone());
    if let Some(snap) = existing {
        return Ok(snap);
    }
    let core_arc = Arc::clone(&core);
    tauri::async_runtime::spawn_blocking(move || core::refresh(&app, &core_arc, false, false))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn refresh(app: AppHandle, core: State<'_, Arc<Core>>) -> Result<Snapshot, String> {
    let core_arc = Arc::clone(&core);
    tauri::async_runtime::spawn_blocking(move || core::refresh(&app, &core_arc, true, true))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    payload: Value,
) -> Result<Snapshot, String> {
    let core_arc = Arc::clone(&core);
    tauri::async_runtime::spawn_blocking(move || {
        store::update_settings(&payload, &core_arc.paths.state_file);
        core::refresh(&app, &core_arc, false, false)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_toast(app: AppHandle) -> Result<ToastResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        match core::send_native_toast(
            &app,
            "Burnrate • Test Bildirimi",
            "Windows bildirimleri aktif. Hakların yanmaya yaklaştığında burada uyarı alacaksın.",
        ) {
            Ok(()) => ToastResult {
                ok: true,
                reason: None,
            },
            Err(err) => ToastResult {
                ok: false,
                reason: Some(err),
            },
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn show_main(app: AppHandle) {
    winmgr::show_main(&app);
}

#[tauri::command]
pub fn show_minibar(app: AppHandle) {
    winmgr::show_minibar(&app);
}

/// The mini bar sizes itself to its content; `width` is in CSS (logical) pixels.
#[tauri::command]
pub fn resize_minibar(app: AppHandle, width: f64) {
    winmgr::resize_minibar(&app, width);
}

#[tauri::command]
pub fn hide_minibar(app: AppHandle) {
    winmgr::hide_minibar(&app);
}

/// Opens an https link in the default browser (About panel links only).
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    if !is_allowed_url(&url) {
        return Err("url not allowed".into());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(&url).spawn().map_err(|e| e.to_string())?;
    #[cfg(all(unix, not(target_os = "macos")))]
    std::process::Command::new("xdg-open").arg(&url).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }
    if let Some(menu_state) = app.try_state::<TrayMenuState>() {
        let _ = menu_state.autostart_item.set_checked(enabled);
    }
    Ok(enabled)
}

/// Only Patch's own sites and the project's GitHub page may be opened. The host is
/// compared exactly, so look-alikes such as `patchtr.com.example.net` are refused.
fn is_allowed_url(url: &str) -> bool {
    const HOSTS: [&str; 3] = ["patchtr.com", "burnrate.patchtr.com", "github.com"];
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    HOSTS.contains(&host)
}

#[cfg(test)]
mod tests {
    use super::is_allowed_url;

    #[test]
    fn allows_only_known_hosts() {
        assert!(is_allowed_url("https://patchtr.com"));
        assert!(is_allowed_url("https://burnrate.patchtr.com/"));
        assert!(is_allowed_url("https://github.com/mefepat/burnrate"));
        assert!(!is_allowed_url("https://patchtr.com.evil.net"));
        assert!(!is_allowed_url("http://patchtr.com"));
        assert!(!is_allowed_url("https://user@evil.net"));
    }
}
