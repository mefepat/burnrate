use crate::collectors::live::{self, Reading};
use crate::config::{SEVEN_DAY_SEC, THIRTY_DAY_SEC};
use crate::model::RawProvider;
use serde_json::{json, Map};
use std::path::Path;

pub fn collect_copilot(usage_cache_file: &Path, now_sec: i64) -> RawProvider {
    let cache = live::read_cache(usage_cache_file);
    let error = live::last_error(cache.as_ref());

    let mut meta = Map::new();
    meta.insert(
        "note".to_string(),
        json!("GitHub Copilot'ın kendi kota servisinden (aylık premium istek kotası)."),
    );
    meta.insert("primaryLabel".to_string(), json!("Aylık"));
    meta.insert("secondaryLabel".to_string(), json!("—"));

    let model = cache.as_ref().and_then(|c| c.plan.clone());
    let reading = cache.as_ref().map(|c| Reading {
        source_label: "CANLI",
        updated_at: c.ok_at,
        five_hour: c.five_hour.as_ref(),
        seven_day: None,
    });

    live::build_provider_with_durations(
        "copilot",
        "GitHub Copilot",
        reading,
        error,
        model,
        meta,
        now_sec,
        THIRTY_DAY_SEC,
        SEVEN_DAY_SEC,
    )
}
