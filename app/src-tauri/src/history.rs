//! Weekly efficiency & profit/loss history persisted in `~/.burnrate/history.json`.
//!
//! Stores one summary entry per ISO week (up to 8 weeks) so the user can see whether
//! their subscription utilization is improving over time.

use crate::model::{Efficiency, WeeklyHistoryEntry};
use crate::store::atomic_write_json;
use chrono::{Datelike, TimeZone, Utc};
use std::fs;
use std::path::Path;

const MAX_WEEKS: usize = 8;

pub fn iso_week_key(unix_sec: i64) -> String {
    let dt = Utc
        .timestamp_opt(unix_sec, 0)
        .single()
        .unwrap_or_else(Utc::now);
    let iso = dt.iso_week();
    format!("{:04}-W{:02}", iso.year(), iso.week())
}

pub fn load_history(path: &Path) -> Vec<WeeklyHistoryEntry> {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<WeeklyHistoryEntry>>(&raw).ok())
        .unwrap_or_default()
}

pub fn record_and_load_history(
    path: &Path,
    eff: &Efficiency,
    currency: &str,
    now_sec: i64,
) -> Vec<WeeklyHistoryEntry> {
    let mut entries = load_history(path);

    if let Some(pct) = eff.efficiency_pct {
        if eff.weekly_total_try > 0 {
            let week_key = iso_week_key(now_sec);
            let fresh = WeeklyHistoryEntry {
                week_key: week_key.clone(),
                efficiency_pct: pct,
                weekly_total: eff.weekly_total_try,
                weekly_utilized: eff.weekly_utilized_try,
                weekly_unused: eff.weekly_unused_try,
                currency: currency.to_string(),
            };

            let changed = match entries.iter_mut().find(|e| e.week_key == week_key) {
                Some(existing) if *existing == fresh => false,
                Some(existing) => {
                    *existing = fresh;
                    true
                }
                None => {
                    entries.push(fresh);
                    true
                }
            };

            entries.sort_by(|a, b| a.week_key.cmp(&b.week_key));
            if entries.len() > MAX_WEEKS {
                let drop = entries.len() - MAX_WEEKS;
                entries.drain(0..drop);
            }

            if changed {
                let _ = atomic_write_json(path, &entries);
            }
        }
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_eff(pct: i64, util: i64, unused: i64) -> Efficiency {
        Efficiency {
            weekly_total_try: util + unused,
            weekly_utilized_try: util,
            weekly_unused_try: unused,
            monthly_total_try: (util + unused) * 4,
            monthly_utilized_try: util * 4,
            monthly_unused_try: unused * 4,
            efficiency_pct: Some(pct),
            per_tool: Vec::new(),
        }
    }

    #[test]
    fn upserts_current_week_and_caps_at_eight_weeks() {
        let dir = std::env::temp_dir().join(format!("burnrate-hist-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("history.json");
        let _ = fs::remove_file(&file);

        // 10 consecutive weeks
        let base = 1_760_000_000_i64;
        for i in 0..10 {
            let ts = base + i * 7 * 86_400;
            let eff = sample_eff(40 + i * 5, 200 + i * 10, 200 - i * 10);
            record_and_load_history(&file, &eff, "TRY", ts);
        }

        let loaded = load_history(&file);
        assert_eq!(loaded.len(), MAX_WEEKS);
        assert!(loaded.first().unwrap().week_key < loaded.last().unwrap().week_key);
        assert_eq!(loaded.last().unwrap().efficiency_pct, 85);

        let _ = fs::remove_dir_all(&dir);
    }
}
