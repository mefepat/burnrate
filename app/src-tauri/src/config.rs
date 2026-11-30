use std::path::PathBuf;

pub const FIVE_HOUR_SEC: i64 = 5 * 60 * 60;
pub const ONE_DAY_SEC: i64 = 24 * 60 * 60;
pub const SEVEN_DAY_SEC: i64 = 7 * 24 * 60 * 60;
pub const THIRTY_DAY_SEC: i64 = 30 * 24 * 60 * 60;
pub const POLL_INTERVAL_MS: u64 = 15_000;

/// How often each live source is contacted during normal background polling.
/// Anthropic's usage endpoint rate-limits hard, so Claude is polled the least.
pub const CLAUDE_POLL_SEC: u64 = 300;
pub const CODEX_POLL_SEC: u64 = 120;
pub const ANTIGRAVITY_POLL_SEC: u64 = 30;
pub const GEMINI_CLI_POLL_SEC: u64 = 180;
pub const COPILOT_POLL_SEC: u64 = 180;
/// A forced refresh (app opened, window shown, Yenile button) still waits at least this
/// long since the previous attempt, so repeated clicks can't trigger a 429.
pub const FORCE_MIN_GAP_SEC: u64 = 45;
/// Claude's usage endpoint is the touchiest, so forced refreshes are spaced further apart.
pub const CLAUDE_FORCE_GAP_SEC: u64 = 120;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub state_file: PathBuf,
    pub claude_live_file: PathBuf,
    pub claude_usage_cache_file: PathBuf,
    pub codex_usage_cache_file: PathBuf,
    pub antigravity_usage_cache_file: PathBuf,
    pub gemini_cli_usage_cache_file: PathBuf,
    pub copilot_usage_cache_file: PathBuf,
    pub update_cache_file: PathBuf,
    pub history_file: PathBuf,
    pub claude_creds_file: PathBuf,
    pub claude_projects_dir: PathBuf,
    pub codex_sessions_dir: PathBuf,
    pub codex_auth_file: PathBuf,
    pub antigravity_conv_dir: PathBuf,
    pub antigravity_daemon_dir: PathBuf,
    pub gemini_cli_creds_file: PathBuf,
    pub copilot_apps_files: Vec<PathBuf>,
}

impl AppPaths {
    pub fn from_home(home: PathBuf) -> Self {
        let data_dir = home.join(DATA_DIR_NAME);
        let antigravity = home.join(".gemini").join("antigravity");
        let mut copilot_apps_files = vec![
            home.join(".config").join("github-copilot").join("apps.json"),
            home.join(".config").join("github-copilot").join("hosts.json"),
        ];
        if let Some(local) = dirs::data_local_dir() {
            copilot_apps_files.push(local.join("github-copilot").join("apps.json"));
            copilot_apps_files.push(local.join("github-copilot").join("hosts.json"));
        }
        Self {
            state_file: data_dir.join("state.json"),
            claude_live_file: data_dir.join("claude-live.json"),
            claude_usage_cache_file: data_dir.join("claude-usage.json"),
            codex_usage_cache_file: data_dir.join("codex-usage.json"),
            antigravity_usage_cache_file: data_dir.join("antigravity-usage.json"),
            gemini_cli_usage_cache_file: data_dir.join("gemini-cli-usage.json"),
            copilot_usage_cache_file: data_dir.join("copilot-usage.json"),
            update_cache_file: data_dir.join("update-check.json"),
            history_file: data_dir.join("history.json"),
            claude_creds_file: home.join(".claude").join(".credentials.json"),
            claude_projects_dir: home.join(".claude").join("projects"),
            codex_sessions_dir: home.join(".codex").join("sessions"),
            codex_auth_file: home.join(".codex").join("auth.json"),
            antigravity_conv_dir: antigravity.join("conversations"),
            antigravity_daemon_dir: antigravity.join("daemon"),
            gemini_cli_creds_file: home.join(".gemini").join("oauth_creds.json"),
            copilot_apps_files,
            data_dir,
        }
    }

    pub fn detect() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        migrate_legacy_data_dir(&home);
        Self::from_home(home)
    }
}

const DATA_DIR_NAME: &str = ".burnrate";
/// Folder used before the app was renamed to Burnrate.
const LEGACY_DATA_DIR_NAME: &str = ".token-saver";

/// Brings settings and caches over from the pre-rename folder on first launch, so an
/// upgrade keeps the user's settings. Runs only while the new folder has no state file;
/// files already present in the new folder are never overwritten.
fn migrate_legacy_data_dir(home: &std::path::Path) {
    let new_dir = home.join(DATA_DIR_NAME);
    let old_dir = home.join(LEGACY_DATA_DIR_NAME);
    if new_dir.join("state.json").exists() || !old_dir.join("state.json").is_file() {
        return;
    }
    if std::fs::create_dir_all(&new_dir).is_err() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(&old_dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let target = new_dir.join(entry.file_name());
        if path.is_file() && !target.exists() {
            let _ = std::fs::copy(&path, &target);
        }
    }
}
