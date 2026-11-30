use crate::model::AnalyzedProvider;
use crate::store::{load_state, save_state};
use std::path::Path;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DispatchedNotification {
    pub dedup_key: String,
    pub title: String,
    pub body: String,
}

pub fn evaluate_and_notify<F>(
    providers: &[AnalyzedProvider],
    state_file: &Path,
    now_sec: i64,
    mut sender: F,
) -> Vec<DispatchedNotification>
where
    F: FnMut(&str, &str) -> bool,
{
    let mut state = load_state(state_file);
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
            let body = format!("{} Büyük işlerini şimdi buraya kaydır.", alert.message);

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

    if !dispatched.is_empty() {
        state.sent_notifications = sent;
        let _ = save_state(&state, state_file);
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
                meta: Map::new(),
            }],
            &crate::model::Settings::default(),
            now_sec,
        );

        let mut sent_count = 0;
        let first = evaluate_and_notify(&providers, &tmp_state, now_sec, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(first.len(), 1);
        assert_eq!(sent_count, 1);

        // Within 45m cooldown -> skipped
        let second = evaluate_and_notify(&providers, &tmp_state, now_sec + 10 * 60, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(second.len(), 0);
        assert_eq!(sent_count, 1);

        // Past 45m cooldown -> dispatched again
        let third = evaluate_and_notify(&providers, &tmp_state, now_sec + 46 * 60, |_t, _b| {
            sent_count += 1;
            true
        });
        assert_eq!(third.len(), 1);
        assert_eq!(sent_count, 2);

        let _ = fs::remove_file(&tmp_state);
    }
}
