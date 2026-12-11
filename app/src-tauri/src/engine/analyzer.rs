use crate::detect::tool_id_for_provider;
use crate::model::{
    round1, AnalyzedProvider, AnalyzedWindow, RawProvider, RawWindow, ResetCredits, Settings,
    WindowAlert,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    FiveHour,
    SevenDay,
}

fn from_raw_with(
    win: &RawWindow,
    used_pct: Option<f64>,
    remaining_sec: Option<i64>,
    elapsed_pct: Option<f64>,
    unused_pct: Option<f64>,
    pace_delta: Option<f64>,
    daily_budget_pct: Option<f64>,
    severity: &str,
    status_code: &str,
    status_label: String,
    alert: Option<WindowAlert>,
) -> AnalyzedWindow {
    AnalyzedWindow {
        used_pct,
        resets_at: win.resets_at,
        last_resets_at: win.last_resets_at,
        duration_sec: win.duration_sec,
        state: win.state.clone(),
        tokens_used: win.tokens_used,
        msgs_used: win.msgs_used,
        is_learned: win.is_learned,
        remaining_sec,
        elapsed_pct,
        unused_pct,
        pace_delta,
        daily_budget_pct,
        severity: severity.to_string(),
        status_code: status_code.to_string(),
        status_label,
        alert,
    }
}

pub fn analyze_window(
    win: &RawWindow,
    kind: WindowKind,
    settings: &Settings,
    now_sec: i64,
) -> AnalyzedWindow {
    if win.state == "awaiting_data" || win.state == "needs_calibration" || win.state == "unknown" {
        let label = match win.state.as_str() {
            "needs_calibration" => "Kalibrasyon bekliyor",
            "awaiting_data" => "Veri bekleniyor",
            _ => "Bilinmiyor",
        };
        return from_raw_with(
            win,
            win.used_pct,
            None,
            None,
            None,
            None,
            None,
            "muted",
            &win.state,
            label.to_string(),
            None,
        );
    }

    if win.state == "log_telemetry" {
        let label = match win.msgs_used {
            Some(m) if m > 0 => format!("{m} yanıt (log)"),
            _ => "Log aktivitesi".to_string(),
        };
        return from_raw_with(
            win,
            win.used_pct,
            None,
            None,
            None,
            None,
            None,
            "info",
            "log_telemetry",
            label,
            None,
        );
    }

    if win.state == "idle_reset" {
        let daily_budget = if kind == WindowKind::SevenDay {
            Some(round1(100.0 / 7.0))
        } else {
            None
        };
        return from_raw_with(
            win,
            win.used_pct,
            Some(0),
            Some(0.0),
            Some(100.0),
            Some(0.0),
            daily_budget,
            "neutral",
            "idle_reset",
            "Sıfırlandı • İlk kullanım bekleniyor".to_string(),
            None,
        );
    }

    let remaining_sec = win.resets_at.map(|r| (r - now_sec).max(0));
    let elapsed_pct = match (remaining_sec, win.duration_sec > 0) {
        (Some(rem), true) => {
            let ratio = ((win.duration_sec - rem) as f64 / win.duration_sec as f64) * 100.0;
            Some(round1(ratio.clamp(0.0, 100.0)))
        }
        _ => None,
    };

    let used_pct = win.used_pct.filter(|u| u.is_finite()).map(|u| u.clamp(0.0, 100.0));
    let unused_pct = used_pct.map(|u| round1(100.0 - u));
    let pace_delta = match (used_pct, elapsed_pct) {
        (Some(u), Some(e)) => Some(round1(u - e)),
        _ => None,
    };

    let daily_budget_pct = match (kind, unused_pct, remaining_sec) {
        (WindowKind::SevenDay, Some(un), Some(rem)) => {
            let remaining_days = rem as f64 / 86400.0;
            Some(round1(un / remaining_days.max(0.25)))
        }
        _ => None,
    };

    let (Some(used), Some(unused)) = (used_pct, unused_pct) else {
        if kind == WindowKind::FiveHour {
            if let Some(rem) = remaining_sec {
                let remaining_min = rem as f64 / 60.0;
                let ceil_min = remaining_min.ceil() as i64;
                if remaining_min <= settings.burn_critical_minutes as f64 {
                    return from_raw_with(
                        win,
                        None,
                        remaining_sec,
                        elapsed_pct,
                        None,
                        None,
                        None,
                        "critical_burn",
                        "burn_critical_time",
                        format!("Son {ceil_min}dk • Pencere bitiyor"),
                        Some(WindowAlert {
                            level: "critical".to_string(),
                            kind: "fiveHour".to_string(),
                            remaining_min: Some(ceil_min),
                            remaining_hours: None,
                            unused_pct: None,
                            message: format!(
                                "{ceil_min} dk sonra 5h pencere sıfırlanıyor — kalan zamanı değerlendir!"
                            ),
                        }),
                    );
                }
                if remaining_min <= settings.burn_alert_minutes as f64 {
                    return from_raw_with(
                        win,
                        None,
                        remaining_sec,
                        elapsed_pct,
                        None,
                        None,
                        None,
                        "burn",
                        "burn_warning_time",
                        format!("{ceil_min}dk kaldı • Kullan"),
                        Some(WindowAlert {
                            level: "warning".to_string(),
                            kind: "fiveHour".to_string(),
                            remaining_min: Some(ceil_min),
                            remaining_hours: None,
                            unused_pct: None,
                            message: format!(
                                "{ceil_min} dk içinde 5h pencere sıfırlanacak — ağır işleri şimdi yaptır."
                            ),
                        }),
                    );
                }
            }
        }

        return from_raw_with(
            win,
            None,
            remaining_sec,
            elapsed_pct,
            None,
            None,
            None,
            "info",
            "estimated_window",
            "Aktif pencere (süre takipli)".to_string(),
            None,
        );
    };

    let mut severity = "ok";
    let mut status_code = "balanced";
    let mut status_label = "Dengede".to_string();
    let mut alert: Option<WindowAlert> = None;

    if used >= 92.0 {
        severity = "danger";
        status_code = "near_cap";
        status_label = "Limite dayandı".to_string();
    } else if kind == WindowKind::FiveHour {
        if let Some(rem) = remaining_sec {
            let remaining_min = rem as f64 / 60.0;
            let ceil_min = remaining_min.ceil() as i64;
            let rounded_unused = unused.round() as i64;
            let is_critical_burn =
                remaining_min <= settings.burn_critical_minutes as f64 && unused >= 35.0;
            let is_warning_burn = remaining_min <= settings.burn_alert_minutes as f64
                && used <= settings.burn_underuse_max_pct as f64;

            if is_critical_burn {
                severity = "critical_burn";
                status_code = "burn_critical";
                status_label = format!("Kritik: %{rounded_unused} hak yanıyor");
                alert = Some(WindowAlert {
                    level: "critical".to_string(),
                    kind: "fiveHour".to_string(),
                    remaining_min: Some(ceil_min),
                    remaining_hours: None,
                    unused_pct: Some(rounded_unused),
                    message: format!("{ceil_min} dk sonra %{rounded_unused} 5h hakkın yanacak!"),
                });
            } else if is_warning_burn {
                severity = "burn";
                status_code = "burn_warning";
                status_label = format!("Harca: %{rounded_unused} boşta");
                alert = Some(WindowAlert {
                    level: "warning".to_string(),
                    kind: "fiveHour".to_string(),
                    remaining_min: Some(ceil_min),
                    remaining_hours: None,
                    unused_pct: Some(rounded_unused),
                    message: format!(
                        "{ceil_min} dk içinde %{rounded_unused} 5h hakkın sıfırlanacak."
                    ),
                });
            } else if pace_delta.is_some_and(|pd| pd >= 25.0) {
                severity = "caution";
                status_code = "fast_burn";
                status_label = "Hızlı tükeniyor".to_string();
            } else if pace_delta.is_some_and(|pd| pd <= -25.0) {
                severity = "surplus";
                status_code = "under_pace";
                status_label = "Fazla kapasite var".to_string();
            }
        }
    } else if kind == WindowKind::SevenDay {
        if let Some(rem) = remaining_sec {
            let remaining_hours = rem as f64 / 3600.0;
            let ceil_hours = remaining_hours.ceil() as i64;
            let rounded_unused = unused.round() as i64;
            if remaining_hours <= settings.weekly_alert_hours as f64
                && used <= settings.weekly_underuse_max_pct as f64
            {
                severity = "burn";
                status_code = "weekly_burn_warning";
                status_label = format!("Haftalık %{rounded_unused} yanabilir");
                alert = Some(WindowAlert {
                    level: "warning".to_string(),
                    kind: "sevenDay".to_string(),
                    remaining_min: None,
                    remaining_hours: Some(ceil_hours),
                    unused_pct: Some(rounded_unused),
                    message: format!(
                        "Haftalık reset'e {ceil_hours} sa kaldı, %{rounded_unused} hak boşta."
                    ),
                });
            } else if pace_delta.is_some_and(|pd| pd >= 20.0) {
                severity = "caution";
                status_code = "fast_burn";
                status_label = "Haftalık hız yüksek".to_string();
            } else if pace_delta.is_some_and(|pd| pd <= -20.0) {
                severity = "surplus";
                status_code = "under_pace";
                status_label = "Haftalık geridesin (bol alan)".to_string();
            }
        }
    }

    from_raw_with(
        win,
        Some(used),
        remaining_sec,
        elapsed_pct,
        Some(unused),
        pace_delta,
        daily_budget_pct,
        severity,
        status_code,
        status_label,
        alert,
    )
}

fn resolve_reset_credits(
    snap: &RawProvider,
    settings: &Settings,
    now_sec: i64,
) -> Option<ResetCredits> {
    if let Some(rc) = snap.reset_credits.as_ref() {
        let not_expired = !rc.earliest_expires_at.is_some_and(|e| e <= now_sec);
        if rc.available > 0 && not_expired {
            return Some(rc.clone());
        }
    }

    let base_id = tool_id_for_provider(&snap.id);
    if let Some(manual) = settings.manual_reset_credits.get(base_id) {
        let not_expired = !manual.expires_at.is_some_and(|e| e <= now_sec);
        if manual.count > 0 && not_expired {
            return Some(ResetCredits {
                available: manual.count,
                earliest_expires_at: manual.expires_at,
                source: "manual".to_string(),
            });
        }
    }

    snap.reset_credits.clone()
}

fn analyze_reset_credit_alert(
    rc: Option<&ResetCredits>,
    is_stale: bool,
    settings: &Settings,
    now_sec: i64,
) -> Option<WindowAlert> {
    let rc = rc?;
    if rc.available == 0 {
        return None;
    }
    if is_stale && rc.source == "auto" {
        return None;
    }
    let exp = rc.earliest_expires_at?;
    let rem = exp - now_sec;
    if rem <= 0 {
        return None;
    }
    let rem_hours = rem as f64 / 3600.0;
    if rem_hours > settings.weekly_alert_hours as f64 {
        return None;
    }
    let ceil_hours = rem_hours.ceil() as i64;
    let ceil_min = (rem as f64 / 60.0).ceil() as i64;
    let level = if rem_hours <= 6.0 {
        "critical"
    } else {
        "warning"
    };
    Some(WindowAlert {
        level: level.to_string(),
        kind: "resetCredit".to_string(),
        remaining_min: Some(ceil_min),
        remaining_hours: Some(ceil_hours),
        unused_pct: None,
        message: format!(
            "{} sıfırlama hakkının süresi {ceil_hours} sa içinde dolacak.",
            rc.available
        ),
    })
}

pub fn analyze_providers(
    snapshots: Vec<RawProvider>,
    settings: &Settings,
    now_sec: i64,
) -> Vec<AnalyzedProvider> {
    snapshots
        .into_iter()
        .map(|snap| {
            let analyze = |win: &RawWindow, kind| {
                let mut result = analyze_window(win, kind, settings, now_sec);
                if snap.is_stale {
                    result.alert = None;
                    result.severity = "muted".to_string();
                    if result.used_pct.is_some() {
                        result.status_code = "stale".to_string();
                        result.status_label = "Son bilinen değer • Güncelleme bekleniyor".to_string();
                    }
                }
                result
            };
            let five_hour = analyze(&snap.five_hour, WindowKind::FiveHour);
            let seven_day = analyze(&snap.seven_day, WindowKind::SevenDay);
            let reset_credits = resolve_reset_credits(&snap, settings, now_sec);
            let reset_credit_alert =
                analyze_reset_credit_alert(reset_credits.as_ref(), snap.is_stale, settings, now_sec);
            AnalyzedProvider {
                id: snap.id,
                name: snap.name,
                source_type: snap.source_type,
                source_label: snap.source_label,
                updated_at: snap.updated_at,
                stale_sec: snap.stale_sec,
                is_stale: snap.is_stale,
                model: snap.model,
                five_hour,
                seven_day,
                reset_credits,
                reset_credit_alert,
                meta: snap.meta,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FIVE_HOUR_SEC, SEVEN_DAY_SEC};

    #[test]
    fn stale_readings_keep_values_without_actionable_alerts() {
        let now = 1_700_000_000;
        let provider = RawProvider {
            id: "claude".into(), name: "Claude".into(),
            source_type: "live".into(), source_label: "SON DEĞER".into(),
            updated_at: Some(now - 1_000), stale_sec: Some(1_000), is_stale: true,
            model: None, meta: Default::default(),
            five_hour: RawWindow::simple(Some(20.0), Some(now + 600), FIVE_HOUR_SEC, "active"),
            seven_day: RawWindow::simple(Some(20.0), Some(now + 3_600), SEVEN_DAY_SEC, "active"),
            reset_credits: None,
        };
        let result = analyze_providers(vec![provider], &Settings::default(), now);
        assert_eq!(result[0].five_hour.used_pct, Some(20.0));
        assert!(result[0].five_hour.alert.is_none());
        assert!(result[0].seven_day.alert.is_none());
        assert_eq!(result[0].five_hour.status_code, "stale");
    }

    #[test]
    fn triggers_burn_warning_when_under_75m_and_under_60pct_on_5h() {
        let now_sec = 1_700_000_000;
        let win = RawWindow::simple(Some(25.0), Some(now_sec + 50 * 60), FIVE_HOUR_SEC, "active");
        let res = analyze_window(&win, WindowKind::FiveHour, &Settings::default(), now_sec);
        assert_eq!(res.status_code, "burn_warning");
        assert_eq!(res.severity, "burn");
        let alert = res.alert.expect("expected warning alert");
        assert_eq!(alert.level, "warning");
        assert_eq!(alert.unused_pct, Some(75));
    }

    #[test]
    fn triggers_critical_burn_when_under_30m_and_over_35pct_unused() {
        let now_sec = 1_700_000_000;
        let win = RawWindow::simple(Some(40.0), Some(now_sec + 20 * 60), FIVE_HOUR_SEC, "active");
        let res = analyze_window(&win, WindowKind::FiveHour, &Settings::default(), now_sec);
        assert_eq!(res.status_code, "burn_critical");
        assert_eq!(res.severity, "critical_burn");
        assert_eq!(res.alert.as_ref().map(|a| a.level.as_str()), Some("critical"));
    }

    #[test]
    fn handles_expired_idle_reset_window_without_false_alarms() {
        let now_sec = 1_700_000_000;
        let win = RawWindow::simple(Some(0.0), None, FIVE_HOUR_SEC, "idle_reset");
        let res = analyze_window(&win, WindowKind::FiveHour, &Settings::default(), now_sec);
        assert_eq!(res.status_code, "idle_reset");
        assert!(res.alert.is_none());
        assert_eq!(res.unused_pct, Some(100.0));
    }

    #[test]
    fn computes_7day_daily_budget_and_weekly_burn_alert() {
        let now_sec = 1_700_000_000;
        let win = RawWindow::simple(
            Some(40.0),
            Some(now_sec + 18 * 3600),
            SEVEN_DAY_SEC,
            "active",
        );
        let res = analyze_window(&win, WindowKind::SevenDay, &Settings::default(), now_sec);
        assert_eq!(res.status_code, "weekly_burn_warning");
        assert_eq!(res.alert.as_ref().map(|a| a.kind.as_str()), Some("sevenDay"));
        assert!(res.daily_budget_pct.unwrap_or(0.0) > 70.0);
    }

    #[test]
    fn triggers_time_based_burn_alert_when_used_pct_is_null() {
        let now_sec = 1_700_000_000;
        let win = RawWindow::simple(
            None,
            Some(now_sec + 40 * 60),
            FIVE_HOUR_SEC,
            "estimated_window",
        );
        let res = analyze_window(&win, WindowKind::FiveHour, &Settings::default(), now_sec);
        assert_eq!(res.status_code, "burn_warning_time");
        assert_eq!(res.alert.as_ref().map(|a| a.level.as_str()), Some("warning"));
    }

    #[test]
    fn resolves_manual_reset_credits_and_emits_expiry_alert() {
        use crate::model::ManualResetCredit;
        let now = 1_700_000_000;
        let mut settings = Settings::default();
        settings.manual_reset_credits.insert(
            "claude".to_string(),
            ManualResetCredit {
                count: 2,
                expires_at: Some(now + 5 * 3600),
            },
        );
        let provider = RawProvider {
            id: "claude".into(),
            name: "Claude".into(),
            source_type: "live".into(),
            source_label: "CANLI".into(),
            updated_at: Some(now),
            stale_sec: Some(0),
            is_stale: false,
            model: None,
            meta: Default::default(),
            five_hour: RawWindow::simple(Some(50.0), Some(now + 3 * 3600), FIVE_HOUR_SEC, "active"),
            seven_day: RawWindow::simple(Some(30.0), Some(now + 4 * 86400), SEVEN_DAY_SEC, "active"),
            reset_credits: None,
        };
        let res = analyze_providers(vec![provider], &settings, now);
        let rc = res[0].reset_credits.as_ref().expect("manual reset credits");
        assert_eq!(rc.available, 2);
        assert_eq!(rc.source, "manual");
        let alert = res[0].reset_credit_alert.as_ref().expect("expiry alert");
        assert_eq!(alert.kind, "resetCredit");
        assert_eq!(alert.level, "critical");
    }
}
