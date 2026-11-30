//! GitHub Copilot monthly premium-request quota from `api.github.com/copilot_internal/user`.
//!
//! Reads the existing OAuth token from GitHub Copilot's local `apps.json` / `hosts.json`
//! without prompting for a new login.

use crate::collectors::live::{self, LiveCache, LiveWindow};
use crate::model::parse_num;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const COPILOT_USER_URL: &str = "https://api.github.com/copilot_internal/user";
const USER_AGENT: &str = "Burnrate/0.1";

fn read_oauth_token_from_file(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let obj = val.as_object()?;
    for entry in obj.values() {
        if let Some(tok) = entry
            .get("oauth_token")
            .and_then(|t| t.as_str())
            .filter(|t| !t.is_empty())
        {
            return Some(tok.to_string());
        }
    }
    None
}

fn find_oauth_token(candidates: &[PathBuf]) -> Option<String> {
    candidates
        .iter()
        .find_map(|p| read_oauth_token_from_file(p))
}

fn parse_reset_date(val: Option<&Value>) -> Option<i64> {
    let s = val?.as_str()?.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.timestamp());
    }
    if let Ok(date) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        let dt = date.and_hms_opt(0, 0, 0)?;
        return Some(Utc.from_utc_datetime(&dt).timestamp());
    }
    None
}

fn parse_snapshot_used_pct(snap: &Value) -> Option<f64> {
    if snap.get("unlimited").and_then(|u| u.as_bool()) == Some(true) {
        return Some(0.0);
    }
    if let Some(rem_pct) = snap.get("percent_remaining").and_then(parse_num) {
        return Some((100.0 - rem_pct).clamp(0.0, 100.0));
    }
    let entitlement = snap.get("entitlement").and_then(parse_num)?;
    let remaining = snap.get("remaining").and_then(parse_num)?;
    if entitlement <= 0.0 {
        return None;
    }
    Some((((entitlement - remaining) / entitlement) * 100.0).clamp(0.0, 100.0))
}

/// Parses `GET /copilot_internal/user` JSON into a `LiveCache`.
///
/// Uses `quota_snapshots.premium_interactions` as the primary monthly window (falling back
/// to `chat` or `completions` on legacy plans).
pub fn parse_copilot_user(data: &Value) -> Option<LiveCache> {
    let snapshots = data.get("quota_snapshots")?.as_object()?;
    let primary_snap = snapshots
        .get("premium_interactions")
        .or_else(|| snapshots.get("chat"))
        .or_else(|| snapshots.get("completions"))?;

    let used_pct = parse_snapshot_used_pct(primary_snap)?;
    let resets_at = parse_reset_date(data.get("quota_reset_date_utc"))
        .or_else(|| parse_reset_date(data.get("quota_reset_date")));
    let plan = data
        .get("copilot_plan")
        .and_then(|p| p.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| format!("Copilot {s}"));

    Some(LiveCache {
        plan,
        five_hour: Some(LiveWindow {
            used_pct,
            resets_at,
        }),
        seven_day: None,
        ..Default::default()
    })
}

pub fn sync_copilot_usage(apps_files: &[PathBuf], cache_file: &Path) {
    let now = live::now_sec();
    if live::in_backoff(cache_file, now) {
        return;
    }

    let Some(token) = find_oauth_token(apps_files) else {
        live::write_failure(cache_file, 0, "GitHub Copilot oturumu bulunamadı", None);
        return;
    };

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .build();

    let result = agent
        .get(COPILOT_USER_URL)
        .set("Authorization", &format!("token {token}"))
        .set("Accept", "application/json")
        .set("User-Agent", USER_AGENT)
        .set("Editor-Version", "vscode/1.99.0")
        .call();

    match result {
        Ok(resp) => match resp.into_json::<Value>() {
            Ok(data) => match parse_copilot_user(&data) {
                Some(cache) => live::write_success(cache_file, cache),
                None => live::write_failure(
                    cache_file,
                    200,
                    "GitHub Copilot kota bilgisi yanıt içinde yok",
                    Some(now + 300),
                ),
            },
            Err(_) => live::write_failure(cache_file, 200, "GitHub Copilot yanıtı okunamadı", None),
        },
        Err(ureq::Error::Status(401 | 403, _)) => {
            live::write_failure(
                cache_file,
                401,
                "GitHub Copilot oturumu geçersiz veya süresi dolmuş",
                Some(now + 300),
            );
        }
        Err(ureq::Error::Status(429, resp)) => {
            let wait = resp
                .header("retry-after")
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(300)
                .clamp(60, 1800);
            live::write_failure(
                cache_file,
                429,
                "GitHub Copilot kota servisi hız sınırında",
                Some(now + wait),
            );
        }
        Err(ureq::Error::Status(code, _)) => {
            live::write_failure(
                cache_file,
                code,
                &format!("GitHub Copilot servisi hata döndürdü ({code})"),
                None,
            );
        }
        Err(ureq::Error::Transport(_)) => {
            live::write_failure(cache_file, 0, "GitHub Copilot servisine ulaşılamadı", None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_premium_interactions_percent_remaining() {
        let sample = json!({
            "copilot_plan": "pro",
            "quota_reset_date_utc": "2027-01-01T00:00:00Z",
            "quota_snapshots": {
                "premium_interactions": {
                    "entitlement": 300,
                    "remaining": 180,
                    "percent_remaining": 60.0,
                    "unlimited": false
                }
            }
        });

        let parsed = parse_copilot_user(&sample).expect("should parse copilot user");
        let w = parsed.five_hour.expect("monthly window");
        assert!((w.used_pct - 40.0).abs() < 0.01);
        assert_eq!(parsed.plan.as_deref(), Some("Copilot pro"));
        assert!(w.resets_at.is_some());
    }

    #[test]
    fn parses_date_only_reset_and_entitlement_fallback() {
        let sample = json!({
            "copilot_plan": "individual",
            "quota_reset_date": "2027-02-01",
            "quota_snapshots": {
                "premium_interactions": {
                    "entitlement": 50,
                    "remaining": 10,
                    "unlimited": false
                }
            }
        });

        let parsed = parse_copilot_user(&sample).expect("should parse fallback");
        let w = parsed.five_hour.expect("monthly window");
        assert!((w.used_pct - 80.0).abs() < 0.01);
        assert!(w.resets_at.is_some());
    }

    #[test]
    fn handles_unlimited_snapshot() {
        let sample = json!({
            "copilot_plan": "enterprise",
            "quota_snapshots": {
                "premium_interactions": {
                    "unlimited": true
                }
            }
        });
        let parsed = parse_copilot_user(&sample).expect("unlimited");
        assert_eq!(parsed.five_hour.unwrap().used_pct, 0.0);
    }
}
