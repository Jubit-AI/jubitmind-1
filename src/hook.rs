use crate::notify::maybe_notify;
use crate::osc::emit_osc7501;
use crate::vibe::{read_status, write_status, AgentState, StatusFile};
use serde_json::Value;
use std::io::{self, Read};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookAgent {
    Claude,
    Codex,
    Grok,
    Agy,
    OpenCode,
}

impl HookAgent {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "claude" => Ok(Self::Claude),
            "codex" => Ok(Self::Codex),
            "grok" => Ok(Self::Grok),
            "agy" | "antigravity" => Ok(Self::Agy),
            "opencode" => Ok(Self::OpenCode),
            other => Err(format!(
                "unknown agent '{other}' (use claude, codex, grok, agy, or opencode)"
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Grok => "grok",
            Self::Agy => "agy",
            Self::OpenCode => "opencode",
        }
    }
}

pub fn read_stdin_json() -> Value {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    parse_payload(&buf, None)
}

pub fn parse_payload(stdin: &str, argv_json: Option<&str>) -> Value {
    let trimmed = stdin.trim();
    if !trimmed.is_empty() {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            return v;
        }
    }
    if let Some(raw) = argv_json {
        if let Ok(v) = serde_json::from_str::<Value>(raw.trim()) {
            return v;
        }
    }
    Value::Object(Default::default())
}

pub fn map_event(agent: HookAgent, event: &str, payload: &Value) -> AgentState {
    let event_l = event.trim().to_ascii_lowercase();
    let payload_event = json_str(
        payload,
        &["hook_event_name", "hookEventName", "type", "event"],
    )
    .unwrap_or_default()
    .to_ascii_lowercase();
    let key = if event_l.is_empty() {
        payload_event
    } else {
        event_l
    };

    match agent {
        HookAgent::Claude => map_claude(&key, payload),
        HookAgent::Codex => map_codex(&key, payload),
        HookAgent::Grok => map_grok(&key, payload),
        HookAgent::Agy => map_agy(&key, payload),
        HookAgent::OpenCode => map_opencode(&key, payload),
    }
}

fn map_claude(event: &str, payload: &Value) -> AgentState {
    match event {
        "stop" => AgentState::Ready,
        "notification" => {
            let kind = json_str(payload, &["notification_type", "notificationType"])
                .unwrap_or_default()
                .to_ascii_lowercase();
            match kind.as_str() {
                "idle_prompt" | "auth_success" => AgentState::Ready,
                "permission_prompt" => AgentState::Blocked,
                _ => {
                    let msg = json_str(payload, &["message", "title"])
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if msg.contains("permission") {
                        AgentState::Blocked
                    } else if msg.contains("waiting") || msg.contains("idle") {
                        AgentState::Ready
                    } else {
                        AgentState::Blocked
                    }
                }
            }
        }
        "permissionrequest" | "permission_request" => AgentState::Blocked,
        _ => AgentState::Working,
    }
}

fn map_codex(event: &str, payload: &Value) -> AgentState {
    match event {
        "stop" | "notify" | "agent-turn-complete" => AgentState::Ready,
        "permissionrequest" | "permission_request" => AgentState::Blocked,
        _ => {
            let ty = json_str(payload, &["type"]).unwrap_or_default();
            if ty == "agent-turn-complete" {
                AgentState::Ready
            } else if ty.contains("approval") || ty.contains("permission") {
                AgentState::Blocked
            } else {
                AgentState::Working
            }
        }
    }
}

fn map_grok(event: &str, payload: &Value) -> AgentState {
    match event {
        "stop" => AgentState::Ready,
        "notification" => {
            let kind = json_str(
                payload,
                &["notification_type", "notificationType", "matcher", "kind"],
            )
            .unwrap_or_default()
            .to_ascii_lowercase();
            match kind.as_str() {
                "idle_prompt" | "task_complete" => AgentState::Ready,
                "permission_prompt" => AgentState::Blocked,
                _ => AgentState::Blocked,
            }
        }
        _ => AgentState::Working,
    }
}

fn map_agy(event: &str, payload: &Value) -> AgentState {
    match event {
        "stop" => {
            if payload.get("fullyIdle").and_then(|v| v.as_bool()) == Some(false) {
                AgentState::Working
            } else {
                AgentState::Ready
            }
        }
        _ => AgentState::Working,
    }
}

fn map_opencode(event: &str, payload: &Value) -> AgentState {
    let ty = json_str(payload, &["type"]).unwrap_or_else(|| event.to_string());
    match ty.as_str() {
        "session.idle" | "session.execution.succeeded" => AgentState::Ready,
        "permission.asked" => AgentState::Blocked,
        _ => match event {
            "session.idle" | "session.execution.succeeded" => AgentState::Ready,
            "permission.asked" => AgentState::Blocked,
            _ => AgentState::Working,
        },
    }
}

pub fn summary_from_payload(event: &str, payload: &Value, state: AgentState) -> String {
    json_str(
        payload,
        &[
            "summary",
            "message",
            "title",
            "last_assistant_message",
            "lastAssistantMessage",
            "last-assistant-message",
            "reason",
            "error",
        ],
    )
    .filter(|s| !s.trim().is_empty())
    .unwrap_or_else(|| match state {
        AgentState::Working => format!("{event}: working"),
        AgentState::Blocked => format!("{event}: needs you"),
        AgentState::Ready => format!("{event}: ready to preview"),
    })
}

pub fn apply_hook(
    worktree: &Path,
    agent: HookAgent,
    event: &str,
    payload: &Value,
) -> Result<StatusFile, String> {
    let previous = read_status(worktree).ok();
    let state = map_event(agent, event, payload);
    let mut status = previous.clone().unwrap_or_else(|| {
        StatusFile::new(
            agent.as_str(),
            "",
            AgentState::Working,
            "",
            "",
            crate::tmux::session_name(
                worktree
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("task")
                    .trim_start_matches("wt-"),
            ),
        )
    });
    let prev_state = previous.as_ref().map(|s| s.state);
    status.agent = agent.as_str().into();
    status.state = state;
    status.summary = summary_from_payload(event, payload, state);
    status.touch();
    write_status(worktree, &status)?;
    emit_osc7501(status.state, "jubit", &status.summary);
    maybe_notify(worktree, prev_state, &status);
    Ok(status)
}

fn json_str(payload: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(v) = payload.get(*key) {
            if let Some(s) = v.as_str() {
                return Some(s.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_stdin_is_ok() {
        let v = parse_payload("", None);
        assert!(v.as_object().unwrap().is_empty());
        let v = parse_payload("   ", Some("not-json"));
        assert!(v.as_object().unwrap().is_empty());
    }

    #[test]
    fn claude_adapter() {
        assert_eq!(
            map_event(HookAgent::Claude, "Stop", &json!({})),
            AgentState::Ready
        );
        assert_eq!(
            map_event(
                HookAgent::Claude,
                "Notification",
                &json!({"notification_type":"permission_prompt"})
            ),
            AgentState::Blocked
        );
        assert_eq!(
            map_event(
                HookAgent::Claude,
                "Notification",
                &json!({"notification_type":"idle_prompt"})
            ),
            AgentState::Ready
        );
    }

    #[test]
    fn codex_adapter() {
        assert_eq!(
            map_event(
                HookAgent::Codex,
                "notify",
                &json!({"type":"agent-turn-complete"})
            ),
            AgentState::Ready
        );
        assert_eq!(
            map_event(HookAgent::Codex, "Stop", &json!({})),
            AgentState::Ready
        );
        assert_eq!(
            map_event(HookAgent::Codex, "PermissionRequest", &json!({})),
            AgentState::Blocked
        );
    }

    #[test]
    fn grok_adapter() {
        assert_eq!(
            map_event(HookAgent::Grok, "Stop", &json!({})),
            AgentState::Ready
        );
        assert_eq!(
            map_event(
                HookAgent::Grok,
                "Notification",
                &json!({"notificationType":"permission_prompt"})
            ),
            AgentState::Blocked
        );
    }

    #[test]
    fn agy_adapter() {
        assert_eq!(
            map_event(HookAgent::Agy, "Stop", &json!({"fullyIdle": true})),
            AgentState::Ready
        );
        assert_eq!(
            map_event(HookAgent::Agy, "Stop", &json!({"fullyIdle": false})),
            AgentState::Working
        );
    }

    #[test]
    fn opencode_adapter() {
        assert_eq!(
            map_event(
                HookAgent::OpenCode,
                "session.idle",
                &json!({"type":"session.idle"})
            ),
            AgentState::Ready
        );
        assert_eq!(
            map_event(
                HookAgent::OpenCode,
                "permission.asked",
                &json!({"type":"permission.asked"})
            ),
            AgentState::Blocked
        );
        assert_eq!(
            map_event(
                HookAgent::OpenCode,
                "session.execution.succeeded",
                &json!({"type":"session.execution.succeeded"})
            ),
            AgentState::Ready
        );
    }

    #[test]
    fn argv_json_used_when_stdin_empty() {
        let v = parse_payload("", Some(r#"{"type":"agent-turn-complete"}"#));
        assert_eq!(v["type"], "agent-turn-complete");
    }
}
