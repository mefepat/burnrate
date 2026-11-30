//! Codex quota from ChatGPT's `wham/usage` endpoint (the same one the Codex CLI uses),
//! authenticated with the ChatGPT login Codex keeps in `~/.codex/auth.json`.
//! Read-only: tokens are never refreshed or written here; Codex refreshes them itself.

use crate::collectors::live::{self, LiveCache, LiveWindow};
use crate::model::{parse_i64, parse_num};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::Duration;

const USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";

struct CodexAuth {
    access_token: String,
    account_id: Option<String>,
}

fn read_auth(auth_file: &Path) -> Option<CodexAuth> {
    let raw = fs::read_to_string(auth_file).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let tokens = v.get("tokens")?;
    Some(CodexAuth {
        access_token: tokens
            .get("access_token")
            .and_then(|t| t.as_str())
            .filter(|t| !t.is_empty())?
            .to_string(),
        account_id: tokens
            .get("account_id")
            .and_then(|t| t.as_str())
            .filter(|t| !t.is_empty())
            .map(|s| s.to_string()),
    })
}

fn parse_window(w: Option<&Value>, now: i64) -> Option<LiveWindow> {
    let w = w.filter(|w| w.is_object())?;
    let used = w.get("used_percent").and_then(parse_num)?;
    let resets_at = w
        .get("reset_at")
        .and_then(parse_i64)
        .filter(|&r| r > 0)
        .or_else(|| {
            w.get("reset_after_seconds")
                .and_then(parse_i64)
                .map(|s| now + s)
        });
    Some(LiveWindow {
        used_pct: used,
        resets_at,
    })
}

pub fn parse_usage(data: &Value, now: i64) -> LiveCache {
    let rl = data.get("rate_limit");
    LiveCache {
        plan: data
            .get("plan_type")
            .and_then(|p| p.as_str())
            .map(|s| s.to_string()),
        five_hour: parse_window(rl.and_then(|r| r.get("primary_window")), now),
        seven_day: parse_window(rl.and_then(|r| r.get("secondary_window")), now),
        ..Default::default()
    }
}

pub fn sync_codex_usage(auth_file: &Path, cache_file: &Path) {
    let now = live::now_sec();
    if live::in_backoff(cache_file, now) {
        return;
    }
    let Some(auth) = read_auth(auth_file) else {
        live::write_failure(cache_file, 0, "Codex ChatGPT girişi yok", None);
        return;
    };

    let mut req = ureq::get(USAGE_URL)
        .set("Authorization", &format!("Bearer {}", auth.access_token))
        .set("User-Agent", "codex_cli_rs")
        .timeout(Duration::from_secs(8));
    if let Some(id) = &auth.account_id {
        req = req.set("ChatGPT-Account-Id", id);
    }

    match req.call() {
        Ok(r) => match r.into_json::<Value>() {
            Ok(data) => live::write_success(cache_file, parse_usage(&data, live::now_sec())),
            Err(_) => live::write_failure(cache_file, 0, "Codex yanıtı okunamadı", None),
        },
        Err(ureq::Error::Status(401 | 403, _)) => live::write_failure(
            cache_file,
            401,
            "Codex oturumu eski · codex'i bir kez aç",
            Some(now + 600),
        ),
        Err(ureq::Error::Status(429, r)) => {
            let wait = r
                .header("retry-after")
                .and_then(|h| h.trim().parse::<i64>().ok())
                .unwrap_or(300)
                .clamp(60, 1800);
            live::write_failure(
                cache_file,
                429,
                "Codex sınırı · biraz sonra",
                Some(now + wait),
            );
        }
        Err(ureq::Error::Status(code, _)) => {
            live::write_failure(cache_file, code, &format!("Codex HTTP {code}"), None)
        }
        Err(_) => live::write_failure(cache_file, 0, "Ağ hatası", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_wham_usage() {
        let data = json!({
            "plan_type": "plus",
            "rate_limit": {
                "primary_window": { "used_percent": 7, "limit_window_seconds": 18000, "reset_after_seconds": 9000, "reset_at": 1796061746 },
                "secondary_window": { "used_percent": 14, "limit_window_seconds": 604800, "reset_at": 1796561401 }
            }
        });
        let c = parse_usage(&data, 1_796_000_000);
        assert_eq!(c.plan.as_deref(), Some("plus"));
        assert_eq!(
            c.five_hour,
            Some(LiveWindow {
                used_pct: 7.0,
                resets_at: Some(1796061746)
            })
        );
        assert_eq!(c.seven_day.unwrap().used_pct, 14.0);
    }
}
