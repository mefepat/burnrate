use crate::config::{AppPaths, SEVEN_DAY_SEC};
use crate::model::{
    AnalyzedProvider, Efficiency, Insights, PeakWindow, Settings, ToolEfficiency,
};
use chrono::{Local, TimeZone, Timelike};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

fn scan_dir_hours(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    ext: Option<&str>,
    cutoff_7d: i64,
    buckets: &mut [u64; 24],
) {
    if depth > max_depth || !dir.exists() {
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
            scan_dir_hours(&path, depth + 1, max_depth, ext, cutoff_7d, buckets);
        } else if ft.is_file() {
            if let Some(required_ext) = ext {
                let matches = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with(required_ext));
                if !matches {
                    continue;
                }
            }
            if let Ok(meta) = entry.metadata() {
                if let Ok(mtime) = meta.modified() {
                    if let Ok(dur) = mtime.duration_since(UNIX_EPOCH) {
                        let mtime_sec = dur.as_secs() as i64;
                        if mtime_sec >= cutoff_7d {
                            if let Some(dt) = Local.timestamp_opt(mtime_sec, 0).single() {
                                let hour = dt.hour() as usize;
                                if hour < 24 {
                                    buckets[hour] += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn collect_activity_hours(
    claude_projects_dir: &Path,
    codex_sessions_dir: &Path,
    antigravity_conv_dir: &Path,
    now_sec: i64,
) -> Vec<u64> {
    let mut buckets = [0u64; 24];
    let cutoff_7d = now_sec - SEVEN_DAY_SEC;

    scan_dir_hours(
        claude_projects_dir,
        0,
        3,
        Some(".jsonl"),
        cutoff_7d,
        &mut buckets,
    );
    scan_dir_hours(
        codex_sessions_dir,
        0,
        4,
        Some(".jsonl"),
        cutoff_7d,
        &mut buckets,
    );
    scan_dir_hours(antigravity_conv_dir, 0, 1, None, cutoff_7d, &mut buckets);

    buckets.to_vec()
}

pub fn find_peak_five_hour_block(buckets: &[u64]) -> PeakWindow {
    let total: u64 = buckets.iter().sum();
    if total == 0 || buckets.len() < 24 {
        return PeakWindow {
            start_hour: None,
            end_hour: None,
            share_pct: 0,
            total_events: 0,
        };
    }

    let mut best_start = 0usize;
    let mut best_sum: i64 = -1;
    for start in 0..24 {
        let mut sum: i64 = 0;
        for offset in 0..5 {
            sum += buckets[(start + offset) % 24] as i64;
        }
        if sum > best_sum || (sum == best_sum && buckets[start] > buckets[best_start]) {
            best_sum = sum;
            best_start = start;
        }
    }

    let share_pct = ((best_sum as f64 / total as f64) * 100.0).round() as i64;
    PeakWindow {
        start_hour: Some(best_start),
        end_hour: Some((best_start + 5) % 24),
        share_pct,
        total_events: total,
    }
}

pub fn compute_efficiency(providers: &[AnalyzedProvider], settings: &Settings) -> Efficiency {
    let mut weekly_total_try = 0.0_f64;
    let mut weekly_utilized_try = 0.0_f64;
    let mut monthly_total_try = 0.0_f64;
    let mut monthly_utilized_try = 0.0_f64;
    let mut per_tool: Vec<ToolEfficiency> = Vec::new();

    // Antigravity can show several quota-group rows; its subscription is split across them.
    let antigravity_rows = providers
        .iter()
        .filter(|p| p.id.starts_with("antigravity"))
        .count()
        .max(1) as i64;

    for p in providers {
        // Financial estimates require a fresh weekly reading. A short window or
        // session count cannot stand in for a week's utilization.
        let Some(weekly_used) = p.seven_day.used_pct.filter(|u| u.is_finite()) else {
            continue;
        };
        if p.is_stale {
            continue;
        }
        let monthly = match p.id.as_str() {
            "claude" => settings.monthly_cost_try_claude,
            "codex" => settings.monthly_cost_try_codex,
            id if id.starts_with("antigravity") => {
                settings.monthly_cost_try_antigravity / antigravity_rows
            }
            _ => 0,
        };
        if monthly <= 0 {
            continue;
        }
        let monthly_f = monthly as f64;
        let weekly = monthly_f / 4.33;
        weekly_total_try += weekly;
        monthly_total_try += monthly_f;

        let ratio = (weekly_used / 100.0).clamp(0.0, 1.0);

        let tool_w_util = weekly * ratio;
        let tool_m_util = monthly_f * ratio;
        weekly_utilized_try += tool_w_util;
        monthly_utilized_try += tool_m_util;

        let tool_w_total = weekly.round() as i64;
        let tool_w_u = tool_w_util.round() as i64;
        let tool_m_u = tool_m_util.round() as i64;
        per_tool.push(ToolEfficiency {
            id: p.id.clone(),
            name: p.name.clone(),
            monthly_cost_try: monthly,
            weekly_cost_try: tool_w_total,
            used_pct: (ratio * 100.0).round() as i64,
            weekly_utilized_try: tool_w_u,
            weekly_unused_try: (weekly - tool_w_util).round().max(0.0) as i64,
            monthly_utilized_try: tool_m_u,
            monthly_unused_try: (monthly_f - tool_m_util).round().max(0.0) as i64,
        });
    }

    let efficiency_pct = if weekly_total_try > 0.0 {
        Some(((weekly_utilized_try / weekly_total_try) * 100.0).round() as i64)
    } else {
        None
    };

    let total_round = weekly_total_try.round() as i64;
    let util_round = weekly_utilized_try.round() as i64;
    let unused_round = (weekly_total_try - weekly_utilized_try).round().max(0.0) as i64;
    let m_total_round = monthly_total_try.round() as i64;
    let m_util_round = monthly_utilized_try.round() as i64;
    let m_unused_round = (monthly_total_try - monthly_utilized_try).round().max(0.0) as i64;

    Efficiency {
        weekly_total_try: total_round,
        weekly_utilized_try: util_round,
        weekly_unused_try: unused_round,
        monthly_total_try: m_total_round,
        monthly_utilized_try: m_util_round,
        monthly_unused_try: m_unused_round,
        efficiency_pct,
        per_tool,
    }
}

pub fn build_insights(
    providers: &[AnalyzedProvider],
    settings: &Settings,
    now_sec: i64,
    paths: &AppPaths,
) -> Insights {
    let buckets = collect_activity_hours(
        &paths.claude_projects_dir,
        &paths.codex_sessions_dir,
        &paths.antigravity_conv_dir,
        now_sec,
    );
    let peak_window = find_peak_five_hour_block(&buckets);
    let efficiency = compute_efficiency(providers, settings);
    let history = crate::history::record_and_load_history(
        &paths.history_file,
        &efficiency,
        &settings.currency,
        now_sec,
    );

    Insights {
        hourly_buckets: buckets,
        peak_window,
        efficiency,
        history,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
    use crate::engine::analyzer::analyze_providers;
    use crate::model::{RawProvider, RawWindow};
    use serde_json::Map;

    #[test]
    fn missing_or_stale_weekly_data_is_not_reported_as_financial_waste() {
        let now = 1_700_000_000;
        let raw = RawProvider {
            id: "claude".into(), name: "Claude".into(), source_type: "live".into(),
            source_label: "CANLI".into(), updated_at: Some(now), stale_sec: Some(0),
            is_stale: false, model: None, meta: Map::new(),
            five_hour: RawWindow::simple(Some(80.0), Some(now + 600), FIVE_HOUR_SEC, "active"),
            seven_day: RawWindow::simple(None, None, SEVEN_DAY_SEC, "unknown"),
            reset_credits: None,
        };
        for (index, mut provider) in [raw.clone(), raw].into_iter().enumerate() {
            if index == 1 {
                provider.meta.insert("sessions7d".into(), serde_json::json!(12));
            }
            let analyzed = analyze_providers(vec![provider.clone()], &Settings::default(), now);
            let eff = compute_efficiency(&analyzed, &Settings::default());
            assert_eq!(eff.efficiency_pct, None);
            assert!(eff.per_tool.is_empty());

            provider.seven_day.used_pct = Some(50.0);
            provider.is_stale = true;
            let analyzed = analyze_providers(vec![provider], &Settings::default(), now);
            let eff = compute_efficiency(&analyzed, &Settings::default());
            assert_eq!(eff.efficiency_pct, None);
            assert_eq!(eff.weekly_unused_try, 0);
        }
    }

    #[test]
    fn finds_peak_5hour_block_including_midnight_wrap() {
        let mut buckets = vec![0u64; 24];
        buckets[22] = 5;
        buckets[23] = 8;
        buckets[0] = 6;
        buckets[1] = 4;
        buckets[14] = 2;

        let peak = find_peak_five_hour_block(&buckets);
        assert_eq!(peak.start_hour, Some(22));
        assert_eq!(peak.end_hour, Some(3));
        assert_eq!(peak.share_pct, 92);
    }

    #[test]
    fn computes_weekly_try_efficiency_from_monthly_costs() {
        let now_sec = 1_700_000_000;
        let providers = analyze_providers(
            vec![
                RawProvider {
                    id: "claude".to_string(),
                    name: "Claude Code".to_string(),
                    source_type: "live".to_string(),
                    source_label: "CANLI".to_string(),
                    updated_at: None,
                    stale_sec: None,
                    is_stale: false,
                    model: None,
                    five_hour: RawWindow::simple(None, None, FIVE_HOUR_SEC, "unknown"),
                    seven_day: RawWindow::simple(
                        Some(50.0),
                        Some(now_sec + 86400),
                        SEVEN_DAY_SEC,
                        "active",
                    ),
                    reset_credits: None,
                    meta: Map::new(),
                },
                RawProvider {
                    id: "codex".to_string(),
                    name: "Codex".to_string(),
                    source_type: "live".to_string(),
                    source_label: "CANLI".to_string(),
                    updated_at: None,
                    stale_sec: None,
                    is_stale: false,
                    model: None,
                    five_hour: RawWindow::simple(None, None, FIVE_HOUR_SEC, "unknown"),
                    seven_day: RawWindow::simple(
                        Some(100.0),
                        Some(now_sec + 86400),
                        SEVEN_DAY_SEC,
                        "active",
                    ),
                    reset_credits: None,
                    meta: Map::new(),
                },
            ],
            &Settings::default(),
            now_sec,
        );

        let settings = Settings {
            monthly_cost_try_claude: 866,
            monthly_cost_try_codex: 866,
            monthly_cost_try_antigravity: 0,
            ..Settings::default()
        };

        let eff = compute_efficiency(&providers, &settings);
        assert_eq!(eff.weekly_total_try, 400);
        assert_eq!(eff.efficiency_pct, Some(75));
    }
}
