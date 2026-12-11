use crate::collectors::live::{self, LiveWindow, Reading};
use crate::model::{parse_i64, parse_num, RawProvider};
use chrono::DateTime;
use serde_json::{json, Map, Value};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
struct RolloutFile {
    path: PathBuf,
    mtime_ms: u128,
}

#[derive(Debug, Clone)]
pub struct CodexRateLimitHit {
    pub timestamp: Option<String>,
    pub rate_limits: Value,
    pub total_tokens: Option<u64>,
}

fn walk_rollouts(dir: &Path, depth: usize, out: &mut Vec<RolloutFile>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            walk_rollouts(&path, depth + 1, out);
        } else if ft.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("rollout-") && name.ends_with(".jsonl") {
                    if let Ok(meta) = entry.metadata() {
                        if let Ok(mtime) = meta.modified() {
                            if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
                                out.push(RolloutFile {
                                    path,
                                    mtime_ms: dur.as_millis(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

fn find_recent_rollout_files(root_dir: &Path, limit: usize) -> Vec<RolloutFile> {
    if !root_dir.exists() {
        return Vec::new();
    }
    let mut results = Vec::new();
    walk_rollouts(root_dir, 0, &mut results);
    results.sort_by(|a, b| b.mtime_ms.cmp(&a.mtime_ms));
    results.truncate(limit);
    results
}

pub fn read_latest_codex_rate_limit_from_file(
    file_path: &Path,
    chunk_size: usize,
    max_bytes: usize,
) -> Option<CodexRateLimitHit> {
    let mut file = File::open(file_path).ok()?;
    let size = file.metadata().ok()?.len() as usize;
    if size == 0 {
        return None;
    }

    let mut position = size;
    let mut bytes_read_total = 0usize;
    let mut carry: Vec<u8> = Vec::new();

    while position > 0 && bytes_read_total < max_bytes {
        let read_size = chunk_size.min(position);
        position -= read_size;
        file.seek(SeekFrom::Start(position as u64)).ok()?;

        let mut buf = vec![0u8; read_size];
        file.read_exact(&mut buf).ok()?;
        bytes_read_total += read_size;

        let mut combined = buf;
        if !carry.is_empty() {
            combined.extend_from_slice(&carry);
        }

        let mut parts: Vec<&[u8]> = combined.split(|&b| b == b'\n').collect();
        let next_carry = if position > 0 && !parts.is_empty() {
            parts.remove(0).to_vec()
        } else {
            Vec::new()
        };

        for raw_line in parts.into_iter().rev() {
            let stripped = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
            let line = String::from_utf8_lossy(stripped);
            let trimmed = line.trim();
            if trimmed.is_empty() || !trimmed.contains("rate_limits") {
                continue;
            }
            if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
                let is_token_count = parsed.get("type").and_then(|v| v.as_str())
                    == Some("event_msg")
                    && parsed
                        .get("payload")
                        .and_then(|p| p.get("type"))
                        .and_then(|v| v.as_str())
                        == Some("token_count");
                if !is_token_count {
                    continue;
                }
                if let Some(rl) = parsed.get("payload").and_then(|p| p.get("rate_limits")) {
                    if !rl.is_null() {
                        let timestamp = parsed
                            .get("timestamp")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        let total_tokens = parsed
                            .get("payload")
                            .and_then(|p| p.get("info"))
                            .and_then(|i| i.get("total_token_usage"))
                            .and_then(|u| u.get("total_tokens"))
                            .and_then(parse_num)
                            .map(|n| n.max(0.0) as u64);
                        return Some(CodexRateLimitHit {
                            timestamp,
                            rate_limits: rl.clone(),
                            total_tokens,
                        });
                    }
                }
            }
        }

        carry = next_carry;
    }

    None
}

fn rollout_window(win: Option<&Value>) -> Option<LiveWindow> {
    let obj = win.and_then(|v| v.as_object())?;
    Some(LiveWindow {
        used_pct: obj.get("used_percent").and_then(parse_num)?,
        resets_at: obj.get("resets_at").and_then(parse_i64).filter(|&r| r > 0),
    })
}

struct RolloutReading {
    updated_at: i64,
    total_tokens: Option<u64>,
    plan: Option<String>,
    five_hour: Option<LiveWindow>,
    seven_day: Option<LiveWindow>,
}

/// Latest rate limits Codex wrote into its own session log (only updates while Codex runs).
fn latest_rollout(sessions_dir: &Path) -> Option<RolloutReading> {
    for file in find_recent_rollout_files(sessions_dir, 6) {
        let Some(hit) =
            read_latest_codex_rate_limit_from_file(&file.path, 64 * 1024, 2 * 1024 * 1024)
        else {
            continue;
        };
        let updated_at = hit
            .timestamp
            .as_deref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp())
            .unwrap_or((file.mtime_ms / 1000) as i64);
        let rl = &hit.rate_limits;
        return Some(RolloutReading {
            updated_at,
            total_tokens: hit.total_tokens,
            plan: rl
                .get("plan_type")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            five_hour: rollout_window(rl.get("primary")),
            seven_day: rollout_window(rl.get("secondary")),
        });
    }
    None
}

pub fn collect_codex(sessions_dir: &Path, usage_cache_file: &Path, now_sec: i64) -> RawProvider {
    let cache = live::read_cache(usage_cache_file);
    let rollout = latest_rollout(sessions_dir);
    let cache_at = cache.as_ref().and_then(|c| c.ok_at);
    let use_rollout = rollout
        .as_ref()
        .is_some_and(|r| cache_at.is_none_or(|c| r.updated_at > c));

    let mut meta = Map::new();
    let (reading, plan) = if use_rollout {
        let r = rollout.as_ref().unwrap();
        meta.insert("note".to_string(), json!("Codex oturum logundan canlı."));
        if let Some(t) = r.total_tokens {
            meta.insert("totalTokens".to_string(), json!(t));
        }
        (
            Some(Reading {
                source_label: "CANLI",
                updated_at: Some(r.updated_at),
                five_hour: r.five_hour.as_ref(),
                seven_day: r.seven_day.as_ref(),
            }),
            r.plan.clone(),
        )
    } else {
        meta.insert(
            "note".to_string(),
            json!("ChatGPT hesabından gerçek 5s / 7g kota."),
        );
        let reading = cache.as_ref().map(|c| Reading {
            source_label: "CANLI",
            updated_at: c.ok_at,
            five_hour: c.five_hour.as_ref(),
            seven_day: c.seven_day.as_ref(),
        });
        (reading, cache.as_ref().and_then(|c| c.plan.clone()))
    };
    meta.insert(
        "planType".to_string(),
        plan.as_deref().map(|s| json!(s)).unwrap_or(Value::Null),
    );

    let model = Some(match plan {
        Some(pt) => format!("Codex ({pt})"),
        None => "Codex".to_string(),
    });
    let error = if use_rollout {
        None
    } else {
        live::last_error(cache.as_ref())
    };
    let mut provider = live::build_provider("codex", "Codex", reading, error, model, meta, now_sec);
    provider.reset_credits = cache.as_ref().and_then(|c| c.reset_credits.clone());
    provider
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppPaths;
    use std::time::SystemTime;

    #[test]
    fn tail_reads_latest_token_count_event_from_multiline_jsonl() {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let tmp_file = std::env::temp_dir().join(format!("codex-test-{now_ms}.jsonl"));
        let filler = serde_json::to_string(&json!({
            "type": "response_item",
            "payload": { "text": "x".repeat(4000) }
        }))
        .unwrap();
        let first_event = serde_json::to_string(&json!({
            "timestamp": "2026-11-26T10:00:00.000Z",
            "type": "event_msg",
            "payload": {
                "type": "token_count",
                "rate_limits": {
                    "primary": { "used_percent": 10, "window_minutes": 300, "resets_at": 1795700000 },
                    "secondary": { "used_percent": 20, "window_minutes": 10080, "resets_at": 1795900000 }
                }
            }
        }))
        .unwrap();
        let latest_event = serde_json::to_string(&json!({
            "timestamp": "2026-11-26T11:32:47.745Z",
            "type": "event_msg",
            "payload": {
                "type": "token_count",
                "info": { "total_token_usage": { "total_tokens": 59341 } },
                "rate_limits": {
                    "primary": { "used_percent": 42.5, "window_minutes": 300, "resets_at": 1795710757 },
                    "secondary": { "used_percent": 24.0, "window_minutes": 10080, "resets_at": 1795896710 },
                    "plan_type": "plus"
                }
            }
        }))
        .unwrap();

        let mut lines = Vec::with_capacity(23);
        lines.push(first_event);
        for _ in 0..20 {
            lines.push(filler.clone());
        }
        lines.push(latest_event);
        lines.push(filler);
        fs::write(&tmp_file, format!("{}\n", lines.join("\n"))).unwrap();

        let hit = read_latest_codex_rate_limit_from_file(&tmp_file, 8192, 2 * 1024 * 1024);
        let _ = fs::remove_file(&tmp_file);

        let hit = hit.expect("should find latest token_count");
        assert_eq!(
            hit.rate_limits["primary"]["used_percent"].as_f64(),
            Some(42.5)
        );
        assert_eq!(
            hit.rate_limits["secondary"]["used_percent"].as_f64(),
            Some(24.0)
        );
        assert_eq!(hit.total_tokens, Some(59341));
    }

    #[test]
    #[ignore]
    fn print_live_codex() {
        let paths = AppPaths::detect();
        let now_sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let res = collect_codex(
            &paths.codex_sessions_dir,
            &paths.codex_usage_cache_file,
            now_sec,
        );
        println!("{}", serde_json::to_string(&res).unwrap());
    }
}
