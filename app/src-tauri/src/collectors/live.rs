//! Shared plumbing for "live" quota sources (Claude OAuth usage, Codex wham/usage,
//! Antigravity local language server). Each source writes a small JSON cache so the
//! last good reading survives failures, restarts and rate limits; collectors only read
//! these caches and never estimate percentages.

use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
use crate::model::{RawProvider, RawWindow, ResetCredits};
use crate::store::atomic_write_json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveWindow {
    pub used_pct: f64,
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveGroup {
    pub name: String,
    pub five_hour: Option<LiveWindow>,
    pub seven_day: Option<LiveWindow>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveCache {
    /// Last time a request succeeded (the windows below are from then).
    pub ok_at: Option<i64>,
    /// Last time any attempt was made.
    pub checked_at: Option<i64>,
    /// HTTP status (or 0 for "source not reachable") of the last attempt.
    pub status: Option<u16>,
    /// Short, user-facing reason of the last failure (None after a success).
    pub error: Option<String>,
    /// Do not contact the source again before this time (429 Retry-After etc).
    pub retry_after_until: Option<i64>,
    pub plan: Option<String>,
    pub five_hour: Option<LiveWindow>,
    pub seven_day: Option<LiveWindow>,
    pub groups: Vec<LiveGroup>,
    pub reset_credits: Option<ResetCredits>,
}

pub fn now_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn read_cache(path: &Path) -> Option<LiveCache> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn write_success(path: &Path, mut fresh: LiveCache) {
    let ts = now_sec();
    fresh.ok_at = Some(ts);
    fresh.checked_at = Some(ts);
    fresh.status = Some(200);
    fresh.error = None;
    fresh.retry_after_until = None;
    let _ = atomic_write_json(path, &fresh);
}

/// Records a failed attempt while keeping the last good windows.
pub fn write_failure(path: &Path, status: u16, error: &str, retry_after_until: Option<i64>) {
    let mut cache = read_cache(path).unwrap_or_default();
    cache.checked_at = Some(now_sec());
    cache.status = Some(status);
    cache.error = Some(error.to_string());
    cache.retry_after_until = retry_after_until;
    let _ = atomic_write_json(path, &cache);
}

pub fn in_backoff(path: &Path, now: i64) -> bool {
    read_cache(path)
        .and_then(|c| c.retry_after_until)
        .is_some_and(|until| now < until)
}

/// Like `in_backoff`, but allows manual refreshes (`force = true`) and freshly updated
/// credential files to bypass non-429 (auth) backoffs so a new login takes effect immediately.
pub fn should_skip_for_backoff(
    cache_file: &Path,
    creds_file: Option<&Path>,
    now: i64,
    force: bool,
) -> bool {
    let Some(cache) = read_cache(cache_file) else {
        return false;
    };
    let Some(until) = cache.retry_after_until else {
        return false;
    };
    if now >= until {
        return false;
    }
    if cache.status == Some(429) {
        return true;
    }
    if force {
        return false;
    }
    if let (Some(cf), Some(checked_at)) = (creds_file, cache.checked_at) {
        let mtime = fs::metadata(cf)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64);
        if mtime.is_some_and(|m| m > checked_at) {
            return false;
        }
    }
    true
}

/// Converts a reported window into the analyzer's RawWindow.
///
/// * reset time in the past → wait for the service to confirm the next window.
/// * 0% used and the reset is a full window away → the window has not started yet
///   (Codex/Antigravity report a rolling "would reset at" even when idle).
pub fn to_raw_window(w: Option<&LiveWindow>, duration_sec: i64, now: i64) -> RawWindow {
    let Some(w) = w else {
        return RawWindow::simple(None, None, duration_sec, "unknown");
    };
    let expired = w.resets_at.is_some_and(|r| r <= now);
    if expired {
        let mut pending = RawWindow::simple(None, None, duration_sec, "awaiting_data");
        pending.last_resets_at = w.resets_at;
        return pending;
    }
    let not_started =
        w.used_pct <= 0.0 && w.resets_at.is_some_and(|r| r - now >= duration_sec - 120);
    if not_started {
        return RawWindow {
            used_pct: Some(0.0),
            resets_at: None,
            last_resets_at: None,
            duration_sec,
            state: "idle_reset".to_string(),
            tokens_used: None,
            msgs_used: None,
            is_learned: None,
        };
    }
    RawWindow {
        used_pct: Some(w.used_pct.clamp(0.0, 100.0)),
        resets_at: w.resets_at,
        last_resets_at: w.resets_at,
        duration_sec,
        state: "active".to_string(),
        tokens_used: None,
        msgs_used: None,
        is_learned: None,
    }
}

/// A reading is considered stale (shown as "son bilinen değer") after this long.
pub const STALE_AFTER_SEC: i64 = 15 * 60;

/// One reading picked by a collector, ready to become a RawProvider.
pub struct Reading<'a> {
    pub source_label: &'a str,
    pub updated_at: Option<i64>,
    pub five_hour: Option<&'a LiveWindow>,
    pub seven_day: Option<&'a LiveWindow>,
}

pub fn build_provider(
    id: &str,
    name: &str,
    reading: Option<Reading>,
    error: Option<String>,
    model: Option<String>,
    meta: Map<String, Value>,
    now: i64,
) -> RawProvider {
    build_provider_with_durations(
        id,
        name,
        reading,
        error,
        model,
        meta,
        now,
        FIVE_HOUR_SEC,
        SEVEN_DAY_SEC,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_provider_with_durations(
    id: &str,
    name: &str,
    reading: Option<Reading>,
    error: Option<String>,
    model: Option<String>,
    mut meta: Map<String, Value>,
    now: i64,
    primary_duration_sec: i64,
    secondary_duration_sec: i64,
) -> RawProvider {
    if let Some(err) = &error {
        meta.insert("syncHint".to_string(), json!(err));
    }
    let Some(r) = reading.filter(|r| r.updated_at.is_some()) else {
        return RawProvider {
            id: id.to_string(),
            name: name.to_string(),
            source_type: "awaiting".to_string(),
            source_label: "VERİ YOK".to_string(),
            updated_at: None,
            stale_sec: None,
            is_stale: true,
            model,
            five_hour: RawWindow::simple(None, None, primary_duration_sec, "awaiting_data"),
            seven_day: RawWindow::simple(None, None, secondary_duration_sec, "awaiting_data"),
            reset_credits: None,
            meta,
        };
    };
    let stale_sec = r.updated_at.map(|u| (now - u).max(0));
    let is_stale = error.is_some() || stale_sec.is_none_or(|s| s > STALE_AFTER_SEC);
    RawProvider {
        id: id.to_string(),
        name: name.to_string(),
        source_type: "live".to_string(),
        source_label: if is_stale {
            "SON DEĞER"
        } else {
            r.source_label
        }
        .to_string(),
        updated_at: r.updated_at,
        stale_sec,
        is_stale,
        model,
        five_hour: to_raw_window(r.five_hour, primary_duration_sec, now),
        seven_day: to_raw_window(r.seven_day, secondary_duration_sec, now),
        reset_credits: None,
        meta,
    }
}

/// The last failure of a cache, if the latest attempt failed.
pub fn last_error(cache: Option<&LiveCache>) -> Option<String> {
    cache.and_then(|c| c.error.clone())
}

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

/// Runs a short helper command without flashing a console window. Returns stdout on
/// exit code 0, None on failure or timeout (the child is killed on timeout).
pub fn run_hidden(program: &Path, args: &[&str], timeout: Duration) -> Option<String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_console(&mut cmd);
    let mut child = cmd.spawn().ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = child.wait_with_output().ok()?;
                return status
                    .success()
                    .then(|| String::from_utf8_lossy(&out.stdout).to_string());
            }
            Ok(None) if started.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expired_window_waits_for_a_confirmed_reading() {
        let w = LiveWindow {
            used_pct: 40.0,
            resets_at: Some(1_000),
        };
        let raw = to_raw_window(Some(&w), 18_000, 2_000);
        assert_eq!(raw.state, "awaiting_data");
        assert_eq!(raw.used_pct, None);
        assert_eq!(raw.last_resets_at, Some(1_000));
    }

    #[test]
    fn failed_sync_marks_even_a_recent_reading_stale() {
        let now = 100_000;
        let window = LiveWindow { used_pct: 25.0, resets_at: Some(now + 1_800) };
        let provider = build_provider(
            "claude", "Claude", Some(Reading {
                source_label: "CANLI", updated_at: Some(now - 30),
                five_hour: Some(&window), seven_day: None,
            }), Some("Oturum sona erdi".to_string()), None, Map::new(), now,
        );
        assert!(provider.is_stale);
        assert_eq!(provider.source_label, "SON DEĞER");
        assert_eq!(provider.five_hour.used_pct, Some(25.0));
    }

    #[test]
    fn failed_requests_preserve_quota_and_success_clears_backoff() {
        let path = std::env::temp_dir().join(format!(
            "burnrate-live-{}-{}.json", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let fresh = || LiveCache {
            five_hour: Some(LiveWindow { used_pct: 42.0, resets_at: Some(now_sec() + 3_600) }),
            ..Default::default()
        };
        write_success(&path, fresh());
        for status in [401, 0, 429] {
            let until = now_sec() + 600;
            write_failure(&path, status, "request failed", Some(until));
            let cache = read_cache(&path).unwrap();
            assert_eq!(cache.five_hour.unwrap().used_pct, 42.0);
            assert_eq!(cache.status, Some(status));
            assert!(in_backoff(&path, until - 1));
            assert!(!in_backoff(&path, until));
        }
        write_success(&path, fresh());
        let cache = read_cache(&path).unwrap();
        assert!(cache.error.is_none());
        assert!(cache.retry_after_until.is_none());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn untouched_rolling_window_is_idle() {
        let now = 100_000;
        let w = LiveWindow {
            used_pct: 0.0,
            resets_at: Some(now + 17_950),
        };
        assert_eq!(to_raw_window(Some(&w), 18_000, now).state, "idle_reset");
    }

    #[test]
    fn running_window_is_active() {
        let now = 100_000;
        let w = LiveWindow {
            used_pct: 53.0,
            resets_at: Some(now + 3_600),
        };
        let raw = to_raw_window(Some(&w), 18_000, now);
        assert_eq!(raw.state, "active");
        assert_eq!(raw.used_pct, Some(53.0));
        assert_eq!(raw.resets_at, Some(now + 3_600));
    }

    #[test]
    fn manual_refresh_bypasses_auth_backoff_but_respects_429() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let cache = std::env::temp_dir().join(format!("burnrate-backoff-{nanos}.json"));
        let now = now_sec();
        write_failure(&cache, 401, "auth expired", Some(now + 600));
        assert!(should_skip_for_backoff(&cache, None, now + 10, false));
        assert!(!should_skip_for_backoff(&cache, None, now + 10, true));

        write_failure(&cache, 429, "rate limited", Some(now + 600));
        assert!(should_skip_for_backoff(&cache, None, now + 10, true));
        let _ = fs::remove_file(cache);
    }
}
