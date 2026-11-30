use crate::collectors::live::{self, LiveGroup, Reading};
use crate::model::RawProvider;
use serde_json::{json, Map};
use std::path::Path;

/// "Claude and GPT models" → "Claude & GPT", "Gemini Models" → "Gemini".
fn short_name(name: &str) -> String {
    name.replace(" models", "")
        .replace(" Models", "")
        .replace(" and ", " & ")
}

/// Stable row id per quota group, so notifications and settings keep working.
fn group_id(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.contains("gemini") {
        "antigravity-gemini".to_string()
    } else if lower.contains("claude") {
        "antigravity-claude".to_string()
    } else {
        let slug: String = lower
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        format!("antigravity-{}", slug.trim_matches('-'))
    }
}

fn base_meta() -> Map<String, serde_json::Value> {
    let mut meta = Map::new();
    meta.insert(
        "note".to_string(),
        json!("Antigravity'nin kendi kota servisinden (uygulama açıkken)."),
    );
    meta
}

/// One row per Antigravity quota group (Gemini, Claude & GPT, ...). Each group has its
/// own 5-hour and weekly limit, so they are shown separately.
pub fn collect_antigravity(usage_cache_file: &Path, now_sec: i64) -> Vec<RawProvider> {
    let cache = live::read_cache(usage_cache_file);
    let error = live::last_error(cache.as_ref());
    let groups: &[LiveGroup] = cache.as_ref().map(|c| c.groups.as_slice()).unwrap_or(&[]);

    if groups.is_empty() {
        return vec![live::build_provider(
            "antigravity",
            "Antigravity",
            None,
            error,
            Some("Antigravity".to_string()),
            base_meta(),
            now_sec,
        )];
    }

    let ok_at = cache.as_ref().and_then(|c| c.ok_at);
    groups
        .iter()
        .map(|g| {
            let short = short_name(&g.name);
            let mut meta = base_meta();
            meta.insert("group".to_string(), json!(g.name));
            live::build_provider(
                &group_id(&g.name),
                &format!("Antigravity · {short}"),
                Some(Reading {
                    source_label: "CANLI",
                    updated_at: ok_at,
                    five_hour: g.five_hour.as_ref(),
                    seven_day: g.seven_day.as_ref(),
                }),
                error.clone(),
                Some(short),
                meta,
                now_sec,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_ids_are_stable() {
        assert_eq!(group_id("Gemini Models"), "antigravity-gemini");
        assert_eq!(group_id("Claude and GPT models"), "antigravity-claude");
        assert_eq!(group_id("Gemini 4 Argon"), "antigravity-gemini");
        assert_eq!(group_id("Other Pool"), "antigravity-other-pool");
        assert_eq!(short_name("Claude and GPT models"), "Claude & GPT");
    }
}
