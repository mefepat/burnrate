//! Picks planned tasks to resurface, based on how much quota each tool has left.
//!
//! Three moments count as a good time to start something:
//! - **burn**: the primary window ends soon with quota unused (the analyzer's alert),
//! - **weekly**: the weekly quota ends soon with quota unused,
//! - **fresh**: a new primary window has just opened, so a big task fits whole.
//!
//! Each tool gets at most one suggestion and a task is suggested to one tool only.

use crate::model::{AnalyzedProvider, PlannedTask, TaskSuggestion};

/// Rough share of a primary (5-hour) window a task of this size uses.
pub fn cost_pct(size: &str) -> i64 {
    match size {
        "small" => 15,
        "large" => 70,
        _ => 35,
    }
}

/// A new window counts as "fresh" while less than this share of it has passed.
const FRESH_ELAPSED_PCT: f64 = 15.0;
/// ...and while no more than this share of it has been used.
const FRESH_USED_PCT: f64 = 15.0;
/// Below this much weekly quota left, only small tasks are suggested.
const WEEKLY_TIGHT_PCT: i64 = 35;
/// Below this much weekly quota left, a fresh window is not worth a suggestion.
const WEEKLY_EMPTY_PCT: i64 = 10;

pub fn is_open(task: &PlannedTask, now_sec: i64) -> bool {
    task.done_at.is_none() && task.snoozed_until.map_or(true, |t| t <= now_sec)
}

struct Moment<'a> {
    provider: &'a AnalyzedProvider,
    reason: &'static str,
    /// Largest task cost (in % of the primary window) that fits now.
    budget: i64,
    free_pct: i64,
    remaining_min: Option<i64>,
    context: String,
}

fn priority(reason: &str) -> u8 {
    match reason {
        "burn" => 0,
        "weekly" => 1,
        _ => 2,
    }
}

fn fmt_remaining(min: i64) -> String {
    if min >= 120 {
        format!("{} sa", (min as f64 / 60.0).round() as i64)
    } else {
        format!("{min} dk")
    }
}

fn moment_for(p: &AnalyzedProvider) -> Option<Moment<'_>> {
    if p.is_stale {
        return None;
    }
    let used5 = p.five_hour.used_pct?;
    let free5 = (100.0 - used5).round().clamp(0.0, 100.0) as i64;
    let weekly_free = p
        .seven_day
        .used_pct
        .map(|u| (100.0 - u).round().clamp(0.0, 100.0) as i64);
    let reset_credits = p.reset_credits.as_ref().map(|r| r.available).unwrap_or(0);
    let has_reset = reset_credits > 0;
    let min_of = |sec: Option<i64>| sec.map(|s| (s as f64 / 60.0).ceil() as i64);

    let (reason, remaining_min, mut context) = if p.five_hour.alert.is_some() && free5 >= 5 {
        let rem = p
            .five_hour
            .alert
            .as_ref()
            .and_then(|a| a.remaining_min)
            .or_else(|| min_of(p.five_hour.remaining_sec));
        let when = rem.map(|m| format!(", {} sonra sıfırlanıyor", fmt_remaining(m))).unwrap_or_default();
        ("burn", rem, format!("{}: %{free5} boş{when}", p.name))
    } else if p.seven_day.alert.is_some() {
        let rem = min_of(p.seven_day.remaining_sec);
        let wf = weekly_free.unwrap_or(0);
        let when = rem.map(|m| format!(", sıfırlanmaya {} var", fmt_remaining(m))).unwrap_or_default();
        ("weekly", rem, format!("{}: haftalık kotada %{wf} boş{when}", p.name))
    } else {
        let elapsed = p.five_hour.elapsed_pct?;
        if p.five_hour.status_code == "idle_reset"
            || elapsed > FRESH_ELAPSED_PCT
            || used5 > FRESH_USED_PCT
            || (!has_reset && weekly_free.is_some_and(|w| w < WEEKLY_EMPTY_PCT))
        {
            return None;
        }
        let rem = min_of(p.five_hour.remaining_sec);
        ("fresh", rem, format!("{}: yeni pencere açıldı, %{free5} boş", p.name))
    };

    let mut budget = free5;
    if reason != "weekly" && weekly_free.is_some_and(|w| w < WEEKLY_TIGHT_PCT) {
        if has_reset {
            context.push_str(&format!(" · {reset_credits} sıfırlama hakkı"));
        } else {
            budget = budget.min(cost_pct("small"));
        }
    }

    Some(Moment {
        provider: p,
        reason,
        budget,
        free_pct: free5,
        remaining_min,
        context,
    })
}

fn pick<'t>(m: &Moment, candidates: &[&'t PlannedTask]) -> Option<&'t PlannedTask> {
    let specific = |t: &PlannedTask| t.tool == m.provider.id;
    // Biggest task that fits; a task meant for this tool beats an "any" task; older first.
    let fitting = candidates
        .iter()
        .copied()
        .filter(|t| cost_pct(&t.size) <= m.budget)
        .max_by(|a, b| {
            cost_pct(&a.size)
                .cmp(&cost_pct(&b.size))
                .then(specific(a).cmp(&specific(b)))
                .then(b.created_at.cmp(&a.created_at))
        });
    if fitting.is_some() || m.reason == "fresh" {
        return fitting;
    }
    // Quota is about to be wasted and nothing fits whole: starting the smallest task
    // still beats letting it go.
    candidates.iter().copied().min_by(|a, b| {
        cost_pct(&a.size)
            .cmp(&cost_pct(&b.size))
            .then(specific(b).cmp(&specific(a)))
            .then(a.created_at.cmp(&b.created_at))
    })
}

pub fn suggest_tasks(
    providers: &[AnalyzedProvider],
    tasks: &[PlannedTask],
    now_sec: i64,
) -> Vec<TaskSuggestion> {
    let mut moments: Vec<Moment> = providers.iter().filter_map(moment_for).collect();
    moments.sort_by_key(|m| (priority(m.reason), m.remaining_min.unwrap_or(i64::MAX)));

    let mut taken: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for m in &moments {
        let candidates: Vec<&PlannedTask> = tasks
            .iter()
            .filter(|t| is_open(t, now_sec))
            .filter(|t| t.tool == "any" || t.tool == m.provider.id)
            .filter(|t| !taken.contains(&t.id.as_str()))
            .collect();
        if let Some(task) = pick(m, &candidates) {
            taken.push(&task.id);
            out.push(TaskSuggestion {
                task_id: task.id.clone(),
                provider_id: m.provider.id.clone(),
                provider_name: m.provider.name.clone(),
                reason: m.reason.to_string(),
                free_pct: m.free_pct,
                remaining_min: m.remaining_min,
                context: m.context.clone(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
    use crate::engine::analyzer::analyze_providers;
    use crate::model::{RawProvider, RawWindow, Settings};
    use serde_json::Map;

    const NOW: i64 = 1_700_000_000;

    fn provider(id: &str, used5: f64, resets5_in: i64, used7: f64, resets7_in: i64) -> AnalyzedProvider {
        analyze_providers(
            vec![RawProvider {
                id: id.to_string(),
                name: id.to_uppercase(),
                source_type: "live".to_string(),
                source_label: "CANLI".to_string(),
                updated_at: None,
                stale_sec: None,
                is_stale: false,
                model: None,
                five_hour: RawWindow::simple(Some(used5), Some(NOW + resets5_in), FIVE_HOUR_SEC, "active"),
                seven_day: RawWindow::simple(Some(used7), Some(NOW + resets7_in), SEVEN_DAY_SEC, "active"),
                reset_credits: None,
                meta: Map::new(),
            }],
            &Settings::default(),
            NOW,
        )
        .remove(0)
    }

    fn task(id: &str, tool: &str, size: &str, created_at: i64) -> PlannedTask {
        PlannedTask {
            id: id.to_string(),
            title: id.to_string(),
            tool: tool.to_string(),
            size: size.to_string(),
            created_at,
            ..Default::default()
        }
    }

    #[test]
    fn burn_picks_biggest_task_that_fits() {
        // 45% used, 40 min left -> 55% free, warning burn.
        let p = provider("claude", 45.0, 40 * 60, 30.0, 4 * 86400);
        let tasks = vec![task("s", "any", "small", 1), task("m", "any", "medium", 2), task("l", "any", "large", 3)];
        let s = suggest_tasks(&[p], &tasks, NOW);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].task_id, "m");
        assert_eq!(s[0].reason, "burn");
        assert_eq!(s[0].free_pct, 55);
        assert!(s[0].context.contains("%55 boş"), "{}", s[0].context);
    }

    #[test]
    fn burn_falls_back_to_smallest_when_nothing_fits() {
        // 90% used is not a burn; use a burn with little room via a large-only list.
        let p = provider("claude", 50.0, 20 * 60, 30.0, 4 * 86400);
        let tasks = vec![task("l", "any", "large", 1)];
        let s = suggest_tasks(&[p], &tasks, NOW);
        assert_eq!(s[0].task_id, "l");
    }

    #[test]
    fn tool_specific_task_wins_a_tie_and_wrong_tool_is_skipped() {
        let p = provider("codex", 40.0, 30 * 60, 30.0, 4 * 86400);
        let tasks = vec![
            task("any", "any", "medium", 1),
            task("mine", "codex", "medium", 5),
            task("other", "claude", "large", 0),
        ];
        let s = suggest_tasks(&[p], &tasks, NOW);
        assert_eq!(s[0].task_id, "mine");
    }

    #[test]
    fn fresh_window_suggests_large_task_but_not_midway() {
        let fresh = provider("claude", 2.0, FIVE_HOUR_SEC - 10 * 60, 20.0, 4 * 86400);
        let tasks = vec![task("s", "any", "small", 1), task("l", "any", "large", 2)];
        let s = suggest_tasks(&[fresh], &tasks, NOW);
        assert_eq!((s[0].task_id.as_str(), s[0].reason.as_str()), ("l", "fresh"));

        let midway = provider("claude", 30.0, 2 * 3600, 20.0, 4 * 86400);
        assert!(suggest_tasks(&[midway], &tasks, NOW).is_empty());
    }

    #[test]
    fn tight_weekly_quota_allows_only_small_tasks() {
        let p = provider("claude", 2.0, FIVE_HOUR_SEC - 10 * 60, 75.0, 3 * 86400);
        let tasks = vec![task("s", "any", "small", 1), task("l", "any", "large", 2)];
        let s = suggest_tasks(&[p], &tasks, NOW);
        assert_eq!(s[0].task_id, "s");
    }

    #[test]
    fn reset_credits_unlock_large_tasks_even_when_weekly_is_tight() {
        use crate::model::ResetCredits;
        let mut p = provider("codex", 2.0, FIVE_HOUR_SEC - 10 * 60, 80.0, 3 * 86400);
        p.reset_credits = Some(ResetCredits {
            available: 1,
            earliest_expires_at: None,
            source: "auto".into(),
        });
        let tasks = vec![task("s", "any", "small", 1), task("l", "any", "large", 2)];
        let s = suggest_tasks(&[p], &tasks, NOW);
        assert_eq!(s[0].task_id, "l");
        assert!(s[0].context.contains("1 sıfırlama hakkı"), "{}", s[0].context);
    }

    #[test]
    fn done_and_snoozed_tasks_are_skipped_and_tasks_not_shared() {
        let a = provider("claude", 45.0, 40 * 60, 30.0, 4 * 86400);
        let b = provider("codex", 45.0, 50 * 60, 30.0, 4 * 86400);
        let mut done = task("done", "any", "medium", 1);
        done.done_at = Some(NOW - 10);
        let mut snoozed = task("snoozed", "any", "medium", 2);
        snoozed.snoozed_until = Some(NOW + 600);
        let tasks = vec![done, snoozed, task("only", "any", "medium", 3)];
        let s = suggest_tasks(&[a, b], &tasks, NOW);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].provider_id, "claude", "earlier reset gets first pick");
    }
}
