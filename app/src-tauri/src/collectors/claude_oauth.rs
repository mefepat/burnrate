//! Claude subscription quota straight from Anthropic's OAuth usage endpoint.
//!
//! The access token in `~/.claude/.credentials.json` expires every few hours and Claude
//! Code only refreshes it while it runs. We never refresh it ourselves: refresh tokens
//! rotate, so doing it outside Claude Code would log Claude Code out. Instead we run
//! `claude auth status`, which makes Claude Code refresh and rewrite the file itself
//! without sending any prompt (no quota is used).

use crate::collectors::live::{self, LiveCache, LiveWindow};
use crate::model::parse_num;
use chrono::DateTime;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const USER_AGENT: &str = "claude-code/2.1.332";
/// Minimum gap between `claude auth status` runs, so a broken CLI is not spawned every poll.
const CLI_REFRESH_GAP: Duration = Duration::from_secs(10 * 60);

static LAST_CLI_REFRESH: Mutex<Option<Instant>> = Mutex::new(None);

struct Creds {
    access_token: String,
    expires_at: Option<i64>,
    plan: Option<String>,
}

fn read_creds(creds_file: &Path) -> Option<Creds> {
    let raw = fs::read_to_string(creds_file).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let oauth = v.get("claudeAiOauth")?;
    let access_token = oauth
        .get("accessToken")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty())?
        .to_string();
    Some(Creds {
        access_token,
        expires_at: oauth
            .get("expiresAt")
            .and_then(parse_num)
            .map(|ms| (ms / 1000.0) as i64),
        plan: oauth
            .get("subscriptionType")
            .and_then(|s| s.as_str())
            .map(|s| s.to_string()),
    })
}

fn find_claude_cli() -> Option<PathBuf> {
    let home = dirs::home_dir();
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(h) = &home {
        candidates.push(h.join(".local").join("bin").join("claude.exe"));
        candidates.push(h.join(".local").join("bin").join("claude"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join("claude.exe"));
            candidates.push(dir.join("claude.cmd"));
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        candidates.push(PathBuf::from(appdata).join("npm").join("claude.cmd"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Asks Claude Code to refresh its own OAuth token. Returns true if it ran.
fn cli_refresh() -> bool {
    {
        let Ok(mut last) = LAST_CLI_REFRESH.lock() else {
            return false;
        };
        if last.is_some_and(|t| t.elapsed() < CLI_REFRESH_GAP) {
            return false;
        }
        *last = Some(Instant::now());
    }
    let Some(cli) = find_claude_cli() else {
        return false;
    };
    let is_cmd = cli
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("cmd"));
    let timeout = Duration::from_secs(45);
    if is_cmd {
        let cli_str = cli.to_string_lossy().to_string();
        live::run_hidden(
            Path::new("cmd"),
            &["/C", &cli_str, "auth", "status"],
            timeout,
        )
        .is_some()
    } else {
        live::run_hidden(&cli, &["auth", "status"], timeout).is_some()
    }
}

fn parse_iso(val: Option<&Value>) -> Option<i64> {
    DateTime::parse_from_rfc3339(val?.as_str()?)
        .ok()
        .map(|dt| dt.timestamp())
}

fn parse_window(v: Option<&Value>) -> Option<LiveWindow> {
    let w = v.filter(|w| w.is_object())?;
    let used = w.get("utilization").and_then(parse_num)?;
    Some(LiveWindow {
        used_pct: used,
        resets_at: parse_iso(w.get("resets_at")),
    })
}

pub fn parse_usage(data: &Value, plan: Option<String>) -> LiveCache {
    LiveCache {
        plan,
        five_hour: parse_window(data.get("five_hour")),
        seven_day: parse_window(data.get("seven_day"))
            .or_else(|| parse_window(data.get("seven_day_oauth_apps"))),
        ..Default::default()
    }
}

enum Fetch {
    Ok(Value),
    Status(u16, Option<u64>),
    Network,
}

fn fetch(token: &str) -> Fetch {
    let resp = ureq::get(USAGE_URL)
        .set("Authorization", &format!("Bearer {token}"))
        .set("anthropic-beta", "oauth-2025-04-20")
        .set("User-Agent", USER_AGENT)
        .timeout(Duration::from_secs(8))
        .call();
    match resp {
        Ok(r) => match r.into_json::<Value>() {
            Ok(v) => Fetch::Ok(v),
            Err(_) => Fetch::Network,
        },
        Err(ureq::Error::Status(code, r)) => Fetch::Status(
            code,
            r.header("retry-after")
                .and_then(|h| h.trim().parse::<u64>().ok()),
        ),
        Err(_) => Fetch::Network,
    }
}

pub fn sync_claude_usage(creds_file: &Path, cache_file: &Path) {
    let now = live::now_sec();
    if live::in_backoff(cache_file, now) {
        return;
    }

    let Some(mut creds) = read_creds(creds_file) else {
        live::write_failure(
            cache_file,
            0,
            "Claude girişi yok · claude ile giriş yap",
            None,
        );
        return;
    };

    let expiring = |c: &Creds| c.expires_at.is_some_and(|e| e <= now + 120);
    if expiring(&creds) {
        cli_refresh();
        match read_creds(creds_file) {
            Some(c) if !expiring(&c) => creds = c,
            _ => {
                live::write_failure(
                    cache_file,
                    401,
                    "Token yenilenemedi · claude'u bir kez aç",
                    Some(now + 600),
                );
                return;
            }
        }
    }

    let mut result = fetch(&creds.access_token);
    if let Fetch::Status(401, _) = result {
        // Token revoked early: let Claude Code refresh once and retry.
        if cli_refresh() {
            if let Some(c) = read_creds(creds_file) {
                if c.access_token != creds.access_token {
                    creds = c;
                    result = fetch(&creds.access_token);
                }
            }
        }
    }

    match result {
        Fetch::Ok(data) => live::write_success(cache_file, parse_usage(&data, creds.plan)),
        Fetch::Status(429, retry_after) => {
            let wait = retry_after
                .filter(|&s| s > 0)
                .unwrap_or(600)
                .clamp(60, 1800);
            live::write_failure(
                cache_file,
                429,
                &format!("Anthropic sınırı · {} dk sonra", wait.div_ceil(60)),
                Some(now + wait as i64),
            );
        }
        Fetch::Status(401, _) => live::write_failure(
            cache_file,
            401,
            "Oturum geçersiz · claude'da /login yap",
            Some(now + 600),
        ),
        Fetch::Status(code, _) => {
            live::write_failure(cache_file, code, &format!("Anthropic HTTP {code}"), None)
        }
        Fetch::Network => live::write_failure(cache_file, 0, "Ağ hatası", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_usage_payload() {
        let data = json!({
            "five_hour": { "utilization": 53, "resets_at": "2026-11-30T16:10:00.143776+00:00" },
            "seven_day": { "utilization": 35.0, "resets_at": "2026-12-03T04:00:00+00:00" },
            "seven_day_opus": null
        });
        let c = parse_usage(&data, Some("pro".into()));
        assert_eq!(c.five_hour.as_ref().unwrap().used_pct, 53.0);
        assert_eq!(c.five_hour.as_ref().unwrap().resets_at, Some(1_796_055_000));
        assert_eq!(c.seven_day.as_ref().unwrap().used_pct, 35.0);
        assert_eq!(c.plan.as_deref(), Some("pro"));
    }

    #[test]
    fn null_windows_are_none() {
        let c = parse_usage(&json!({ "five_hour": null, "seven_day": null }), None);
        assert!(c.five_hour.is_none() && c.seven_day.is_none());
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// cargo test cli_refresh_runs -- --ignored --nocapture
    #[test]
    #[ignore]
    fn cli_refresh_runs() {
        let cli = find_claude_cli();
        println!("claude cli: {cli:?}");
        assert!(cli.is_some());
        assert!(cli_refresh(), "claude auth status should exit 0");
    }
}
