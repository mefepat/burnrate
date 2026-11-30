//! Antigravity quota from the app's own local language server.
//!
//! Antigravity (2.3x) writes `~/.gemini/antigravity/daemon/hub_<port>.json` with
//! `pid`, `httpPort`, `httpsPort` and `csrfToken`. Old descriptors are never cleaned
//! up, so only descriptors whose pid is a running language server are used, and the
//! CSRF token is only sent to that server's loopback port.
//! `RetrieveUserQuotaSummary` returns the exact 5-hour and weekly remaining fraction
//! per model group — the numbers Antigravity itself shows.

use crate::collectors::live::{self, LiveCache, LiveGroup, LiveWindow};
use crate::model::parse_num;
use chrono::DateTime;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

const QUOTA_PATH: &str = "/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary";

struct Descriptor {
    pid: u32,
    http_port: u16,
    csrf: String,
    mtime: u64,
}

fn read_descriptors(daemon_dir: &Path) -> Vec<Descriptor> {
    let Ok(entries) = fs::read_dir(daemon_dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let (Some(pid), Some(port), Some(csrf)) = (
            v.get("pid").and_then(|p| p.as_u64()),
            v.get("httpPort").and_then(|p| p.as_u64()),
            v.get("csrfToken").and_then(|t| t.as_str()),
        ) else {
            continue;
        };
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        out.push(Descriptor {
            pid: pid as u32,
            http_port: port as u16,
            csrf: csrf.to_string(),
            mtime,
        });
    }
    out.sort_by(|a, b| b.mtime.cmp(&a.mtime));
    out
}

/// PIDs of running Antigravity language servers. None if the process list is unavailable.
#[cfg(windows)]
fn language_server_pids() -> Option<HashSet<u32>> {
    let out = live::run_hidden(
        Path::new("tasklist"),
        &["/FO", "CSV", "/NH", "/FI", "IMAGENAME eq language_server*"],
        Duration::from_secs(5),
    )?;
    Some(
        out.lines()
            .filter_map(|l| l.split("\",\"").nth(1))
            .filter_map(|pid| pid.trim_matches('"').parse::<u32>().ok())
            .collect(),
    )
}

#[cfg(not(windows))]
fn language_server_pids() -> Option<HashSet<u32>> {
    None
}

fn parse_reset(v: Option<&Value>) -> Option<i64> {
    let v = v?;
    if let Some(s) = v.as_str() {
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Some(dt.timestamp());
        }
    }
    parse_num(v).map(|n| n as i64)
}

pub fn parse_summary(data: &Value) -> LiveCache {
    let mut groups = Vec::new();
    let empty = Vec::new();
    let raw_groups = data
        .pointer("/response/groups")
        .and_then(|g| g.as_array())
        .unwrap_or(&empty);
    for g in raw_groups {
        let mut group = LiveGroup {
            name: g
                .get("displayName")
                .and_then(|n| n.as_str())
                .unwrap_or("Antigravity")
                .to_string(),
            ..Default::default()
        };
        for b in g
            .get("buckets")
            .and_then(|b| b.as_array())
            .unwrap_or(&empty)
        {
            let Some(remaining) = b.get("remainingFraction").and_then(parse_num) else {
                continue;
            };
            let win = LiveWindow {
                used_pct: ((1.0 - remaining.clamp(0.0, 1.0)) * 1000.0).round() / 10.0,
                resets_at: parse_reset(b.get("resetTime")),
            };
            let id = b.get("bucketId").and_then(|i| i.as_str()).unwrap_or("");
            match b.get("window").and_then(|w| w.as_str()).unwrap_or("") {
                "5h" => group.five_hour = Some(win),
                "weekly" => group.seven_day = Some(win),
                _ if id.ends_with("-5h") => group.five_hour = Some(win),
                _ if id.ends_with("-weekly") => group.seven_day = Some(win),
                _ => {}
            }
        }
        if group.five_hour.is_some() || group.seven_day.is_some() {
            groups.push(group);
        }
    }

    // The headline is the most constrained group (highest 5h use, then weekly use).
    let score = |g: &LiveGroup| {
        (
            g.five_hour.as_ref().map(|w| w.used_pct).unwrap_or(0.0),
            g.seven_day.as_ref().map(|w| w.used_pct).unwrap_or(0.0),
        )
    };
    let primary = groups
        .iter()
        .max_by(|a, b| {
            score(a)
                .partial_cmp(&score(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned();

    LiveCache {
        plan: primary.as_ref().map(|g| g.name.clone()),
        five_hour: primary.as_ref().and_then(|g| g.five_hour.clone()),
        seven_day: primary.as_ref().and_then(|g| g.seven_day.clone()),
        groups,
        ..Default::default()
    }
}

fn query(desc: &Descriptor) -> Option<Value> {
    let url = format!("http://127.0.0.1:{}{}", desc.http_port, QUOTA_PATH);
    ureq::post(&url)
        .set("Content-Type", "application/json")
        .set("Connect-Protocol-Version", "1")
        .set("X-Codeium-Csrf-Token", &desc.csrf)
        .timeout(Duration::from_secs(4))
        .send_string("{}")
        .ok()?
        .into_json::<Value>()
        .ok()
}

pub fn sync_antigravity_usage(daemon_dir: &Path, cache_file: &Path) {
    let alive = language_server_pids();
    let candidates: Vec<Descriptor> = read_descriptors(daemon_dir)
        .into_iter()
        .filter(|d| alive.as_ref().is_none_or(|set| set.contains(&d.pid)))
        .collect();

    for desc in &candidates {
        if let Some(data) = query(desc) {
            let parsed = parse_summary(&data);
            if !parsed.groups.is_empty() {
                live::write_success(cache_file, parsed);
                return;
            }
        }
    }
    let reason = if candidates.is_empty() {
        "Antigravity kapalı · son bilinen değer"
    } else {
        "Antigravity yanıt vermedi"
    };
    live::write_failure(cache_file, 0, reason, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_quota_summary_and_picks_tightest_group() {
        let data = json!({ "response": { "groups": [
            { "displayName": "Gemini Models", "buckets": [
                { "bucketId": "gemini-weekly", "window": "weekly", "remainingFraction": 0.8869082, "resetTime": "2026-12-07T10:20:04Z" },
                { "bucketId": "gemini-5h", "window": "5h", "remainingFraction": 0.5927462, "resetTime": "2026-11-30T15:20:04Z" }
            ]},
            { "displayName": "Claude and GPT models", "buckets": [
                { "bucketId": "3p-weekly", "window": "weekly", "remainingFraction": 0.5, "resetTime": "2026-12-07T12:16:29Z" },
                { "bucketId": "3p-5h", "window": "5h", "remainingFraction": 0, "resetTime": "2026-11-30T17:16:29Z" }
            ]}
        ]}});
        let c = parse_summary(&data);
        assert_eq!(c.groups.len(), 2);
        assert_eq!(c.groups[0].five_hour.as_ref().unwrap().used_pct, 40.7);
        assert_eq!(c.groups[0].seven_day.as_ref().unwrap().used_pct, 11.3);
        assert_eq!(c.plan.as_deref(), Some("Claude and GPT models"));
        assert_eq!(c.five_hour.as_ref().unwrap().used_pct, 100.0);
        assert_eq!(c.seven_day.as_ref().unwrap().used_pct, 50.0);
    }
}
