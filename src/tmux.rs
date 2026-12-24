use std::path::Path;
use std::process::{Command, Stdio};

pub fn session_name(task: &str) -> String {
    format!("jubit-{task}")
}

pub fn has_session(name: &str) -> bool {
    Command::new("tmux")
        .args(["has-session", "-t", name])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn start_detached(session: &str, cwd: &Path, command: &str) -> Result<(), String> {
    if has_session(session) {
        return Ok(());
    }
    let status = Command::new("tmux")
        .args([
            "new-session",
            "-d",
            "-s",
            session,
            "-c",
            &cwd.display().to_string(),
            command,
        ])
        .status()
        .map_err(|e| format!("tmux is required to launch agents: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("failed to start tmux session {session}"))
    }
}

pub fn capture_pane(session: &str, lines: usize) -> Result<String, String> {
    if !has_session(session) {
        return Err(format!(
            "No tmux session '{session}' is running. Start the agent with `jubit wt`, or attach later. Nothing to peek yet."
        ));
    }
    let start = format!("-{}", lines.max(1));
    let output = Command::new("tmux")
        .args(["capture-pane", "-p", "-t", session, "-S", &start])
        .output()
        .map_err(|e| format!("tmux capture-pane failed: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "could not capture tmux pane for {session}: {}",
            err.trim()
        ));
    }
    Ok(trim_pane_text(&String::from_utf8_lossy(&output.stdout)))
}

fn trim_pane_text(raw: &str) -> String {
    let trimmed = raw.trim_end_matches(['\n', '\r', ' ', '\t']);
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}

pub fn send_reply(session: &str, message: &str) -> Result<(), String> {
    if !has_session(session) {
        return Err(format!("tmux session '{session}' is not running"));
    }
    let status = Command::new("tmux")
        .args(["send-keys", "-t", session, "-l", "--", message])
        .status()
        .map_err(|e| format!("tmux send-keys failed: {e}"))?;
    if !status.success() {
        return Err(format!("could not type into tmux session {session}"));
    }
    let enter = Command::new("tmux")
        .args(["send-keys", "-t", session, "Enter"])
        .status()
        .map_err(|e| format!("tmux send-keys Enter failed: {e}"))?;
    if enter.success() {
        Ok(())
    } else {
        Err(format!("could not send Enter to tmux session {session}"))
    }
}

pub fn agent_command(agent: &str) -> String {
    match agent {
        "claude" => "claude".into(),
        "codex" => "codex".into(),
        "grok" => "grok".into(),
        "agy" => "agy".into(),
        "opencode" => "opencode".into(),
        other if !other.is_empty() => other.into(),
        _ => "claude".into(),
    }
}
