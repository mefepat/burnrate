use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Position, Size, WebviewWindow,
};

/// Height of the mini bar window in logical pixels (matches `.mini-bar` in styles.css).
pub const MINIBAR_HEIGHT: f64 = 36.0;
const MINIBAR_MIN_WIDTH: f64 = 96.0;
const MINIBAR_MAX_WIDTH: f64 = 960.0;

/// Tells the mini bar page whether its window is on screen, so it can play its
/// enter animation on show and reset to the hidden pose while it is away.
const MINIBAR_VISIBILITY_EVENT: &str = "minibar-visibility";

pub fn show_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn toggle_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
        }
    }
}

fn minibar(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("minibar")
}

pub fn show_minibar(app: &AppHandle) {
    let Some(win) = minibar(app) else { return };
    if !win.is_visible().unwrap_or(false) {
        // Park it in the top-right corner of its monitor, using its current width
        // (the page resizes the window to fit its content).
        let monitor = win
            .current_monitor()
            .ok()
            .flatten()
            .or_else(|| app.primary_monitor().ok().flatten());
        if let Some(mon) = monitor {
            let scale = mon.scale_factor();
            let pos = mon.position();
            let size = mon.size();
            let width = win.outer_size().map(|s| s.width as i32).unwrap_or(0);
            let x = pos.x + size.width as i32 - width - (24.0 * scale).round() as i32;
            let y = pos.y + (16.0 * scale).round() as i32;
            let _ = win.set_position(Position::Physical(PhysicalPosition::new(x, y)));
        }
    }
    let _ = win.set_always_on_top(true);
    let _ = win.show();
    let _ = win.set_focus();
    let _ = app.emit_to("minibar", MINIBAR_VISIBILITY_EVENT, true);
}

pub fn hide_minibar(app: &AppHandle) {
    if let Some(win) = minibar(app) {
        let _ = win.hide();
        let _ = app.emit_to("minibar", MINIBAR_VISIBILITY_EVENT, false);
    }
}

pub fn toggle_minibar(app: &AppHandle) {
    if let Some(win) = minibar(app) {
        if win.is_visible().unwrap_or(false) {
            hide_minibar(app);
        } else {
            show_minibar(app);
        }
    }
}

/// Resizes the mini bar to `width` logical pixels, keeping its right edge in place so
/// it grows and shrinks towards the screen centre, not off the edge it is parked on.
pub fn resize_minibar(app: &AppHandle, width: f64) {
    let Some(win) = minibar(app) else { return };
    if !width.is_finite() {
        return;
    }
    let width = width.clamp(MINIBAR_MIN_WIDTH, MINIBAR_MAX_WIDTH).ceil();
    let scale = win.scale_factor().unwrap_or(1.0);
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.outer_size()) else {
        return;
    };
    let new_w = (width * scale).round() as i32;
    let new_h = (MINIBAR_HEIGHT * scale).round() as u32;
    if new_w == size.width as i32 && new_h == size.height {
        return;
    }
    let right = pos.x + size.width as i32;
    let _ = win.set_size(Size::Logical(LogicalSize::new(width, MINIBAR_HEIGHT)));
    if win.is_visible().unwrap_or(false) {
        let _ = win.set_position(Position::Physical(PhysicalPosition::new(right - new_w, pos.y)));
    }
}
