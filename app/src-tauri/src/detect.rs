//! Finds which AI coding tools are installed on this machine.
//!
//! Detection only checks whether well-known config/data folders exist; it never reads
//! credentials or file contents. Tools marked `tracked` have a quota collector; the rest
//! are listed so the user can see the app noticed them.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedTool {
    pub id: String,
    pub name: String,
    pub installed: bool,
    /// True when the app can read this tool's 5-hour / weekly quota.
    pub tracked: bool,
    /// Where it was found, shortened to `~/...` for display.
    pub found_at: Option<String>,
}

struct Spec {
    id: &'static str,
    name: &'static str,
    tracked: bool,
    /// Paths relative to the home directory.
    home: &'static [&'static str],
    /// Paths relative to %APPDATA% (Roaming) / XDG config.
    config: &'static [&'static str],
    /// Paths relative to %LOCALAPPDATA% / XDG data.
    local: &'static [&'static str],
}

const SPECS: &[Spec] = &[
    Spec { id: "claude", name: "Claude Code", tracked: true, home: &[".claude"], config: &[], local: &[] },
    Spec { id: "codex", name: "Codex", tracked: true, home: &[".codex"], config: &[], local: &[] },
    Spec {
        id: "antigravity",
        name: "Antigravity",
        tracked: true,
        home: &[".gemini/antigravity"],
        config: &["Antigravity"],
        local: &["Programs/Antigravity"],
    },
    Spec {
        id: "gemini-cli",
        name: "Gemini CLI",
        tracked: false,
        home: &[".gemini/settings.json", ".gemini/oauth_creds.json"],
        config: &[],
        local: &[],
    },
    Spec { id: "cursor", name: "Cursor", tracked: false, home: &[".cursor"], config: &["Cursor"], local: &["Programs/cursor"] },
    Spec { id: "windsurf", name: "Windsurf", tracked: false, home: &[".codeium/windsurf"], config: &["Windsurf"], local: &["Programs/Windsurf"] },
    Spec {
        id: "copilot",
        name: "GitHub Copilot",
        tracked: false,
        home: &[".copilot", ".config/github-copilot"],
        config: &[],
        local: &["github-copilot"],
    },
    Spec { id: "kiro", name: "Kiro", tracked: false, home: &[".kiro"], config: &["Kiro"], local: &["Programs/Kiro"] },
    Spec {
        id: "opencode",
        name: "opencode",
        tracked: false,
        home: &[".config/opencode", ".local/share/opencode"],
        config: &[],
        local: &[],
    },
    Spec { id: "qwen", name: "Qwen Code", tracked: false, home: &[".qwen"], config: &[], local: &[] },
    Spec { id: "ollama", name: "Ollama", tracked: false, home: &[".ollama"], config: &[], local: &["Ollama", "Programs/Ollama"] },
    Spec { id: "lmstudio", name: "LM Studio", tracked: false, home: &[".lmstudio", ".cache/lm-studio"], config: &["LM Studio"], local: &[] },
];

fn display_path(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rel) => format!("~/{}", rel.to_string_lossy().replace('\\', "/")),
        Err(_) => path.to_string_lossy().replace('\\', "/"),
    }
}

pub fn detect_tools_in(home: &Path, config_dir: Option<&Path>, local_dir: Option<&Path>) -> Vec<DetectedTool> {
    SPECS
        .iter()
        .map(|spec| {
            let mut candidates: Vec<PathBuf> = spec.home.iter().map(|p| home.join(p)).collect();
            if let Some(dir) = config_dir {
                candidates.extend(spec.config.iter().map(|p| dir.join(p)));
            }
            if let Some(dir) = local_dir {
                candidates.extend(spec.local.iter().map(|p| dir.join(p)));
            }
            let found = candidates.into_iter().find(|p| p.exists());
            DetectedTool {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                installed: found.is_some(),
                tracked: spec.tracked,
                found_at: found.map(|p| display_path(&p, home)),
            }
        })
        .collect()
}

pub fn detect_tools() -> Vec<DetectedTool> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let config = dirs::config_dir();
    let local = dirs::data_local_dir();
    detect_tools_in(&home, config.as_deref(), local.as_deref())
}

/// The tool a provider row belongs to (`antigravity-pro` -> `antigravity`).
pub fn tool_id_for_provider(provider_id: &str) -> &str {
    if provider_id.starts_with("antigravity") {
        "antigravity"
    } else {
        provider_id
    }
}

/// A tracked tool is polled and shown when it is installed and the user hasn't turned it off.
pub fn is_active(tools: &[DetectedTool], disabled: &[String], tool_id: &str) -> bool {
    if disabled.iter().any(|d| d == tool_id) {
        return false;
    }
    tools.iter().any(|t| t.id == tool_id && t.installed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_tools_by_folder() {
        let tmp = std::env::temp_dir().join(format!("ts-detect-{}", std::process::id()));
        let home = tmp.join("home");
        std::fs::create_dir_all(home.join(".codex")).unwrap();
        std::fs::create_dir_all(home.join(".gemini/antigravity")).unwrap();
        let tools = detect_tools_in(&home, None, None);
        let get = |id: &str| tools.iter().find(|t| t.id == id).unwrap();
        assert!(get("codex").installed);
        assert_eq!(get("codex").found_at.as_deref(), Some("~/.codex"));
        assert!(get("antigravity").installed);
        assert!(!get("claude").installed);
        // ~/.gemini/antigravity alone must not count as Gemini CLI.
        assert!(!get("gemini-cli").installed);
        assert!(is_active(&tools, &[], "codex"));
        assert!(!is_active(&tools, &["codex".into()], "codex"));
        assert!(!is_active(&tools, &[], "claude"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn maps_antigravity_models() {
        assert_eq!(tool_id_for_provider("antigravity-pro"), "antigravity");
        assert_eq!(tool_id_for_provider("claude"), "claude");
    }
}
