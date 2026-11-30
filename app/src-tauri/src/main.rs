#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod collectors;
mod commands;
mod config;
mod core;
mod detect;
mod engine;
mod history;
mod model;
mod notify;
mod store;
mod tray;
mod updater;
mod winmgr;

use config::AppPaths;
use core::Core;
use std::sync::Arc;
use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

fn main() {
    let started_by_autostart = std::env::args().any(|arg| arg == "--autostart");
    let core = Arc::new(Core::new(AppPaths::detect()));

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            winmgr::show_main(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .manage(core)
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::refresh,
            commands::update_settings,
            commands::add_task,
            commands::update_task,
            commands::delete_task,
            commands::test_toast,
            commands::show_main,
            commands::show_minibar,
            commands::hide_minibar,
            commands::resize_minibar,
            commands::get_autostart,
            commands::set_autostart,
            commands::open_url,
        ])
        .setup(move |app| {
            tray::setup_tray(app.handle())?;

            let core_arc = Arc::clone(&app.state::<Arc<Core>>());
            core::start_background_loop(app.handle().clone(), core_arc);

            if started_by_autostart {
                winmgr::show_minibar(app.handle());
            } else {
                winmgr::show_main(app.handle());
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
