use crate::model::{parse_i64, parse_num, AppState, ManualResetCredit, PlannedTask};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// Serialises read-modify-write cycles on the state file. Settings, tasks and the
/// notification log all live in one file, so two writers must not interleave.
static STATE_LOCK: Mutex<()> = Mutex::new(());

pub fn lock_state() -> MutexGuard<'static, ()> {
    STATE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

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
    let _guard = lock_state();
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
    if let Some(lang) = obj.get("language").and_then(|v| v.as_str()) {
        if matches!(lang, "tr" | "en" | "de") {
            state.settings.language = lang.to_string();
        }
    }
    if let Some(cur) = obj.get("currency").and_then(|v| v.as_str()) {
        if matches!(cur, "TRY" | "USD" | "EUR") {
            state.settings.currency = cur.to_string();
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

    if let Some(map) = obj.get("manualResetCredits").and_then(|v| v.as_object()) {
        const KNOWN_RESET_TOOLS: [&str; 3] = ["claude", "codex", "antigravity"];
        let mut next = state.settings.manual_reset_credits.clone();
        for (k, v) in map {
            if !KNOWN_RESET_TOOLS.contains(&k.as_str()) {
                continue;
            }
            if v.is_null() {
                next.remove(k);
                continue;
            }
            let Some(entry) = v.as_object() else {
                continue;
            };
            let count = entry
                .get("count")
                .and_then(parse_num)
                .map(|n| clamp_round(n, 0, 99) as u32)
                .unwrap_or(0);
            if count == 0 {
                next.remove(k);
            } else {
                let expires_at = entry
                    .get("expiresAt")
                    .and_then(parse_i64)
                    .filter(|&ts| ts > 0);
                next.insert(k.clone(), ManualResetCredit { count, expires_at });
            }
        }
        state.settings.manual_reset_credits = next;
    }

    let _ = save_state(&state, state_file);
    state
}

// ---------- Planned tasks ----------

const TASK_SIZES: [&str; 3] = ["small", "medium", "large"];
const MAX_TASKS: usize = 200;

fn clean_title(v: &Value) -> Option<String> {
    let t: String = v.as_str()?.split_whitespace().collect::<Vec<_>>().join(" ");
    (!t.is_empty()).then(|| t.chars().take(120).collect())
}

fn clean_note(v: &Value) -> Option<String> {
    Some(v.as_str()?.trim().chars().take(4000).collect())
}

/// "any" or a provider-id shaped string; unknown ids are kept so tools added later
/// (or temporarily switched off) don't lose their tasks.
fn clean_tool(v: &Value) -> Option<String> {
    let t = v.as_str()?.trim();
    let ok = !t.is_empty()
        && t.len() <= 32
        && t.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    ok.then(|| t.to_string())
}

fn clean_size(v: &Value) -> Option<String> {
    let s = v.as_str()?;
    TASK_SIZES.contains(&s).then(|| s.to_string())
}

fn new_task_id(now_sec: i64, existing: &[PlannedTask]) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let mut n = 0u32;
    loop {
        let id = format!("t{now_sec:x}{:x}", nanos.wrapping_add(n));
        if !existing.iter().any(|t| t.id == id) {
            return id;
        }
        n += 1;
    }
}

/// Adds a task from `{title, tool?, size?, note?}`. Returns an error message for the UI.
pub fn add_task(payload: &Value, state_file: &Path, now_sec: i64) -> Result<PlannedTask, String> {
    let _guard = lock_state();
    let mut state = load_state(state_file);
    prune_done_tasks(&mut state, now_sec);
    let title = payload.get("title").and_then(clean_title).ok_or("İşin bir adı olmalı")?;
    if state.tasks.iter().filter(|t| t.done_at.is_none()).count() >= MAX_TASKS {
        return Err("Çok fazla açık iş var".into());
    }
    let task = PlannedTask {
        id: new_task_id(now_sec, &state.tasks),
        title,
        tool: payload.get("tool").and_then(clean_tool).unwrap_or_else(|| "any".into()),
        size: payload.get("size").and_then(clean_size).unwrap_or_else(|| "medium".into()),
        note: payload.get("note").and_then(clean_note).unwrap_or_default(),
        created_at: now_sec,
        snoozed_until: None,
        done_at: None,
    };
    state.tasks.push(task.clone());
    save_state(&state, state_file).map_err(|e| e.to_string())?;
    Ok(task)
}

/// Patches a task. Besides the editable fields, `done: bool` marks it done or open
/// again and `snoozeMinutes: n` hides it from suggestions for n minutes (0 clears).
pub fn update_task(id: &str, payload: &Value, state_file: &Path, now_sec: i64) -> Result<(), String> {
    let _guard = lock_state();
    let mut state = load_state(state_file);
    let task = state.tasks.iter_mut().find(|t| t.id == id).ok_or("İş bulunamadı")?;
    if let Some(v) = payload.get("title") {
        task.title = clean_title(v).ok_or("İşin bir adı olmalı")?;
    }
    if let Some(t) = payload.get("tool").and_then(clean_tool) {
        task.tool = t;
    }
    if let Some(s) = payload.get("size").and_then(clean_size) {
        task.size = s;
    }
    if let Some(n) = payload.get("note").and_then(clean_note) {
        task.note = n;
    }
    if let Some(done) = payload.get("done").and_then(|v| v.as_bool()) {
        task.done_at = done.then_some(now_sec);
        task.snoozed_until = None;
    }
    if let Some(m) = payload.get("snoozeMinutes").and_then(parse_num) {
        let m = clamp_round(m, 0, 7 * 24 * 60);
        task.snoozed_until = (m > 0).then_some(now_sec + m * 60);
    }
    save_state(&state, state_file).map_err(|e| e.to_string())
}

pub fn delete_task(id: &str, state_file: &Path) -> Result<(), String> {
    let _guard = lock_state();
    let mut state = load_state(state_file);
    let before = state.tasks.len();
    state.tasks.retain(|t| t.id != id);
    if state.tasks.len() == before {
        return Err("İş bulunamadı".into());
    }
    save_state(&state, state_file).map_err(|e| e.to_string())
}

/// Drops finished tasks older than 30 days so the file doesn't grow forever.
pub fn prune_done_tasks(state: &mut AppState, now_sec: i64) -> bool {
    let before = state.tasks.len();
    state
        .tasks
        .retain(|t| t.done_at.map_or(true, |d| now_sec - d <= 30 * 86400));
    state.tasks.len() != before
}

#[cfg(test)]
mod task_tests {
    use super::*;
    use serde_json::json;

    fn tmp(name: &str) -> std::path::PathBuf {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("burnrate-{name}-{ms}.json"))
    }

    #[test]
    fn add_update_delete_roundtrip() {
        let f = tmp("tasks");
        let t = add_task(&json!({"title": "  macOS   build ", "size": "large", "tool": "claude"}), &f, 100).unwrap();
        assert_eq!(t.title, "macOS build");
        assert_eq!(t.size, "large");
        assert!(add_task(&json!({"title": "   "}), &f, 100).is_err());
        assert!(add_task(&json!({"title": "x", "tool": "../evil"}), &f, 100).unwrap().tool == "any");

        update_task(&t.id, &json!({"snoozeMinutes": 60}), &f, 200).unwrap();
        assert_eq!(load_state(&f).tasks[0].snoozed_until, Some(200 + 3600));
        update_task(&t.id, &json!({"done": true}), &f, 300).unwrap();
        let s = load_state(&f);
        assert_eq!(s.tasks[0].done_at, Some(300));
        assert_eq!(s.tasks[0].snoozed_until, None);

        delete_task(&t.id, &f).unwrap();
        assert_eq!(load_state(&f).tasks.len(), 1);
        assert!(delete_task("nope", &f).is_err());
        let _ = fs::remove_file(&f);
    }

    #[test]
    fn settings_update_keeps_tasks() {
        let f = tmp("tasks-settings");
        add_task(&json!({"title": "a"}), &f, 1).unwrap();
        update_settings(&json!({"theme": "dark"}), &f);
        assert_eq!(load_state(&f).tasks.len(), 1);
        let _ = fs::remove_file(&f);
    }

    #[test]
    fn manual_reset_credits_save_clamp_and_clear() {
        let f = tmp("reset-credits");
        let s = update_settings(
            &json!({
                "manualResetCredits": {
                    "claude": { "count": 2, "expiresAt": 1_800_000_000 },
                    "codex": { "count": 150, "expiresAt": null },
                    "unknown": { "count": 5 }
                }
            }),
            &f,
        );
        assert_eq!(s.settings.manual_reset_credits["claude"].count, 2);
        assert_eq!(s.settings.manual_reset_credits["claude"].expires_at, Some(1_800_000_000));
        assert_eq!(s.settings.manual_reset_credits["codex"].count, 99);
        assert!(!s.settings.manual_reset_credits.contains_key("unknown"));

        let s2 = update_settings(&json!({ "manualResetCredits": { "claude": { "count": 0 } } }), &f);
        assert!(!s2.settings.manual_reset_credits.contains_key("claude"));
        assert_eq!(s2.settings.manual_reset_credits["codex"].count, 99);
        let _ = fs::remove_file(&f);
    }
}
