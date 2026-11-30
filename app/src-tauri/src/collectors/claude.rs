use crate::collectors::live::{self, LiveWindow, Reading};
use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
use crate::model::{parse_i64, parse_num, RawProvider};
use chrono::DateTime;
use serde_json::{json, Map, Value};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

struct SessionScanInfo {
    model: Option<String>,
    tokens_5h: u64,
    tokens_7d: u64,
    msgs_5h: u64,
    msgs_7d: u64,
    oldest_ts_in_5h: Option<i64>,
    latest_ts: Option<i64>,
}

fn scan_session_file(file_path: &Path, cutoff_5h: i64, cutoff_7d: i64) -> SessionScanInfo {
    let mut info = SessionScanInfo {
        model: None,
        tokens_5h: 0,
        tokens_7d: 0,
        msgs_5h: 0,
        msgs_7d: 0,
        oldest_ts_in_5h: None,
        latest_ts: None,
    };

    let max_bytes: u64 = 512 * 1024;
    let Ok(mut file) = File::open(file_path) else {
        return info;
    };
    let Ok(meta) = file.metadata() else {
        return info;
    };
    let size = meta.len();
    if size == 0 {
        return info;
    }

    let read_size = size.min(max_bytes) as usize;
    if file.seek(SeekFrom::Start(size - read_size as u64)).is_err() {
        return info;
    }
    let mut buf = vec![0u8; read_size];
    if file.read_exact(&mut buf).is_err() {
        return info;
    }

    for raw_line in buf.split(|&b| b == b'\n').rev() {
        let stripped = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
        let line = String::from_utf8_lossy(stripped);
        if line.is_empty() || (!line.contains("\"usage\"") && !line.contains("\"timestamp\"")) {
            continue;
        }
        let Ok(obj) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let ts_sec = obj
            .get("timestamp")
            .and_then(|v| v.as_str())
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.timestamp());

        if let Some(ts) = ts_sec {
            if info.latest_ts.is_none_or(|prev| ts > prev) {
                info.latest_ts = Some(ts);
            }
        }

        if let Some(msg) = obj.get("message") {
            if info.model.is_none() {
                if let Some(m) = msg.get("model").and_then(|v| v.as_str()) {
                    if !m.is_empty() {
                        info.model = Some(m.to_string());
                    }
                }
            }

            if let Some(usage) = msg.get("usage") {
                // Weight tokens roughly by Anthropic quota cost so huge cache_read_input_tokens
                // don't dominate the activity summary.
                let input = usage.get("input_tokens").and_then(parse_num).unwrap_or(0.0);
                let output = usage
                    .get("output_tokens")
                    .and_then(parse_num)
                    .unwrap_or(0.0);
                let cache_create = usage
                    .get("cache_creation_input_tokens")
                    .and_then(parse_num)
                    .unwrap_or(0.0);
                let cache_read = usage
                    .get("cache_read_input_tokens")
                    .and_then(parse_num)
                    .unwrap_or(0.0);
                let tok = input + (output * 5.0) + (cache_create * 1.25) + (cache_read * 0.1);
                let tok_u64 = tok.max(0.0).round() as u64;

                if ts_sec.is_none_or(|ts| ts >= cutoff_7d) {
                    info.tokens_7d += tok_u64;
                    info.msgs_7d += 1;
                }
                if let Some(ts) = ts_sec {
                    if ts >= cutoff_5h {
                        info.tokens_5h += tok_u64;
                        info.msgs_5h += 1;
                        if info.oldest_ts_in_5h.is_none_or(|prev| ts < prev) {
                            info.oldest_ts_in_5h = Some(ts);
                        }
                    }
                }
            }
        }
    }

    info
}

struct ProjectsActivity {
    sessions_5h: u64,
    sessions_7d: u64,
    msgs_5h: u64,
    msgs_7d: u64,
    tokens_5h: u64,
    tokens_7d: u64,
    oldest_ts_in_5h: Option<i64>,
    latest_sec: Option<i64>,
    model: Option<String>,
}

fn walk_claude_projects(dir: &Path, depth: usize, cutoff_7d: i64, out: &mut Vec<(PathBuf, i64)>) {
    if depth > 3 {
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
            walk_claude_projects(&path, depth + 1, cutoff_7d, out);
        } else if ft.is_file()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".jsonl"))
        {
            if let Ok(meta) = entry.metadata() {
                if let Ok(mtime) = meta.modified() {
                    if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
                        let mtime_sec = dur.as_secs() as i64;
                        if mtime_sec >= cutoff_7d {
                            out.push((path, mtime_sec));
                        }
                    }
                }
            }
        }
    }
}

fn scan_claude_projects(projects_dir: &Path, now_sec: i64) -> ProjectsActivity {
    let mut act = ProjectsActivity {
        sessions_5h: 0,
        sessions_7d: 0,
        msgs_5h: 0,
        msgs_7d: 0,
        tokens_5h: 0,
        tokens_7d: 0,
        oldest_ts_in_5h: None,
        latest_sec: None,
        model: None,
    };
    if !projects_dir.exists() {
        return act;
    }

    let cutoff_5h = now_sec - FIVE_HOUR_SEC;
    let cutoff_7d = now_sec - SEVEN_DAY_SEC;
    let mut recent_files = Vec::new();
    walk_claude_projects(projects_dir, 0, cutoff_7d, &mut recent_files);
    recent_files.sort_by(|a, b| b.1.cmp(&a.1));

    act.sessions_7d = recent_files.len() as u64;
    act.latest_sec = recent_files.first().map(|f| f.1);

    for (_, mtime_sec) in &recent_files {
        if *mtime_sec >= cutoff_5h {
            act.sessions_5h += 1;
        }
    }

    for (path, _) in recent_files.iter().take(12) {
        let info = scan_session_file(path, cutoff_5h, cutoff_7d);
        if act.model.is_none() {
            act.model = info.model;
        }
        act.tokens_5h += info.tokens_5h;
        act.tokens_7d += info.tokens_7d;
        act.msgs_5h += info.msgs_5h;
        act.msgs_7d += info.msgs_7d;
        if let Some(ots) = info.oldest_ts_in_5h {
            if act.oldest_ts_in_5h.is_none_or(|prev| ots < prev) {
                act.oldest_ts_in_5h = Some(ots);
            }
        }
        if let Some(lts) = info.latest_ts {
            if act.latest_sec.is_none_or(|prev| lts > prev) {
                act.latest_sec = Some(lts);
            }
        }
    }

    act
}

fn base_activity_meta(act: &ProjectsActivity) -> Map<String, Value> {
    let mut meta = Map::new();
    meta.insert("sessions5h".to_string(), json!(act.sessions_5h));
    meta.insert("sessions7d".to_string(), json!(act.sessions_7d));
    meta.insert("tokens5h".to_string(), json!(act.tokens_5h));
    meta.insert("tokens7d".to_string(), json!(act.tokens_7d));
    meta.insert("msgs5h".to_string(), json!(act.msgs_5h));
    meta.insert("msgs7d".to_string(), json!(act.msgs_7d));
    meta
}

/// Rate limits that the Claude Code statusline hook writes while a CLI session is open.
fn read_statusline(
    live_file: &Path,
) -> Option<(i64, Option<LiveWindow>, Option<LiveWindow>, Value)> {
    let raw: Value = serde_json::from_str(&fs::read_to_string(live_file).ok()?).ok()?;
    let updated_at = raw
        .get("updatedAt")
        .and_then(parse_i64)
        .filter(|&u| u > 0)?;
    let rl = raw.get("rateLimits").filter(|r| r.is_object())?;
    let win = |key: &str| {
        let w = rl.get(key)?;
        Some(LiveWindow {
            used_pct: w.get("used_percentage").and_then(parse_num)?,
            resets_at: w.get("resets_at").and_then(parse_i64).filter(|&r| r > 0),
        })
    };
    let (five, seven) = (win("five_hour"), win("seven_day"));
    if five.is_none() && seven.is_none() {
        return None;
    }
    Some((updated_at, five, seven, raw))
}

pub fn collect_claude(
    live_file: &Path,
    usage_cache_file: &Path,
    projects_dir: &Path,
    now_sec: i64,
) -> RawProvider {
    let activity = scan_claude_projects(projects_dir, now_sec);
    let mut meta = base_activity_meta(&activity);
    let cache = live::read_cache(usage_cache_file);
    let statusline = read_statusline(live_file);

    let cache_at = cache.as_ref().and_then(|c| c.ok_at);
    let use_statusline = statusline
        .as_ref()
        .is_some_and(|(at, ..)| cache_at.is_none_or(|c| *at > c));

    let (reading, model, error) = if use_statusline {
        let (at, five, seven, raw) = statusline.as_ref().unwrap();
        meta.insert(
            "contextUsedPct".to_string(),
            raw.get("contextUsedPct").cloned().unwrap_or(Value::Null),
        );
        meta.insert(
            "note".to_string(),
            json!("Claude Code statusline'dan canlı."),
        );
        let model = raw
            .get("model")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        (
            Some(Reading {
                source_label: "CANLI",
                updated_at: Some(*at),
                five_hour: five.as_ref(),
                seven_day: seven.as_ref(),
            }),
            model,
            None,
        )
    } else {
        meta.insert(
            "note".to_string(),
            json!("Anthropic hesabından gerçek 5s / 7g kota."),
        );
        let reading = cache.as_ref().map(|c| Reading {
            source_label: "CANLI",
            updated_at: c.ok_at,
            five_hour: c.five_hour.as_ref(),
            seven_day: c.seven_day.as_ref(),
        });
        (reading, None, live::last_error(cache.as_ref()))
    };

    let model = model
        .or(activity.model.clone())
        .or_else(|| Some("Claude".to_string()));
    live::build_provider(
        "claude",
        "Claude Code",
        reading,
        error,
        model,
        meta,
        now_sec,
    )
}
