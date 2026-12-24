use crate::status::{default_scan_roots, discover};
use crate::tmux::{agent_command, session_name, start_detached};
use crate::vibe::{find_lane, load_vibe_toml, write_status, AgentState, StatusFile, VibeConfig};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct WtRequest {
    pub task: String,
    pub agent: Option<String>,
    pub lane: Option<String>,
    pub base: String,
    pub launch: bool,
}

pub fn sanitize_task(task: &str) -> Result<String, String> {
    let task = task.trim();
    if task.is_empty() {
        return Err("task name is empty".into());
    }
    if task.contains('/') || task.contains('\\') || task.contains("..") {
        return Err("task name cannot contain path separators".into());
    }
    if !task
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("task name may only use letters, numbers, '-' and '_'".into());
    }
    Ok(task.to_string())
}

pub fn enforce_slots(cfg: &VibeConfig, lane_name: &str, scan_root: &Path) -> Result<(), String> {
    let Some(lane) = find_lane(cfg, lane_name) else {
        return Ok(());
    };
    let report = discover(&[scan_root.to_path_buf()]);
    let used = report
        .worktrees
        .iter()
        .filter(|wt| wt.status.lane == lane_name && wt.status.state.occupies_slot())
        .count() as u32;
    if used >= lane.max_slots {
        return Err(format!(
            "lane '{lane_name}' is full ({used}/{} slots). Finish or free a worktree first.",
            lane.max_slots
        ));
    }
    Ok(())
}

pub fn create_worktree(req: &WtRequest) -> Result<PathBuf, String> {
    let task = sanitize_task(&req.task)?;
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let cfg = load_vibe_toml(&cwd).map(|(_, c)| c);
    let lane_name = req
        .lane
        .clone()
        .or_else(|| {
            cfg.as_ref()
                .and_then(|c| c.lanes.first().map(|l| l.name.clone()))
        })
        .unwrap_or_else(|| "default".into());
    let agent = req
        .agent
        .clone()
        .or_else(|| {
            cfg.as_ref()
                .and_then(|c| find_lane(c, &lane_name).map(|l| l.agent.clone()))
                .filter(|a| !a.is_empty())
        })
        .unwrap_or_else(|| "claude".into());

    let parent = cwd
        .parent()
        .ok_or_else(|| "cannot find parent directory for worktree".to_string())?
        .to_path_buf();

    if let Some(cfg) = cfg.as_ref() {
        enforce_slots(cfg, &lane_name, &parent)?;
    }

    let dest = parent.join(format!("wt-{task}"));
    if dest.exists() {
        return Err(format!("{} already exists", dest.display()));
    }

    let fetch = Command::new("git")
        .args(["fetch"])
        .current_dir(&cwd)
        .status()
        .map_err(|e| format!("git fetch failed: {e}"))?;
    if !fetch.success() {
        return Err("git fetch failed".into());
    }

    let branch = format!("feat/{task}");
    let add = Command::new("git")
        .args([
            "worktree",
            "add",
            dest.to_str().unwrap_or(""),
            "-b",
            &branch,
            &req.base,
        ])
        .current_dir(&cwd)
        .status()
        .map_err(|e| format!("git worktree add failed: {e}"))?;
    if !add.success() {
        return Err(format!(
            "git worktree add failed for {} from {}",
            dest.display(),
            req.base
        ));
    }

    let preview = cfg
        .as_ref()
        .map(|c| c.project.preview_url.clone())
        .unwrap_or_default();
    let session = session_name(&task);
    let status = StatusFile::new(
        &agent,
        &lane_name,
        AgentState::Working,
        format!("Started {branch}"),
        preview,
        &session,
    );
    write_status(&dest, &status)?;

    if let Some(setup_cmd) = cfg
        .as_ref()
        .map(|c| c.project.setup_cmd.trim())
        .filter(|s| !s.is_empty())
    {
        let mut cmd = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.args(["/C", setup_cmd]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", setup_cmd]);
            c
        };
        let ran = cmd
            .current_dir(&dest)
            .status()
            .map_err(|e| format!("project.setup_cmd failed to start: {e}"))?;
        if !ran.success() {
            return Err(format!(
                "project.setup_cmd failed in {}: {setup_cmd}",
                dest.display()
            ));
        }
    }

    if req.launch {
        start_detached(&session, &dest, &agent_command(&agent))?;
    }
    Ok(dest)
}

pub fn scan_root_for_slots() -> PathBuf {
    default_scan_roots(None)
        .into_iter()
        .nth(1)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vibe::{write_status, AgentState, StatusFile};

    #[test]
    fn slot_limit_blocks_when_full() {
        let root = tempfile::tempdir().unwrap();
        let busy = root.path().join("wt-one");
        std::fs::create_dir_all(&busy).unwrap();
        write_status(
            &busy,
            &StatusFile::new("claude", "ui", AgentState::Working, "busy", "", "jubit-one"),
        )
        .unwrap();
        let cfg = crate::vibe::parse_vibe_toml(
            r#"
[[lanes]]
name = "ui"
agent = "claude"
paths = ["src"]
max_slots = 1
"#,
        )
        .unwrap();
        let err = enforce_slots(&cfg, "ui", root.path()).unwrap_err();
        assert!(err.contains("full"));
    }

    #[test]
    fn ready_worktree_does_not_occupy_slot() {
        let root = tempfile::tempdir().unwrap();
        let done = root.path().join("wt-done");
        std::fs::create_dir_all(&done).unwrap();
        write_status(
            &done,
            &StatusFile::new("claude", "ui", AgentState::Ready, "done", "", "jubit-done"),
        )
        .unwrap();
        let cfg = crate::vibe::parse_vibe_toml(
            r#"
[[lanes]]
name = "ui"
max_slots = 1
"#,
        )
        .unwrap();
        enforce_slots(&cfg, "ui", root.path()).unwrap();
    }

    #[test]
    fn rejects_path_task_names() {
        assert!(sanitize_task("../x").is_err());
        assert!(sanitize_task("hud").is_ok());
    }
}
