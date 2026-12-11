use crate::model::{AnalyzedProvider, PlannedTask, TaskSuggestion};
use crate::store::{load_state, lock_state, save_state};
use std::path::Path;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DispatchedNotification {
    pub dedup_key: String,
    pub title: String,
    pub body: String,
}

/// Title of the task suggested for this provider at this kind of moment, if any.
fn suggested_title<'a>(
    suggestions: &[TaskSuggestion],
    tasks: &'a [PlannedTask],
    provider_id: &str,
    reason: &str,
) -> Option<&'a str> {
    let s = suggestions
        .iter()
        .find(|s| s.provider_id == provider_id && s.reason == reason)?;
    tasks.iter().find(|t| t.id == s.task_id).map(|t| t.title.as_str())
}

pub fn evaluate_and_notify<F>(
    providers: &[AnalyzedProvider],
    suggestions: &[TaskSuggestion],
    state_file: &Path,
    now_sec: i64,
    mut sender: F,
) -> Vec<DispatchedNotification>
where
    F: FnMut(&str, &str) -> bool,
{
    let state = load_state(state_file);
    if !state.settings.toast_enabled {
        return Vec::new();
    }

    let cooldown_sec = state.settings.toast_cooldown_minutes.max(1) * 60;
    let mut sent = state.sent_notifications.clone();
    let mut dispatched = Vec::new();

    // Prune old notification records (> 14 days)
    sent.retain(|_, ts| now_sec - *ts <= 14 * 86400);

    for provider in providers {
        for (win_key, win) in [
            ("fiveHour", &provider.five_hour),
            ("sevenDay", &provider.seven_day),
        ] {
            let (Some(ref alert), Some(resets_at)) = (&win.alert, win.resets_at) else {
                continue;
            };

            let dedup_key = format!("{}:{}:{}:{}", provider.id, win_key, resets_at, alert.level);
            if let Some(&last_sent) = sent.get(&dedup_key) {
                if now_sec - last_sent < cooldown_sec {
                    continue;
                }
            }

            let title = if alert.level == "critical" {
                format!("Kritik Kota Uyarısı • {}", provider.name)
            } else {
                format!("Hakların Yanabilir • {}", provider.name)
            };
            let reason = if win_key == "fiveHour" { "burn" } else { "weekly" };
            let body = match suggested_title(suggestions, &state.tasks, &provider.id, reason) {
                Some(title) => format!("{} Sıradaki işin: “{title}”.", alert.message),
                None => format!("{} Büyük işlerini şimdi buraya kaydır.", alert.message),
            };

            if sender(&title, &body) {
                sent.insert(dedup_key.clone(), now_sec);
                dispatched.push(DispatchedNotification {
                    dedup_key,
                    title,
                    body,
                });
            }
        }

        if let (Some(ref alert), Some(exp)) = (
            &provider.reset_credit_alert,
            provider
                .reset_credits
                .as_ref()
                .and_then(|r| r.earliest_expires_at),
        ) {
            let dedup_key = format!("{}:resetCredit:{}:{}", provider.id, exp, alert.level);
            let cooling_down = sent
                .get(&dedup_key)
                .is_some_and(|&last_sent| now_sec - last_sent < cooldown_sec);
            if !cooling_down {
                let title = format!("Sıfırlama Hakkı Doluyor • {}", provider.name);
                let body = format!("{} Süresi geçmeden değerlendirebilirsin.", alert.message);
                if sender(&title, &body) {
                    sent.insert(dedup_key.clone(), now_sec);
                    dispatched.push(DispatchedNotification {
                        dedup_key,
                        title,
                        body,
                    });
                }
            }
        }
    }

    // A fresh window is announced once per window, and only when a task is waiting.
    for provider in providers {
        let (Some(title), Some(resets_at)) = (
            suggested_title(suggestions, &state.tasks, &provider.id, "fresh"),
            provider.five_hour.resets_at,
        ) else {
            continue;
        };
        let dedup_key = format!("{}:fresh:{}", provider.id, resets_at);
        if sent.contains_key(&dedup_key) {
            continue;
        }
        let title_line = format!("Yeni pencere açıldı • {}", provider.name);
        let body = format!("“{title}” için tam pencere önünde. Şimdi başlamak için iyi zaman.");
        if sender(&title_line, &body) {
            sent.insert(dedup_key.clone(), now_sec);
            dispatched.push(DispatchedNotification {
                dedup_key,
                title: title_line,
                body,
            });
        }
    }

    if !dispatched.is_empty() {
        // Re-read under the lock: settings or tasks may have changed since we loaded.
        let _guard = lock_state();
        let mut latest = load_state(state_file);
        latest.sent_notifications = sent;
        let _ = save_state(&latest, state_file);
    }

    dispatched
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
    use crate::engine::analyzer::analyze_providers;
    use crate::model::{RawProvider, RawWindow};
    use serde_json::Map;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn deduplicates_and_respects_cooldown_for_notifications() {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let tmp_state = std::env::temp_dir().join(format!("burnrate-notify-{now_ms}.json"));

        let now_sec = 1_700_000_000;
        let providers = analyze_providers(
            vec![RawProvider {
                id: "codex".to_string(),
                name: "Codex".to_string(),
                source_type: "live".to_string(),
                source_label: "CANLI".to_string(),
                updated_at: None,
                stale_sec: None,
                is_stale: false,
                model: None,
                five_hour: RawWindow::simple(
                    Some(15.0),
                    Some(now_sec + 25 * 60),
                    FIVE_HOUR_SEC,
                    "active",
                ),
                seven_day: RawWindow::simple(
                    Some(30.0),
                    Some(now_sec + 4 * 86400),
                    SEVEN_DAY_SEC,
                    "active",
                ),
                reset_credits: None,
                meta: Map::new(),
            }],
            &crate::model::Settings::default(),
            now_sec,
        );

        let mut sent_count = 0;
        let first = evaluate_and_notify(&providers, &[], &tmp_state, now_sec, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(first.len(), 1);
        assert_eq!(sent_count, 1);

        // Within 45m cooldown -> skipped
        let second = evaluate_and_notify(&providers, &[], &tmp_state, now_sec + 10 * 60, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(second.len(), 0);
        assert_eq!(sent_count, 1);

        // Past 45m cooldown -> dispatched again
        let third = evaluate_and_notify(&providers, &[], &tmp_state, now_sec + 46 * 60, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(third.len(), 1);
        assert_eq!(sent_count, 2);

        let _ = fs::remove_file(&tmp_state);
    }

    #[test]
    fn names_the_suggested_task_and_announces_fresh_window_once() {
        use crate::model::PlannedTask;
        use crate::store::add_task;
        use serde_json::json;

        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let tmp_state = std::env::temp_dir().join(format!("burnrate-notify-task-{nanos}.json"));
        let now_sec = 1_700_000_000;
        let task: PlannedTask = add_task(&json!({"title": "macOS build"}), &tmp_state, now_sec).unwrap();

        let raw = |used5: f64, resets_in: i64| RawProvider {
            id: "claude".to_string(),
            name: "Claude".to_string(),
            source_type: "live".to_string(),
            source_label: "CANLI".to_string(),
            updated_at: None,
            stale_sec: None,
            is_stale: false,
            model: None,
            five_hour: RawWindow::simple(Some(used5), Some(now_sec + resets_in), FIVE_HOUR_SEC, "active"),
            seven_day: RawWindow::simple(Some(20.0), Some(now_sec + 4 * 86400), SEVEN_DAY_SEC, "active"),
            reset_credits: None,
            meta: Map::new(),
        };
        let settings = crate::model::Settings::default();

        // Burn: the alert names the task.
        let providers = analyze_providers(vec![raw(40.0, 40 * 60)], &settings, now_sec);
        let sugg = crate::engine::queue::suggest_tasks(&providers, &[task.clone()], now_sec);
        let mut bodies = Vec::new();
        evaluate_and_notify(&providers, &sugg, &tmp_state, now_sec, |_t, b| {
            bodies.push(b.to_string());
            true
        });
        assert_eq!(bodies.len(), 1);
        assert!(bodies[0].contains("macOS build"), "{}", bodies[0]);

        // Fresh window: one toast, not repeated on the next poll.
        let providers = analyze_providers(vec![raw(1.0, FIVE_HOUR_SEC - 5 * 60)], &settings, now_sec);
        let sugg = crate::engine::queue::suggest_tasks(&providers, &[task], now_sec);
        let mut count = 0;
        for _ in 0..2 {
            evaluate_and_notify(&providers, &sugg, &tmp_state, now_sec, |_t, _b| {
                count += 1;
                true
            });
        }
        assert_eq!(count, 1);
        assert_eq!(load_state(&tmp_state).tasks.len(), 1, "saving the log keeps tasks");
        let _ = fs::remove_file(&tmp_state);
    }
}
