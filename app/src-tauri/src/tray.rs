use crate::core::{self, Core};
use crate::model::{AnalyzedProvider, Snapshot};
use crate::winmgr;
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayLevel {
    Ok,
    Warning,
    Critical,
}

pub struct TrayMenuState {
    pub autostart_item: CheckMenuItem<Wry>,
}

/// Burnrate "B" (Patch Fell Regular) as a 32x32 alpha mask, same letter as app-icon.svg.
const TRAY_ALPHA: &[u8; 1024] = include_bytes!("../icons/tray-b-32.alpha");

/// The tray shows the Burnrate B tinted by quota state (green / amber / red), in mid
/// tones that read on both light and dark taskbars. Matches --ok/--warn/--danger in the UI.
pub fn render_tray_icon(level: TrayLevel) -> Image<'static> {
    const SIZE: u32 = 32;
    let (r, g, b) = match level {
        TrayLevel::Ok => (0x5fu8, 0xa8u8, 0x77u8),
        TrayLevel::Warning => (0xf5u8, 0x9eu8, 0x0bu8),
        TrayLevel::Critical => (0xefu8, 0x44u8, 0x44u8),
    };

    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for &alpha in TRAY_ALPHA.iter() {
        rgba.extend_from_slice(&[r, g, b, alpha]);
    }
    Image::new_owned(rgba, SIZE, SIZE)
}

fn format_short_rem(p: &AnalyzedProvider) -> String {
    let w5 = &p.five_hour;
    if w5.state == "idle_reset" {
        return "Hazır".to_string();
    }
    let Some(rem) = w5.remaining_sec else {
        return "—".to_string();
    };
    if rem <= 0 {
        return "0dk".to_string();
    }
    let hours = rem / 3600;
    let mins = (rem % 3600) / 60;
    if hours > 0 && mins > 0 {
        format!("{hours}sa {mins}dk")
    } else if hours > 0 {
        format!("{hours}sa")
    } else {
        format!("{}dk", mins.max(1))
    }
}

fn short_name<'a>(id: &str, fallback: &'a str) -> &'a str {
    match id {
        "claude" => "Claude",
        "codex" => "Codex",
        "antigravity" => "Antigravity",
        "antigravity-gemini" => "AG Gemini",
        "antigravity-claude" => "AG Claude",
        _ => fallback,
    }
}

pub fn build_tooltip(snap: &Snapshot) -> String {
    let mut lines = Vec::with_capacity(4);
    lines.push("Burnrate".to_string());
    for p in &snap.providers {
        if p.source_type == "awaiting" {
            continue;
        }
        let name = short_name(&p.id, &p.name);
        let pct = match p.five_hour.used_pct {
            Some(u) => format!("%{}", u.round() as i64),
            None => "—".to_string(),
        };
        let rem = if p.is_stale { "Son değer".to_string() } else { format_short_rem(p) };
        lines.push(format!("{name} {pct} · {rem}"));
    }
    let joined = lines.join("\n");
    if joined.chars().count() <= 120 {
        joined
    } else {
        joined.chars().take(119).collect::<String>() + "…"
    }
}

pub fn determine_level(snap: &Snapshot) -> TrayLevel {
    let mut has_warning = false;
    for p in &snap.providers {
        for alert in [p.five_hour.alert.as_ref(), p.seven_day.alert.as_ref()]
            .into_iter()
            .flatten()
        {
            if alert.level == "critical" {
                return TrayLevel::Critical;
            }
            has_warning = true;
        }
    }
    if has_warning {
        TrayLevel::Warning
    } else {
        TrayLevel::Ok
    }
}

pub fn update_tray(app: &AppHandle, core: &Core, snap: &Snapshot) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    let tooltip = build_tooltip(snap);
    let _ = tray.set_tooltip(Some(tooltip));

    let level = determine_level(snap);
    let mut changed = true;
    if let Ok(mut guard) = core.last_tray_level.lock() {
        if *guard == Some(level) {
            changed = false;
        } else {
            *guard = Some(level);
        }
    }
    if changed {
        let _ = tray.set_icon(Some(render_tray_icon(level)));
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

    let show_main_item = MenuItem::with_id(app, "show_main", "Tam Panel", true, None::<&str>)?;
    let toggle_minibar_item =
        MenuItem::with_id(app, "toggle_minibar", "Mini Bar", true, None::<&str>)?;
    let refresh_item = MenuItem::with_id(app, "refresh", "Yenile", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        "autostart",
        "Başlangıçta Aç",
        true,
        autostart_enabled,
        None::<&str>,
    )?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Çıkış", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_main_item,
            &toggle_minibar_item,
            &refresh_item,
            &sep1,
            &autostart_item,
            &sep2,
            &quit_item,
        ],
    )?;

    app.manage(TrayMenuState {
        autostart_item: autostart_item.clone(),
    });

    let _tray = TrayIconBuilder::with_id("main")
        .icon(render_tray_icon(TrayLevel::Ok))
        .tooltip("Burnrate")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show_main" => winmgr::show_main(app),
            "toggle_minibar" => winmgr::toggle_minibar(app),
            "refresh" => {
                let app_handle = app.clone();
                let core = Arc::clone(&app.state::<Arc<Core>>());
                tauri::async_runtime::spawn_blocking(move || {
                    core::refresh(&app_handle, &core, true, true);
                });
            }
            "autostart" => {
                let manager = app.autolaunch();
                let current = manager.is_enabled().unwrap_or(false);
                let next = !current;
                let ok = if next {
                    manager.enable().is_ok()
                } else {
                    manager.disable().is_ok()
                };
                if ok {
                    if let Some(menu_state) = app.try_state::<TrayMenuState>() {
                        let _ = menu_state.autostart_item.set_checked(next);
                    }
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                winmgr::toggle_main(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}
