use crate::collectors::antigravity_live::sync_antigravity_usage;
use crate::collectors::claude_oauth::sync_claude_usage;
use crate::collectors::codex_live::sync_codex_usage;
use crate::collectors::copilot_live::sync_copilot_usage;
use crate::collectors::gemini_cli_live::sync_gemini_cli_usage;
use crate::collectors::{collect_all, live};
use crate::config::{
    AppPaths, ANTIGRAVITY_POLL_SEC, CLAUDE_FORCE_GAP_SEC, CLAUDE_POLL_SEC, CODEX_POLL_SEC,
    COPILOT_POLL_SEC, FORCE_MIN_GAP_SEC, GEMINI_CLI_POLL_SEC, POLL_INTERVAL_MS,
};
use crate::engine::analyzer::analyze_providers;
use crate::engine::insights::build_insights;
use crate::engine::queue::suggest_tasks;
use crate::engine::recommender::build_recommendation;
use crate::detect::{self, DetectedTool};
use crate::model::Snapshot;
use crate::notify::evaluate_and_notify;
use crate::store::{ensure_dir, load_state, save_state};
use crate::tray::{self, TrayLevel};
use crate::updater;
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;

pub struct Core {
    pub paths: AppPaths,
    pub snapshot: Mutex<Option<Snapshot>>,
    /// Last contact time per live source ("claude", "codex", "antigravity").
    pub last_sync: Mutex<HashMap<&'static str, Instant>>,
    pub last_tray_level: Mutex<Option<TrayLevel>>,
}

impl Core {
    pub fn new(paths: AppPaths) -> Self {
        let _ = ensure_dir(&paths.data_dir);
        Self {
            paths,
            snapshot: Mutex::new(None),
            last_sync: Mutex::new(HashMap::new()),
            last_tray_level: Mutex::new(None),
        }
    }
}

fn now_unix_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn send_native_toast(app: &AppHandle, title: &str, body: &str) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

/// Returns true when `creds_file` was modified after the last recorded sync attempt in
/// `cache_file` (e.g. the user just ran `/login`), so we should re-sync immediately.
fn creds_updated_since_check(creds_file: &std::path::Path, cache_file: &std::path::Path) -> bool {
    let Some(cache) = live::read_cache(cache_file) else {
        return false;
    };
    if cache.status == Some(429) {
        return false;
    }
    let Some(checked_at) = cache.checked_at else {
        return false;
    };
    let mtime = fs::metadata(creds_file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64);
    mtime.is_some_and(|m| m > checked_at)
}

/// Claims a source for syncing if its poll interval (or, when forced, the minimum gap)
/// has passed since the last attempt, or if `immediate` is true (e.g. fresh login).
fn claim(
    core: &Core,
    key: &'static str,
    interval_sec: u64,
    force_gap_sec: u64,
    force: bool,
    immediate: bool,
) -> bool {
    let Ok(mut map) = core.last_sync.lock() else {
        return false;
    };
    let gap = if immediate {
        Duration::from_secs(3)
    } else {
        Duration::from_secs(if force { force_gap_sec } else { interval_sec })
    };
    if map.get(key).is_some_and(|t| t.elapsed() < gap) {
        return false;
    }
    map.insert(key, Instant::now());
    true
}

/// Contacts the live sources that are due, in parallel.
fn sync_sources(core: &Core, force: bool, active: impl Fn(&str) -> bool) {
    let p = &core.paths;
    let claude_fresh_creds = creds_updated_since_check(&p.claude_creds_file, &p.claude_usage_cache_file);
    let codex_fresh_creds = creds_updated_since_check(&p.codex_auth_file, &p.codex_usage_cache_file);
    let gemini_fresh_creds =
        creds_updated_since_check(&p.gemini_cli_creds_file, &p.gemini_cli_usage_cache_file);
    std::thread::scope(|s| {
        if active("claude")
            && claim(
                core,
                "claude",
                CLAUDE_POLL_SEC,
                CLAUDE_FORCE_GAP_SEC,
                force,
                claude_fresh_creds,
            )
        {
            let claude_force = force || claude_fresh_creds;
            s.spawn(move || {
                sync_claude_usage(
                    &p.claude_creds_file,
                    &p.claude_usage_cache_file,
                    claude_force,
                )
            });
        }
        if active("codex")
            && claim(
                core,
                "codex",
                CODEX_POLL_SEC,
                FORCE_MIN_GAP_SEC,
                force,
                codex_fresh_creds,
            )
        {
            s.spawn(|| sync_codex_usage(&p.codex_auth_file, &p.codex_usage_cache_file));
        }
        if active("antigravity")
            && claim(
                core,
                "antigravity",
                ANTIGRAVITY_POLL_SEC,
                FORCE_MIN_GAP_SEC,
                force,
                false,
            )
        {
            s.spawn(|| {
                sync_antigravity_usage(&p.antigravity_daemon_dir, &p.antigravity_usage_cache_file)
            });
        }
        if active("gemini-cli")
            && claim(
                core,
                "gemini-cli",
                GEMINI_CLI_POLL_SEC,
                FORCE_MIN_GAP_SEC,
                force,
                gemini_fresh_creds,
            )
        {
            s.spawn(|| {
                sync_gemini_cli_usage(&p.gemini_cli_creds_file, &p.gemini_cli_usage_cache_file)
            });
        }
        if active("copilot")
            && claim(
                core,
                "copilot",
                COPILOT_POLL_SEC,
                FORCE_MIN_GAP_SEC,
                force,
                false,
            )
        {
            s.spawn(|| sync_copilot_usage(&p.copilot_apps_files, &p.copilot_usage_cache_file));
        }
    });
}

pub fn refresh(app: &AppHandle, core: &Core, notify: bool, force: bool) -> Snapshot {
    let state = load_state(&core.paths.state_file);
    let tools: Vec<DetectedTool> = detect::detect_tools();
    let disabled = state.settings.disabled_tools.clone();
    let active = |id: &str| detect::is_active(&tools, &disabled, id);
    sync_sources(core, force, &active);
    let now_sec = now_unix_sec();
    let mut raw_providers: Vec<_> = collect_all(&core.paths, now_sec)
        .into_iter()
        .filter(|p| active(detect::tool_id_for_provider(&p.id)))
        .collect();
    // Keep providers with real quota data at the top; sink awaiting/unauthenticated tools
    // to the bottom so active tools are visible without scrolling.
    raw_providers.sort_by_key(|p| p.updated_at.is_none());
    let providers = analyze_providers(raw_providers, &state.settings, now_sec);
    let recommendation = build_recommendation(&providers);
    let insights = build_insights(&providers, &state.settings, now_sec, &core.paths);

    let task_suggestions = suggest_tasks(&providers, &state.tasks, now_sec);
    let update_available = updater::check_for_update(&core.paths.update_cache_file, now_sec);

    if notify {
        evaluate_and_notify(&providers, &task_suggestions, &core.paths.state_file, now_sec, |t, b| {
            send_native_toast(app, t, b).is_ok()
        });
        if let Some(ref upd) = update_available {
            let mut st = load_state(&core.paths.state_file);
            let key = format!("update:{}", upd.version);
            if st.settings.toast_enabled && !st.sent_notifications.contains_key(&key) {
                let title = format!("Burnrate v{} hazır", upd.version);
                let body = "Yeni sürümü indirmek için burnrate.patchtr.com'u aç.";
                if send_native_toast(app, &title, body).is_ok() {
                    st.sent_notifications.insert(key, now_sec);
                    let _ = save_state(&st, &core.paths.state_file);
                }
            }
        }
    }

    let snap = Snapshot {
        generated_at: now_sec,
        providers,
        recommendation,
        insights,
        settings: state.settings,
        tools,
        tasks: state.tasks,
        task_suggestions,
        update_available,
    };

    if let Ok(mut guard) = core.snapshot.lock() {
        *guard = Some(snap.clone());
    }

    let _ = app.emit("snapshot", &snap);
    tray::update_tray(app, core, &snap);
    snap
}

/// After a task edit: re-match tasks against the quota already on hand instead of
/// contacting every service again. Falls back to a full refresh before the first one.
pub fn refresh_tasks(app: &AppHandle, core: &Core) -> Snapshot {
    let cached = core.snapshot.lock().ok().and_then(|g| g.clone());
    let Some(mut snap) = cached else {
        return refresh(app, core, false, false);
    };
    let state = load_state(&core.paths.state_file);
    snap.task_suggestions = suggest_tasks(&snap.providers, &state.tasks, now_unix_sec());
    snap.tasks = state.tasks;
    if let Ok(mut guard) = core.snapshot.lock() {
        *guard = Some(snap.clone());
    }
    let _ = app.emit("snapshot", &snap);
    snap
}

pub fn start_background_loop(app: AppHandle, core: Arc<Core>) {
    std::thread::spawn(move || {
        let mut last_live_mtime = fs::metadata(&core.paths.claude_live_file)
            .and_then(|m| m.modified())
            .ok();

        // Startup: fetch everything immediately so the first screen is already exact.
        refresh(&app, &core, true, true);
        let mut last_poll = Instant::now();

        loop {
            std::thread::sleep(Duration::from_secs(1));

            let current_mtime = fs::metadata(&core.paths.claude_live_file)
                .and_then(|m| m.modified())
                .ok();
            if current_mtime != last_live_mtime {
                last_live_mtime = current_mtime;
                std::thread::sleep(Duration::from_millis(350));
                refresh(&app, &core, true, false);
                last_poll = Instant::now();
            } else if last_poll.elapsed() >= Duration::from_millis(POLL_INTERVAL_MS) {
                refresh(&app, &core, true, false);
                last_poll = Instant::now();
            }
        }
    });
}
