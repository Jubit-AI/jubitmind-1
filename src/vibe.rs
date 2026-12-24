use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentState {
    Working,
    Blocked,
    Ready,
}

impl AgentState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Blocked => "blocked",
            Self::Ready => "ready",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "working" => Ok(Self::Working),
            "blocked" => Ok(Self::Blocked),
            "ready" => Ok(Self::Ready),
            other => Err(format!(
                "unknown state '{other}' (use working, blocked, or ready)"
            )),
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Self::Working => "⚙️",
            Self::Blocked => "🟡",
            Self::Ready => "🟢",
        }
    }

    pub fn occupies_slot(self) -> bool {
        matches!(self, Self::Working | Self::Blocked)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusFile {
    pub v: u32,
    pub agent: String,
    pub lane: String,
    pub state: AgentState,
    pub summary: String,
    #[serde(default)]
    pub preview_url: String,
    #[serde(default)]
    pub tmux_session: String,
    pub updated_at: String,
}

impl StatusFile {
    pub fn new(
        agent: impl Into<String>,
        lane: impl Into<String>,
        state: AgentState,
        summary: impl Into<String>,
        preview_url: impl Into<String>,
        tmux_session: impl Into<String>,
    ) -> Self {
        Self {
            v: 1,
            agent: agent.into(),
            lane: lane.into(),
            state,
            summary: summary.into(),
            preview_url: preview_url.into(),
            tmux_session: tmux_session.into(),
            updated_at: now_rfc3339(),
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = now_rfc3339();
        self.v = 1;
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct VibeConfig {
    #[serde(default)]
    pub project: ProjectConfig,
    #[serde(default)]
    pub notify: NotifyConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
    #[serde(default)]
    pub lanes: Vec<LaneConfig>,
}

/// Optional CLI roster. Empty lists mean "use the built-in jubit roster".
#[derive(Debug, Clone, Deserialize, Default)]
pub struct ToolsConfig {
    #[serde(default)]
    pub core: Vec<String>,
    #[serde(default)]
    pub extra: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ProjectConfig {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub preview_url: String,
    #[serde(default)]
    pub setup_cmd: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotifyConfig {
    #[serde(default = "default_provider")]
    pub provider: String,
    #[serde(default = "default_topic_env")]
    pub topic_env: String,
    #[serde(default = "default_server")]
    pub server: String,
}

impl Default for NotifyConfig {
    fn default() -> Self {
        Self {
            provider: default_provider(),
            topic_env: default_topic_env(),
            server: default_server(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LaneConfig {
    pub name: String,
    #[serde(default)]
    pub agent: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default = "default_slots")]
    pub max_slots: u32,
}

fn default_provider() -> String {
    "ntfy".into()
}
fn default_topic_env() -> String {
    "JUBIT_NTFY_TOPIC".into()
}
fn default_server() -> String {
    "https://ntfy.sh".into()
}
fn default_slots() -> u32 {
    1
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub fn parse_rfc3339(raw: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

pub fn load_vibe_toml(start: &Path) -> Option<(PathBuf, VibeConfig)> {
    let mut dir = start.to_path_buf();
    loop {
        let candidate = dir.join("vibe.toml");
        if candidate.is_file() {
            let text = fs::read_to_string(&candidate).ok()?;
            let cfg: VibeConfig = toml::from_str(&text).ok()?;
            return Some((candidate, cfg));
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub fn parse_vibe_toml(text: &str) -> Result<VibeConfig, String> {
    toml::from_str(text).map_err(|e| format!("invalid vibe.toml: {e}"))
}

pub fn status_path(worktree: &Path) -> PathBuf {
    worktree.join(".vibe").join("status.json")
}

pub fn read_status(worktree: &Path) -> Result<StatusFile, String> {
    let path = status_path(worktree);
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub fn write_status(worktree: &Path, status: &StatusFile) -> Result<(), String> {
    let dir = worktree.join(".vibe");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let path = status_path(worktree);
    let text = serde_json::to_string_pretty(status).map_err(|e| e.to_string())?;
    fs::write(&path, format!("{text}\n"))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

pub fn find_lane<'a>(cfg: &'a VibeConfig, name: &str) -> Option<&'a LaneConfig> {
    cfg.lanes.iter().find(|lane| lane.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example_vibe_toml() {
        let text = r#"
[project]
name = "demo"
preview_url = "http://127.0.0.1:3000"

[notify]
provider = "ntfy"
topic_env = "JUBIT_NTFY_TOPIC"
server = "https://ntfy.sh"

[[lanes]]
name = "ui"
agent = "claude"
paths = ["src/ui"]
max_slots = 2
"#;
        let cfg = parse_vibe_toml(text).unwrap();
        assert_eq!(cfg.project.name, "demo");
        assert_eq!(cfg.notify.provider, "ntfy");
        assert_eq!(cfg.lanes.len(), 1);
        assert_eq!(cfg.lanes[0].max_slots, 2);
        assert_eq!(cfg.lanes[0].agent, "claude");
        assert!(cfg.tools.core.is_empty());
    }

    #[test]
    fn parse_tools_roster() {
        let cfg = parse_vibe_toml(
            r#"
[tools]
core = ["claude", "codex", "grok", "cursor", "agent", "agy", "opencode"]
extra = ["copilot", "deepseek", "hermes", "cline", "kimi", "qwen"]
"#,
        )
        .unwrap();
        assert!(cfg.tools.core.contains(&"agent".into()));
        assert!(cfg.tools.extra.contains(&"qwen".into()));
        assert!(!cfg.tools.extra.iter().any(|name| name.contains("KEY")));
    }

    #[test]
    fn status_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let status = StatusFile::new(
            "claude",
            "ui",
            AgentState::Blocked,
            "Need a screenshot",
            "http://127.0.0.1:3000",
            "jubit-hud",
        );
        write_status(dir.path(), &status).unwrap();
        let loaded = read_status(dir.path()).unwrap();
        assert_eq!(loaded.v, 1);
        assert_eq!(loaded.agent, "claude");
        assert_eq!(loaded.lane, "ui");
        assert_eq!(loaded.state, AgentState::Blocked);
        assert_eq!(loaded.summary, "Need a screenshot");
        assert_eq!(loaded.preview_url, "http://127.0.0.1:3000");
        assert_eq!(loaded.tmux_session, "jubit-hud");
        assert!(!loaded.updated_at.is_empty());
    }
}
