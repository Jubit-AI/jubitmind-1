use crate::vibe::{load_vibe_toml, AgentState, NotifyConfig, StatusFile};
use std::path::Path;
use std::time::Duration;

pub fn maybe_notify(worktree: &Path, previous: Option<AgentState>, status: &StatusFile) {
    if previous == Some(status.state) {
        return;
    }
    if !matches!(status.state, AgentState::Blocked | AgentState::Ready) {
        return;
    }
    let cfg = load_vibe_toml(worktree)
        .map(|(_, c)| c.notify)
        .unwrap_or_default();
    if cfg.provider.eq_ignore_ascii_case("none") {
        return;
    }
    let topic = std::env::var(&cfg.topic_env).unwrap_or_default();
    if topic.trim().is_empty() {
        return;
    }
    let _ = send_ntfy(&cfg, &topic, status);
}

fn send_ntfy(cfg: &NotifyConfig, topic: &str, status: &StatusFile) -> Result<(), String> {
    let url = format!(
        "{}/{}",
        cfg.server.trim_end_matches('/'),
        topic.trim_matches('/')
    );
    let title = match status.state {
        AgentState::Blocked => format!("Needs you · {}", status.lane),
        AgentState::Ready => format!("Ready · {}", status.lane),
        AgentState::Working => format!("Working · {}", status.lane),
    };
    let body = if status.summary.is_empty() {
        format!("{} is {}", status.agent, status.state.as_str())
    } else {
        status.summary.clone()
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|e| e.to_string())?;
    let _ = client
        .post(url)
        .header("Title", title)
        .header(
            "Priority",
            if status.state == AgentState::Blocked {
                "high"
            } else {
                "default"
            },
        )
        .header(
            "Tags",
            if status.state == AgentState::Blocked {
                "warning"
            } else {
                "white_check_mark"
            },
        )
        .body(body)
        .send();
    Ok(())
}
