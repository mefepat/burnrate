use crate::model::{AnalyzedProvider, Recommendation, WindowAlert};

struct AlertCandidate<'a> {
    priority: i32,
    provider: &'a AnalyzedProvider,
    alert: &'a WindowAlert,
}

pub fn build_recommendation(providers: &[AnalyzedProvider]) -> Recommendation {
    let providers: Vec<_> = providers.iter().filter(|p| {
        !p.is_stale && (p.five_hour.used_pct.is_some() || p.seven_day.used_pct.is_some()
            || (p.five_hour.state == "estimated_window" && p.five_hour.resets_at.is_some()))
    }).collect();
    if providers.is_empty() {
        return Recommendation {
            tone: "info".to_string(),
            headline: "Güncel kota verisi bekleniyor.".to_string(),
            action: "Araçtaki oturumunu ve bağlantını kontrol edip yeniden yenileyebilirsin.".to_string(),
            target_provider_id: None, alert_count: 0, protected_idle_ids: Vec::new(),
        };
    }
    let mut alerts: Vec<AlertCandidate> = Vec::new();

    for p in &providers {
        if let Some(ref alert) = p.five_hour.alert {
            alerts.push(AlertCandidate {
                priority: if alert.level == "critical" { 100 } else { 80 },
                provider: p,
                alert,
            });
        }
        if let Some(ref alert) = p.seven_day.alert {
            alerts.push(AlertCandidate {
                priority: 65,
                provider: p,
                alert,
            });
        }
    }

    alerts.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| b.alert.unused_pct.unwrap_or(0).cmp(&a.alert.unused_pct.unwrap_or(0)))
    });

    if let Some(top) = alerts.first() {
        let is_critical = top.alert.level == "critical";
        return Recommendation {
            tone: if is_critical {
                "critical".to_string()
            } else {
                "burn".to_string()
            },
            headline: format!("{}: {}", top.provider.name, top.alert.message),
            action: format!(
                "Ağır refactor, analiz veya uzun görevleri şimdi {} tarafına yönlendir.",
                top.provider.name
            ),
            target_provider_id: Some(top.provider.id.clone()),
            alert_count: alerts.len(),
            protected_idle_ids: Vec::new(),
        };
    }

    // Near-cap rerouting
    let near_cap = providers
        .iter()
        .copied()
        .find(|p| p.five_hour.status_code == "near_cap" || p.seven_day.status_code == "near_cap");

    let best_headroom = {
        let mut cands: Vec<&AnalyzedProvider> = providers
            .iter()
            .copied()
            .filter(|p| {
                p.five_hour.status_code != "near_cap"
                    && p.seven_day.status_code != "near_cap"
                    && p.five_hour.unused_pct.is_some_and(|u| u >= 30.0)
            })
            .collect();
        cands.sort_by(|a, b| {
            let ua = a.five_hour.unused_pct.unwrap_or(50.0);
            let ub = b.five_hour.unused_pct.unwrap_or(50.0);
            ub.partial_cmp(&ua).unwrap_or(std::cmp::Ordering::Equal)
        });
        cands.into_iter().next()
    };

    if let (Some(nc), Some(bh)) = (near_cap, best_headroom) {
        if bh.id != nc.id {
            return Recommendation {
                tone: "caution".to_string(),
                headline: format!(
                    "{} sınıra yaklaştı; {} tarafında alan var.",
                    nc.name, bh.name
                ),
                action: format!(
                    "Limit takılmamak için sıradaki işleri {} üzerinden yürüt.",
                    bh.name
                ),
                target_provider_id: Some(bh.id.clone()),
                alert_count: 0,
                protected_idle_ids: Vec::new(),
            };
        }
    }

    // Idle 5h window protection
    let active_providers: Vec<&AnalyzedProvider> = providers
        .iter()
        .copied()
        .filter(|p| {
            (p.five_hour.state == "active" || p.five_hour.state == "estimated_window")
                && p.five_hour.status_code != "near_cap"
        })
        .collect();
    let idle_providers: Vec<&AnalyzedProvider> = providers
        .iter()
        .copied()
        .filter(|p| p.five_hour.state == "idle_reset")
        .collect();

    if !active_providers.is_empty() && !idle_providers.is_empty() {
        let active_names = active_providers
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        let idle_names = idle_providers
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Recommendation {
            tone: "surplus".to_string(),
            headline: format!(
                "{idle_names} penceresini boşa yakma — aktif {active_names} penceresinden devam et."
            ),
            action: format!(
                "{idle_names} şu an temiz (5s sayacı başlamadı). Küçük işler için yeni pencere açmak yerine aktif oturumu değerlendir."
            ),
            target_provider_id: Some(active_providers[0].id.clone()),
            alert_count: 0,
            protected_idle_ids: idle_providers.iter().map(|p| p.id.clone()).collect(),
        };
    }

    // Weekly surplus check
    let surplus = {
        let mut cands: Vec<&AnalyzedProvider> = providers
            .iter()
            .copied()
            .filter(|p| {
                p.seven_day.status_code == "under_pace" || p.five_hour.status_code == "under_pace"
            })
            .collect();
        cands.sort_by(|a, b| {
            let pa = a.seven_day.pace_delta.unwrap_or(0.0);
            let pb = b.seven_day.pace_delta.unwrap_or(0.0);
            pa.partial_cmp(&pb).unwrap_or(std::cmp::Ordering::Equal)
        });
        cands.into_iter().next()
    };

    if let Some(s) = surplus {
        let extra = match s.seven_day.daily_budget_pct {
            Some(db) if db != 0.0 => format!("günde ~%{db} bütçen var"),
            _ => "fazla kapasiten birikti".to_string(),
        };
        return Recommendation {
            tone: "surplus".to_string(),
            headline: format!("{} ideal tüketim hızının gerisinde ({extra}).", s.name),
            action: format!(
                "Bugün büyük işler için {} öncelikli kullanılabilir.",
                s.name
            ),
            target_provider_id: Some(s.id.clone()),
            alert_count: 0,
            protected_idle_ids: Vec::new(),
        };
    }

    Recommendation {
        tone: "ok".to_string(),
        headline: "Güncel kota verilerinde şu an yanmak üzere olan bir hak görünmüyor.".to_string(),
        action: "Mevcut çalışma ritmini koruyabilirsin.".to_string(),
        target_provider_id: None,
        alert_count: 0,
        protected_idle_ids: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};
    use crate::engine::analyzer::analyze_providers;
    use crate::model::{RawProvider, RawWindow, Settings};
    use serde_json::Map;

    fn make_raw(id: &str, name: &str, five: RawWindow, seven: RawWindow) -> RawProvider {
        RawProvider {
            id: id.to_string(),
            name: name.to_string(),
            source_type: "live".to_string(),
            source_label: "CANLI".to_string(),
            updated_at: None,
            stale_sec: None,
            is_stale: false,
            model: None,
            five_hour: five,
            seven_day: seven,
            meta: Map::new(),
        }
    }

    #[test]
    fn stale_or_missing_readings_do_not_claim_balanced_quotas() {
        let now = 1_700_000_000;
        let mut raw = make_raw("claude", "Claude",
            RawWindow::simple(Some(95.0), Some(now + 600), FIVE_HOUR_SEC, "active"),
            RawWindow::simple(Some(20.0), Some(now + 3_600), SEVEN_DAY_SEC, "active"));
        raw.is_stale = true;
        let analyzed = analyze_providers(vec![raw], &Settings::default(), now);
        let rec = build_recommendation(&analyzed);
        assert_eq!(rec.alert_count, 0);
        assert!(rec.target_provider_id.is_none());
        assert_eq!(rec.tone, "info");

        let raw = make_raw("codex", "Codex",
            RawWindow::simple(None, None, FIVE_HOUR_SEC, "awaiting_data"),
            RawWindow::simple(None, None, SEVEN_DAY_SEC, "unknown"));
        let rec = build_recommendation(&analyze_providers(vec![raw], &Settings::default(), now));
        assert_eq!(rec.tone, "info");
        assert!(rec.target_provider_id.is_none());
    }

    #[test]
    fn recommender_prioritizes_critical_burn_provider_over_others() {
        let now_sec = 1_700_000_000;
        let analyzed = analyze_providers(
            vec![
                make_raw(
                    "claude",
                    "Claude Code",
                    RawWindow::simple(Some(50.0), Some(now_sec + 150 * 60), FIVE_HOUR_SEC, "active"),
                    RawWindow::simple(Some(50.0), Some(now_sec + 3 * 86400), SEVEN_DAY_SEC, "active"),
                ),
                make_raw(
                    "codex",
                    "Codex",
                    RawWindow::simple(Some(15.0), Some(now_sec + 25 * 60), FIVE_HOUR_SEC, "active"),
                    RawWindow::simple(Some(30.0), Some(now_sec + 4 * 86400), SEVEN_DAY_SEC, "active"),
                ),
            ],
            &Settings::default(),
            now_sec,
        );

        let rec = build_recommendation(&analyzed);
        assert_eq!(rec.tone, "critical");
        assert_eq!(rec.target_provider_id.as_deref(), Some("codex"));
        assert_eq!(rec.alert_count, 1);
    }

    #[test]
    fn protects_idle_5h_window_when_another_provider_is_active() {
        let now_sec = 1_700_000_000;
        let analyzed = analyze_providers(
            vec![
                make_raw(
                    "claude",
                    "Claude Code",
                    RawWindow::simple(
                        None,
                        Some(now_sec + 4 * 3600),
                        FIVE_HOUR_SEC,
                        "estimated_window",
                    ),
                    RawWindow::simple(None, None, SEVEN_DAY_SEC, "log_telemetry"),
                ),
                make_raw(
                    "codex",
                    "Codex",
                    RawWindow::simple(Some(0.0), None, FIVE_HOUR_SEC, "idle_reset"),
                    RawWindow::simple(Some(0.0), None, SEVEN_DAY_SEC, "idle_reset"),
                ),
            ],
            &Settings::default(),
            now_sec,
        );

        let rec = build_recommendation(&analyzed);
        assert_eq!(rec.tone, "surplus");
        assert_eq!(rec.protected_idle_ids, vec!["codex".to_string()]);
        assert_eq!(rec.target_provider_id.as_deref(), Some("claude"));
    }
}
