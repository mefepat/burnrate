//! Codex quota from ChatGPT's `wham/usage` endpoint (the same one the Codex CLI uses),
//! authenticated with the ChatGPT login Codex keeps in `~/.codex/auth.json`.
//! Read-only: tokens are never refreshed or written here; Codex refreshes them itself.

use crate::collectors::live::{self, LiveCache, LiveWindow};
use crate::model::{parse_i64, parse_num, ResetCredits};
use chrono::DateTime;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::Duration;

const USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
const RESET_CREDITS_URL: &str = "https://chatgpt.com/backend-api/wham/rate-limit-reset-credits";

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

fn parse_ts(v: Option<&Value>) -> Option<i64> {
    let v = v?;
    if let Some(s) = v.as_str() {
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Some(dt.timestamp());
        }
    }
    parse_i64(v).filter(|&t| t > 0)
}

/// Parses ChatGPT's `wham/rate-limit-reset-credits` payload (read-only).
/// Handles both camelCase (`rateLimitResetCredits.availableCount`) and snake_case variants.
pub fn parse_reset_credits(data: &Value, now: i64) -> Option<ResetCredits> {
    let container = data
        .get("rateLimitResetCredits")
        .or_else(|| data.get("rate_limit_reset_credits"))
        .unwrap_or(data);
    if !container.is_object() {
        return None;
    }

    let credits_arr = container.get("credits").and_then(|c| c.as_array());
    let explicit_count = container
        .get("availableCount")
        .or_else(|| container.get("available_count"))
        .and_then(parse_i64)
        .map(|n| n.max(0) as u32);

    if credits_arr.is_none() && explicit_count.is_none() {
        return None;
    }

    let mut available_from_list: u32 = 0;
    let mut earliest_expires_at: Option<i64> = None;

    if let Some(items) = credits_arr {
        for item in items {
            let status = item
                .get("status")
                .and_then(|s| s.as_str())
                .unwrap_or("available");
            if !status.eq_ignore_ascii_case("available") {
                continue;
            }
            let exp = parse_ts(
                item.get("expiry_time")
                    .or_else(|| item.get("expiryTime"))
                    .or_else(|| item.get("expires_at"))
                    .or_else(|| item.get("expiresAt")),
            );
            if exp.is_some_and(|e| e <= now) {
                continue;
            }
            available_from_list = available_from_list.saturating_add(1);
            if let Some(e) = exp {
                earliest_expires_at = Some(match earliest_expires_at {
                    Some(cur) => cur.min(e),
                    None => e,
                });
            }
        }
    }

    let available = if credits_arr.is_some() {
        available_from_list
    } else {
        explicit_count.unwrap_or(0)
    };

    Some(ResetCredits {
        available,
        earliest_expires_at,
        source: "auto".to_string(),
    })
}

/// Best-effort read-only check for Codex banked reset credits.
/// Never fails or blocks the primary usage sync if the internal endpoint changes or rejects.
fn fetch_reset_credits(auth: &CodexAuth, now: i64) -> Option<ResetCredits> {
    let mut req = ureq::get(RESET_CREDITS_URL)
        .set("Authorization", &format!("Bearer {}", auth.access_token))
        .set("User-Agent", "codex_cli_rs")
        .set("OpenAI-Beta", "codex-1")
        .set("originator", "Codex Desktop")
        .timeout(Duration::from_secs(5));
    if let Some(id) = &auth.account_id {
        req = req.set("ChatGPT-Account-Id", id);
    }
    let resp = req.call().ok()?;
    let data = resp.into_json::<Value>().ok()?;
    parse_reset_credits(&data, now)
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
            Ok(data) => {
                let ts = live::now_sec();
                let mut parsed = parse_usage(&data, ts);
                parsed.reset_credits = fetch_reset_credits(&auth, ts);
                live::write_success(cache_file, parsed);
            }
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

    #[test]
    fn parses_banked_reset_credits_and_filters_expired_or_consumed() {
        let now = 1_796_000_000;
        let data = json!({
            "rateLimitResetCredits": {
                "availableCount": 3,
                "credits": [
                    { "id": "c1", "status": "available", "expiry_time": "2026-12-05T12:00:00Z" },
                    { "id": "c2", "status": "available", "expiry_time": "2026-12-02T12:00:00Z" },
                    { "id": "c3", "status": "consumed", "expiry_time": "2026-12-10T12:00:00Z" },
                    { "id": "c4", "status": "available", "expiry_time": "2020-01-01T00:00:00Z" }
                ]
            }
        });
        let rc = parse_reset_credits(&data, now).expect("should parse");
        assert_eq!(rc.available, 2);
        assert_eq!(rc.source, "auto");
        assert_eq!(
            rc.earliest_expires_at,
            Some(DateTime::parse_from_rfc3339("2026-12-02T12:00:00Z").unwrap().timestamp())
        );
    }
}
