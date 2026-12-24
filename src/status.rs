use crate::collision::{detect_live, Collision};
use crate::vibe::{parse_rfc3339, read_status, AgentState, StatusFile};
use chrono::Utc;
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct WorktreeView {
    pub task: String,
    pub path: String,
    #[serde(flatten)]
    pub status: StatusFile,
    pub age: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct StatusCounts {
    pub working: usize,
    pub blocked: usize,
    pub ready: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusReport {
    pub worktrees: Vec<WorktreeView>,
    pub counts: StatusCounts,
    #[serde(default)]
    pub collisions: Vec<Collision>,
}

pub fn default_scan_roots(explicit: Option<&Path>) -> Vec<PathBuf> {
    if let Some(root) = explicit {
        return vec![root.to_path_buf()];
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut roots = vec![cwd.clone()];
    if let Some(parent) = cwd.parent() {
        roots.push(parent.to_path_buf());
    }
    roots
}

pub fn discover(roots: &[PathBuf]) -> StatusReport {
    let mut seen = BTreeSet::new();
    let mut worktrees = Vec::new();
    for root in roots {
        collect_one(root, &mut seen, &mut worktrees);
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.starts_with("wt-") {
                    collect_one(&path, &mut seen, &mut worktrees);
                }
            }
        }
    }
    worktrees.sort_by(|a, b| a.task.cmp(&b.task));
    let mut counts = StatusCounts::default();
    for wt in &worktrees {
        match wt.status.state {
            AgentState::Working => counts.working += 1,
            AgentState::Blocked => counts.blocked += 1,
            AgentState::Ready => counts.ready += 1,
        }
    }
    let repo = roots
        .first()
        .cloned()
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    let collisions = detect_live(&repo, &worktrees);
    StatusReport {
        worktrees,
        counts,
        collisions,
    }
}

fn collect_one(path: &Path, seen: &mut BTreeSet<PathBuf>, out: &mut Vec<WorktreeView>) {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !seen.insert(canon) {
        return;
    }
    let Ok(status) = read_status(path) else {
        return;
    };
    let task = task_name(path);
    out.push(WorktreeView {
        task,
        path: path.display().to_string(),
        age: age_label(&status.updated_at),
        status,
    });
}

pub fn task_name(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "worktree".into());
    name.strip_prefix("wt-").unwrap_or(&name).to_string()
}

pub fn resolve_task_dir(roots: &[PathBuf], task: &str) -> Result<PathBuf, String> {
    let trimmed = task.strip_prefix("wt-").unwrap_or(task);
    for root in roots {
        let candidates = [
            root.join(format!("wt-{trimmed}")),
            root.join(trimmed),
            root.to_path_buf(),
        ];
        for candidate in candidates {
            if candidate.is_dir() && crate::vibe::status_path(&candidate).is_file() {
                let name = task_name(&candidate);
                if name == trimmed || candidate.ends_with(format!("wt-{trimmed}")) {
                    return Ok(candidate);
                }
            }
        }
        if root.is_dir() {
            let direct = root.join(format!("wt-{trimmed}"));
            if direct.is_dir() {
                return Ok(direct);
            }
        }
    }
    Err(format!("could not find worktree for task '{trimmed}'"))
}

pub fn age_label(updated_at: &str) -> String {
    let Some(then) = parse_rfc3339(updated_at) else {
        return updated_at.to_string();
    };
    let secs = (Utc::now() - then).num_seconds().max(0);
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m", secs / 60)
    } else if secs < 86400 {
        format!("{}h", secs / 3600)
    } else {
        format!("{}d", secs / 86400)
    }
}

pub fn render_human(report: &StatusReport) -> String {
    if report.worktrees.is_empty() {
        return "No worktrees with .vibe/status.json yet.\nStart one with: jubit wt <task>\n"
            .into();
    }
    let mut out = String::new();
    out.push_str(&format!(
        "Blocked {}   Ready {}   Working {}\n\n",
        report.counts.blocked, report.counts.ready, report.counts.working
    ));
    for wt in &report.worktrees {
        let preview = if wt.status.preview_url.is_empty() {
            String::new()
        } else {
            format!("  {}", wt.status.preview_url)
        };
        out.push_str(&format!(
            "{} {:<8}  {:<10}  {:<8}  {:<6}  {}{}\n",
            wt.status.state.emoji(),
            wt.status.state.as_str(),
            wt.task,
            wt.status.agent,
            wt.age,
            wt.status.summary,
            preview
        ));
        if !wt.status.lane.is_empty() {
            out.push_str(&format!("           lane {}\n", wt.status.lane));
        }
    }
    if !report.collisions.is_empty() {
        out.push_str("\nWorktree collisions\n-------------------\n");
        for collision in &report.collisions {
            out.push_str(&format!("! [{}] {}\n", collision.kind, collision.detail));
        }
        out.push_str("Keep one agent on one worktree and one branch. See AGENTS.md.\n");
    }
    out
}

pub fn fingerprint(report: &StatusReport) -> String {
    serde_json::to_string(report).unwrap_or_default()
}
