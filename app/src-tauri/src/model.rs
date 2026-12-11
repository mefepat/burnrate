use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub burn_alert_minutes: i64,
    pub burn_critical_minutes: i64,
    pub burn_underuse_max_pct: i64,
    pub weekly_alert_hours: i64,
    pub weekly_underuse_max_pct: i64,
    pub toast_enabled: bool,
    pub toast_cooldown_minutes: i64,
    pub theme: String,
    /// Display language: "tr", "en" or "de".
    pub language: String,
    /// Currency code for subscription cost & profit/loss display: "TRY", "USD" or "EUR".
    pub currency: String,
    /// How quota numbers are coloured: "threshold", "status" or "off".
    pub number_color_mode: String,
    /// Used-% at which a number turns amber / red in "threshold" mode.
    pub number_warn_pct: i64,
    pub number_danger_pct: i64,
    pub monthly_cost_try_claude: i64,
    pub monthly_cost_try_codex: i64,
    pub monthly_cost_try_antigravity: i64,
    /// Tool ids (claude, codex, antigravity) the user turned off.
    pub disabled_tools: Vec<String>,
    /// User-entered reset rights per base tool id ("claude", "codex", "antigravity").
    /// Used when a provider has no automatic reset-credit endpoint or as fallback.
    pub manual_reset_credits: HashMap<String, ManualResetCredit>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ManualResetCredit {
    pub count: u32,
    /// Optional expiry timestamp (unix seconds).
    pub expires_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ResetCredits {
    /// Number of currently available reset rights.
    pub available: u32,
    /// Earliest expiry timestamp (unix seconds) among available rights, if known.
    pub earliest_expires_at: Option<i64>,
    /// "auto" (read from provider API) or "manual" (entered by the user).
    pub source: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            burn_alert_minutes: 75,
            burn_critical_minutes: 30,
            burn_underuse_max_pct: 60,
            weekly_alert_hours: 24,
            weekly_underuse_max_pct: 75,
            toast_enabled: true,
            toast_cooldown_minutes: 45,
            theme: "system".to_string(),
            language: "tr".to_string(),
            currency: "TRY".to_string(),
            number_color_mode: "threshold".to_string(),
            number_warn_pct: 70,
            number_danger_pct: 90,
            monthly_cost_try_claude: 900,
            monthly_cost_try_codex: 900,
            monthly_cost_try_antigravity: 0,
            disabled_tools: Vec::new(),
            manual_reset_credits: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppState {
    pub settings: Settings,
    pub sent_notifications: HashMap<String, i64>,
    /// Work the user plans to do, resurfaced when quota would otherwise go to waste.
    pub tasks: Vec<PlannedTask>,
}

/// A planned piece of work. `size` is "small", "medium" or "large" and stands for
/// roughly 15 / 35 / 70 % of a tool's primary (5-hour) window.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlannedTask {
    pub id: String,
    pub title: String,
    /// A provider id ("claude", "codex", ...) or "any".
    pub tool: String,
    pub size: String,
    /// Free text; often a ready prompt the user pastes into the agent.
    pub note: String,
    pub created_at: i64,
    pub snoozed_until: Option<i64>,
    pub done_at: Option<i64>,
}

impl Default for PlannedTask {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            tool: "any".to_string(),
            size: "medium".to_string(),
            note: String::new(),
            created_at: 0,
            snoozed_until: None,
            done_at: None,
        }
    }
}

/// "Now is a good time for this task on this tool."
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaskSuggestion {
    pub task_id: String,
    pub provider_id: String,
    pub provider_name: String,
    /// "burn" (window ends with quota left), "weekly" (weekly quota ends with quota
    /// left) or "fresh" (a new window just opened).
    pub reason: String,
    /// Free share of the primary window, 0-100.
    pub free_pct: i64,
    /// Minutes until the relevant window resets.
    pub remaining_min: Option<i64>,
    /// One line for the panel and the notification, e.g. "Claude'da %55 boş, 48 dk sonra sıfırlanıyor".
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawWindow {
    pub used_pct: Option<f64>,
    pub resets_at: Option<i64>,
    pub last_resets_at: Option<i64>,
    pub duration_sec: i64,
    pub state: String,
    pub tokens_used: Option<u64>,
    pub msgs_used: Option<u64>,
    pub is_learned: Option<bool>,
}

impl RawWindow {
    pub fn simple(used_pct: Option<f64>, resets_at: Option<i64>, duration_sec: i64, state: &str) -> Self {
        Self {
            used_pct,
            resets_at,
            last_resets_at: None,
            duration_sec,
            state: state.to_string(),
            tokens_used: None,
            msgs_used: None,
            is_learned: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowAlert {
    pub level: String,
    pub kind: String,
    pub remaining_min: Option<i64>,
    pub remaining_hours: Option<i64>,
    pub unused_pct: Option<i64>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzedWindow {
    pub used_pct: Option<f64>,
    pub resets_at: Option<i64>,
    pub last_resets_at: Option<i64>,
    pub duration_sec: i64,
    pub state: String,
    pub tokens_used: Option<u64>,
    pub msgs_used: Option<u64>,
    pub is_learned: Option<bool>,
    pub remaining_sec: Option<i64>,
    pub elapsed_pct: Option<f64>,
    pub unused_pct: Option<f64>,
    pub pace_delta: Option<f64>,
    pub daily_budget_pct: Option<f64>,
    pub severity: String,
    pub status_code: String,
    pub status_label: String,
    pub alert: Option<WindowAlert>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawProvider {
    pub id: String,
    pub name: String,
    pub source_type: String,
    pub source_label: String,
    pub updated_at: Option<i64>,
    pub stale_sec: Option<i64>,
    pub is_stale: bool,
    pub model: Option<String>,
    pub five_hour: RawWindow,
    pub seven_day: RawWindow,
    #[serde(default)]
    pub reset_credits: Option<ResetCredits>,
    pub meta: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzedProvider {
    pub id: String,
    pub name: String,
    pub source_type: String,
    pub source_label: String,
    pub updated_at: Option<i64>,
    pub stale_sec: Option<i64>,
    pub is_stale: bool,
    pub model: Option<String>,
    pub five_hour: AnalyzedWindow,
    pub seven_day: AnalyzedWindow,
    #[serde(default)]
    pub reset_credits: Option<ResetCredits>,
    #[serde(default)]
    pub reset_credit_alert: Option<WindowAlert>,
    pub meta: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub tone: String,
    pub headline: String,
    pub action: String,
    pub target_provider_id: Option<String>,
    pub alert_count: usize,
    pub protected_idle_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeakWindow {
    pub start_hour: Option<usize>,
    pub end_hour: Option<usize>,
    pub share_pct: i64,
    pub total_events: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolEfficiency {
    pub id: String,
    pub name: String,
    pub monthly_cost_try: i64,
    pub weekly_cost_try: i64,
    pub used_pct: i64,
    pub weekly_utilized_try: i64,
    pub weekly_unused_try: i64,
    pub monthly_utilized_try: i64,
    pub monthly_unused_try: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Efficiency {
    pub weekly_total_try: i64,
    pub weekly_utilized_try: i64,
    pub weekly_unused_try: i64,
    pub monthly_total_try: i64,
    pub monthly_utilized_try: i64,
    pub monthly_unused_try: i64,
    pub efficiency_pct: Option<i64>,
    pub per_tool: Vec<ToolEfficiency>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyHistoryEntry {
    pub week_key: String,
    pub efficiency_pct: i64,
    pub weekly_total: i64,
    pub weekly_utilized: i64,
    pub weekly_unused: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Insights {
    pub hourly_buckets: Vec<u64>,
    pub peak_window: PeakWindow,
    pub efficiency: Efficiency,
    pub history: Vec<WeeklyHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub generated_at: i64,
    pub providers: Vec<AnalyzedProvider>,
    pub recommendation: Recommendation,
    pub insights: Insights,
    pub settings: Settings,
    pub tools: Vec<crate::detect::DetectedTool>,
    pub tasks: Vec<PlannedTask>,
    pub task_suggestions: Vec<TaskSuggestion>,
    pub update_available: Option<UpdateInfo>,
}

pub fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn parse_num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed.parse::<f64>().ok().filter(|x| x.is_finite())
            }
        }
        _ => None,
    }
}

pub fn parse_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .or_else(|| n.as_f64().filter(|x| x.is_finite()).map(|x| x.round() as i64)),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed
                    .parse::<i64>()
                    .ok()
                    .or_else(|| trimmed.parse::<f64>().ok().filter(|x| x.is_finite()).map(|x| x.round() as i64))
            }
        }
        _ => None,
    }
}
