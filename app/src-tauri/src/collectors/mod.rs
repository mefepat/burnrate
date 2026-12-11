pub mod antigravity;
pub mod antigravity_live;
pub mod claude;
pub mod claude_oauth;
pub mod codex;
pub mod codex_live;
pub mod copilot;
pub mod copilot_live;
pub mod gemini_cli;
pub mod gemini_cli_live;
pub mod live;

use crate::config::AppPaths;
use crate::model::RawProvider;

/// Builds providers purely from the live caches (plus Claude statusline / Codex logs when
/// those are newer). Never estimates a percentage.
pub fn collect_all(paths: &AppPaths, now_sec: i64) -> Vec<RawProvider> {
    let mut providers = vec![
        claude::collect_claude(
            &paths.claude_live_file,
            &paths.claude_usage_cache_file,
            &paths.claude_projects_dir,
            now_sec,
        ),
        codex::collect_codex(
            &paths.codex_sessions_dir,
            &paths.codex_usage_cache_file,
            now_sec,
        ),
        gemini_cli::collect_gemini_cli(&paths.gemini_cli_usage_cache_file, now_sec),
        copilot::collect_copilot(&paths.copilot_usage_cache_file, now_sec),
    ];
    providers.extend(antigravity::collect_antigravity(
        &paths.antigravity_usage_cache_file,
        now_sec,
    ));
    providers
}

#[cfg(test)]
mod live_tests {
    use super::*;

    /// Hits the real sources on this machine: cargo test live_sync -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_sync_all_sources() {
        let p = AppPaths::detect();
        claude_oauth::sync_claude_usage(&p.claude_creds_file, &p.claude_usage_cache_file, true);
        codex_live::sync_codex_usage(&p.codex_auth_file, &p.codex_usage_cache_file);
        antigravity_live::sync_antigravity_usage(
            &p.antigravity_daemon_dir,
            &p.antigravity_usage_cache_file,
        );
        gemini_cli_live::sync_gemini_cli_usage(
            &p.gemini_cli_creds_file,
            &p.gemini_cli_usage_cache_file,
        );
        copilot_live::sync_copilot_usage(&p.copilot_apps_files, &p.copilot_usage_cache_file);
        for prov in collect_all(&p, live::now_sec()) {
            println!(
                "{:<12} {:<10} 5h={:?} ({}) reset={:?} | 7d={:?} ({}) reset={:?} | hint={:?} name={}",
                prov.id, prov.source_label,
                prov.five_hour.used_pct, prov.five_hour.state, prov.five_hour.resets_at,
                prov.seven_day.used_pct, prov.seven_day.state, prov.seven_day.resets_at,
                prov.meta.get("syncHint"), prov.name,
            );
        }
    }
}
