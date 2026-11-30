//! Lightweight GitHub Release update checker for Burnrate.
//!
//! Contacts `api.github.com/repos/mefepat/burnrate/releases/latest` at most once every
//! 6 hours (cached in `~/.burnrate/update-check.json`) and returns `Some(UpdateInfo)`
//! whenever a higher semantic version is published.

use crate::model::UpdateInfo;
use crate::store::atomic_write_json;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::time::Duration;

const RELEASES_LATEST_URL: &str =
    "https://api.github.com/repos/mefepat/burnrate/releases/latest";
const DOWNLOAD_PAGE_URL: &str = "https://burnrate.patchtr.com";
pub const UPDATE_CHECK_INTERVAL_SEC: i64 = 6 * 60 * 60;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct UpdateCache {
    checked_at: Option<i64>,
    latest_version: Option<String>,
    url: Option<String>,
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn read_cache(path: &Path) -> Option<UpdateCache> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn fetch_latest_release() -> Option<(String, String)> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    let resp = agent
        .get(RELEASES_LATEST_URL)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", concat!("Burnrate/", env!("CARGO_PKG_VERSION")))
        .call()
        .ok()?;
    let val: Value = resp.into_json().ok()?;
    let tag = val.get("tag_name")?.as_str()?.trim();
    if parse_semver(tag).is_none() {
        return None;
    }
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    Some((version, DOWNLOAD_PAGE_URL.to_string()))
}

pub fn check_for_update(cache_file: &Path, now_sec: i64) -> Option<UpdateInfo> {
    let current = env!("CARGO_PKG_VERSION");
    let cached = read_cache(cache_file);

    let fresh = cached
        .as_ref()
        .and_then(|c| c.checked_at)
        .is_some_and(|t| now_sec.saturating_sub(t) < UPDATE_CHECK_INTERVAL_SEC);

    let (latest_version, url) = if fresh {
        let c = cached?;
        (c.latest_version?, c.url.unwrap_or_else(|| DOWNLOAD_PAGE_URL.to_string()))
    } else {
        match fetch_latest_release() {
            Some((ver, link)) => {
                let next = UpdateCache {
                    checked_at: Some(now_sec),
                    latest_version: Some(ver.clone()),
                    url: Some(link.clone()),
                };
                let _ = atomic_write_json(cache_file, &next);
                (ver, link)
            }
            None => {
                // Record failed attempt timestamp so we don't retry every 15s when offline.
                let mut prev = cached.unwrap_or_default();
                prev.checked_at = Some(now_sec);
                let _ = atomic_write_json(cache_file, &prev);
                (
                    prev.latest_version?,
                    prev.url.unwrap_or_else(|| DOWNLOAD_PAGE_URL.to_string()),
                )
            }
        }
    };

    if is_newer(&latest_version, current) {
        Some(UpdateInfo {
            version: latest_version,
            url,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.10.0", "0.2.0"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("v0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.9", "0.2.0"));
        assert!(!is_newer("not-a-version", "0.2.0"));
    }
}
