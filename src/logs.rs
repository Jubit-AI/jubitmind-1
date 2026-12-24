use crate::status::{default_scan_roots, resolve_task_dir};
use crate::tmux::{capture_pane, session_name};
use crate::vibe::read_status;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct LogPeek {
    pub ok: bool,
    pub task: String,
    pub session: String,
    pub lines: usize,
    pub missing: bool,
    pub text: String,
}

pub fn peek_logs(roots: &[PathBuf], task: &str, lines: usize) -> Result<LogPeek, String> {
    let lines = lines.clamp(1, 400);
    let dir = resolve_task_dir(roots, task).ok();
    let session = session_for_task(dir.as_deref(), task);
    let trimmed = task.trim_start_matches("wt-").to_string();
    match capture_pane(&session, lines) {
        Ok(text) => Ok(LogPeek {
            ok: true,
            task: trimmed,
            session,
            lines,
            missing: false,
            text,
        }),
        Err(message) => Ok(LogPeek {
            ok: true,
            task: trimmed,
            session,
            lines,
            missing: true,
            text: message,
        }),
    }
}

pub fn peek_logs_default(root: Option<&Path>, task: &str, lines: usize) -> Result<LogPeek, String> {
    let roots = default_scan_roots(root);
    peek_logs(&roots, task, lines)
}

fn session_for_task(dir: Option<&Path>, task: &str) -> String {
    if let Some(dir) = dir {
        if let Ok(status) = read_status(dir) {
            if !status.tmux_session.trim().is_empty() {
                return status.tmux_session;
            }
        }
    }
    session_name(task.trim_start_matches("wt-"))
}

pub fn render_human(peek: &LogPeek) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "jubit logs {}  session {}  last {} lines\n",
        peek.task, peek.session, peek.lines
    ));
    out.push_str("----------------------------------------\n");
    if peek.text.trim().is_empty() {
        out.push_str("(pane is empty)\n");
    } else {
        out.push_str(peek.text.trim_end());
        out.push('\n');
    }
    out
}
