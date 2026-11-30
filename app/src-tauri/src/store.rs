use crate::model::{parse_num, AppState};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn ensure_dir(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)
}

pub fn atomic_write_json<T: Serialize>(file_path: &Path, data: &T) -> std::io::Result<()> {
    if let Some(parent) = file_path.parent() {
        ensure_dir(parent)?;
    }
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let pid = std::process::id();
    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data.json");
    let tmp_path = file_path.with_file_name(format!("{file_name}.{pid}.{ms}.tmp"));
    let json = serde_json::to_string_pretty(data)?;
    fs::write(&tmp_path, json)?;
    if let Err(err) = fs::rename(&tmp_path, file_path) {
        // Fallback if rename over existing file fails on some filesystems
        let _ = fs::remove_file(file_path);
        if fs::rename(&tmp_path, file_path).is_err() {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
    }
    Ok(())
}

pub fn load_state(state_file: &Path) -> AppState {
    match fs::read_to_string(state_file) {
        Ok(raw) => serde_json::from_str::<AppState>(&raw).unwrap_or_default(),
        Err(_) => AppState::default(),
    }
}

pub fn save_state(state: &AppState, state_file: &Path) -> std::io::Result<()> {
    atomic_write_json(state_file, state)
}

fn clamp_round(val: f64, min: i64, max: i64) -> i64 {
    (val.round() as i64).clamp(min, max)
}

pub fn update_settings(partial: &Value, state_file: &Path) -> AppState {
    let mut state = load_state(state_file);
    let Some(obj) = partial.as_object() else {
        let _ = save_state(&state, state_file);
        return state;
    };

    if let Some(v) = obj.get("burnAlertMinutes").and_then(parse_num) {
        state.settings.burn_alert_minutes = clamp_round(v, 10, 240);
    }
    if let Some(v) = obj.get("burnCriticalMinutes").and_then(parse_num) {
        state.settings.burn_critical_minutes = clamp_round(v, 5, 120);
    }
    if let Some(v) = obj.get("burnUnderuseMaxPct").and_then(parse_num) {
        state.settings.burn_underuse_max_pct = clamp_round(v, 10, 95);
    }
    if let Some(v) = obj.get("weeklyAlertHours").and_then(parse_num) {
        state.settings.weekly_alert_hours = clamp_round(v, 4, 72);
    }
    if let Some(v) = obj.get("weeklyUnderuseMaxPct").and_then(parse_num) {
        state.settings.weekly_underuse_max_pct = clamp_round(v, 10, 95);
    }
    if let Some(v) = obj.get("toastCooldownMinutes").and_then(parse_num) {
        state.settings.toast_cooldown_minutes = clamp_round(v, 5, 240);
    }
    if let Some(v) = obj.get("monthlyCostTryClaude").and_then(parse_num) {
        state.settings.monthly_cost_try_claude = clamp_round(v, 0, 50000);
    }
    if let Some(v) = obj.get("monthlyCostTryCodex").and_then(parse_num) {
        state.settings.monthly_cost_try_codex = clamp_round(v, 0, 50000);
    }
    if let Some(v) = obj.get("monthlyCostTryAntigravity").and_then(parse_num) {
        state.settings.monthly_cost_try_antigravity = clamp_round(v, 0, 50000);
    }
    if let Some(b) = obj.get("toastEnabled").and_then(|v| v.as_bool()) {
        state.settings.toast_enabled = b;
    }
    if let Some(t) = obj.get("theme").and_then(|v| v.as_str()) {
        if t == "dark" || t == "light" || t == "system" {
            state.settings.theme = t.to_string();
        }
    }

    if let Some(m) = obj.get("numberColorMode").and_then(|v| v.as_str()) {
        if matches!(m, "threshold" | "status" | "off") {
            state.settings.number_color_mode = m.to_string();
        }
    }
    if let Some(v) = obj.get("numberWarnPct").and_then(parse_num) {
        state.settings.number_warn_pct = clamp_round(v, 5, 95);
    }
    if let Some(v) = obj.get("numberDangerPct").and_then(parse_num) {
        state.settings.number_danger_pct = clamp_round(v, 10, 100);
    }
    // Red must sit above amber, whichever of the two was just changed.
    if state.settings.number_danger_pct <= state.settings.number_warn_pct {
        state.settings.number_danger_pct = (state.settings.number_warn_pct + 1).min(100);
    }

    if let Some(list) = obj.get("disabledTools").and_then(|v| v.as_array()) {
        const KNOWN: [&str; 3] = ["claude", "codex", "antigravity"];
        let mut ids: Vec<String> = list
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|id| KNOWN.contains(id))
            .map(str::to_string)
            .collect();
        ids.sort();
        ids.dedup();
        state.settings.disabled_tools = ids;
    }

    let _ = save_state(&state, state_file);
    state
}
