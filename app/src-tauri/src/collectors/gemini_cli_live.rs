//! Gemini CLI quota directly from Google Cloud Code Assist's internal quota endpoint.
//!
//! Reads the existing OAuth access token from `~/.gemini/oauth_creds.json` (never writes
//! back or modifies the file), discovers the bound project via `loadCodeAssist`, and
//! queries `v1internal:retrieveUserQuota`.

use crate::collectors::live::{self, LiveCache, LiveWindow};
use crate::model::parse_num;
use chrono::DateTime;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::Duration;

const LOAD_CODE_ASSIST_URL: &str =
    "https://cloudcode-pa.googleapis.com/v1internal:loadCodeAssist";
const RETRIEVE_QUOTA_URL: &str =
    "https://cloudcode-pa.googleapis.com/v1internal:retrieveUserQuota";
const USER_AGENT: &str = "Burnrate/0.1 (gemini-cli)";

struct GeminiCreds {
    access_token: String,
    expires_at_sec: Option<i64>,
}

fn read_creds(creds_file: &Path) -> Option<GeminiCreds> {
    let raw = fs::read_to_string(creds_file).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let access_token = v
        .get("access_token")
        .and_then(|t| t.as_str())
        .filter(|t| !t.is_empty())?
        .to_string();
    let expires_at_sec = v
        .get("expiry_date")
        .and_then(parse_num)
        .map(|ms| if ms > 10_000_000_000.0 { (ms / 1000.0) as i64 } else { ms as i64 });
    Some(GeminiCreds {
        access_token,
        expires_at_sec,
    })
}

fn parse_iso(val: Option<&Value>) -> Option<i64> {
    DateTime::parse_from_rfc3339(val?.as_str()?)
        .ok()
        .map(|dt| dt.timestamp())
}

/// Parses `v1internal:retrieveUserQuota` JSON into a `LiveCache`.
///
/// The endpoint returns `buckets: [{ remainingFraction, resetTime, modelId, tokenType }]`.
/// We pick the tightest bucket (highest `used_pct`, breaking ties by earliest reset) so
/// the user always sees their most constrained Gemini CLI pool first.
pub fn parse_quota(data: &Value) -> Option<LiveCache> {
    let buckets = data.get("buckets").and_then(|b| b.as_array())?;
    if buckets.is_empty() {
        return None;
    }

    let mut best: Option<(f64, Option<i64>, Option<String>)> = None;

    for b in buckets {
        let Some(remaining) = b.get("remainingFraction").and_then(parse_num) else {
            continue;
        };
        let used_pct = ((1.0 - remaining) * 100.0).clamp(0.0, 100.0);
        let resets_at = parse_iso(b.get("resetTime"));
        let model_id = b
            .get("modelId")
            .and_then(|m| m.as_str())
            .filter(|m| !m.is_empty())
            .map(|m| m.to_string());

        let replace = match &best {
            None => true,
            Some((best_used, best_reset, _)) => {
                used_pct > *best_used + 0.01
                    || ((used_pct - *best_used).abs() <= 0.01
                        && match (resets_at, *best_reset) {
                            (Some(a), Some(b)) => a < b,
                            (Some(_), None) => true,
                            _ => false,
                        })
            }
        };
        if replace {
            best = Some((used_pct, resets_at, model_id));
        }
    }

    let (used_pct, resets_at, model_id) = best?;
    Some(LiveCache {
        plan: model_id,
        five_hour: Some(LiveWindow {
            used_pct,
            resets_at,
        }),
        seven_day: None,
        ..Default::default()
    })
}

fn fetch_project_id(agent: &ureq::Agent, access_token: &str) -> Option<String> {
    let body = json!({
        "metadata": {
            "ideType": "IDE_UNSPECIFIED",
            "platform": "PLATFORM_UNSPECIFIED",
            "pluginType": "GEMINI"
        }
    });
    let resp = agent
        .post(LOAD_CODE_ASSIST_URL)
        .set("Authorization", &format!("Bearer {access_token}"))
        .set("Content-Type", "application/json")
        .set("User-Agent", USER_AGENT)
        .send_json(body)
        .ok()?;
    let val: Value = resp.into_json().ok()?;
    val.get("cloudaicompanionProject")
        .and_then(|p| p.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

pub fn sync_gemini_cli_usage(creds_file: &Path, cache_file: &Path) {
    let now = live::now_sec();
    if live::in_backoff(cache_file, now) {
        return;
    }

    let Some(creds) = read_creds(creds_file) else {
        live::write_failure(cache_file, 0, "Gemini CLI oturumu bulunamadı", None);
        return;
    };

    if creds.expires_at_sec.is_some_and(|exp| exp <= now + 30) {
        live::write_failure(
            cache_file,
            401,
            "Gemini CLI oturumu süresi dolmuş (gemini çalıştırın)",
            Some(now + 300),
        );
        return;
    }

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(12))
        .build();

    let project_id = fetch_project_id(&agent, &creds.access_token);
    let req_body = match project_id {
        Some(ref pid) => json!({ "project": pid }),
        None => json!({}),
    };

    let result = agent
        .post(RETRIEVE_QUOTA_URL)
        .set("Authorization", &format!("Bearer {}", creds.access_token))
        .set("Content-Type", "application/json")
        .set("User-Agent", USER_AGENT)
        .send_json(req_body);

    match result {
        Ok(resp) => match resp.into_json::<Value>() {
            Ok(data) => match parse_quota(&data) {
                Some(cache) => live::write_success(cache_file, cache),
                None => live::write_failure(
                    cache_file,
                    200,
                    "Gemini CLI kota yanıtı boş",
                    Some(now + 300),
                ),
            },
            Err(_) => live::write_failure(cache_file, 200, "Gemini CLI yanıtı okunamadı", None),
        },
        Err(ureq::Error::Status(401 | 403, _)) => {
            live::write_failure(
                cache_file,
                401,
                "Gemini CLI yetki hatası (gemini ile yeniden giriş yapın)",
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
                "Gemini CLI kota servisi hız sınırında",
                Some(now + wait),
            );
        }
        Err(ureq::Error::Status(code, _)) => {
            live::write_failure(
                cache_file,
                code,
                &format!("Gemini CLI servisi hata döndürdü ({code})"),
                None,
            );
        }
        Err(ureq::Error::Transport(_)) => {
            live::write_failure(cache_file, 0, "Gemini CLI servisine ulaşılamadı", None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tightest_bucket_from_retrieve_user_quota() {
        let sample = json!({
            "buckets": [
                {
                    "modelId": "gemini-2.5-flash",
                    "remainingFraction": 0.92,
                    "resetTime": "2026-12-01T12:00:00Z",
                    "tokenType": "REQUESTS"
                },
                {
                    "modelId": "gemini-2.5-pro",
                    "remainingFraction": 0.35,
                    "resetTime": "2026-12-01T08:00:00Z",
                    "tokenType": "REQUESTS"
                }
            ]
        });

        let parsed = parse_quota(&sample).expect("should parse buckets");
        let w = parsed.five_hour.expect("primary window");
        assert!((w.used_pct - 65.0).abs() < 0.01);
        assert_eq!(parsed.plan.as_deref(), Some("gemini-2.5-pro"));
        assert!(w.resets_at.is_some());
    }

    #[test]
    fn returns_none_when_buckets_missing() {
        assert!(parse_quota(&json!({})).is_none());
        assert!(parse_quota(&json!({ "buckets": [] })).is_none());
    }
}
