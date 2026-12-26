//! Git worktree collision detection for `jubit status` and `jubit doctor`.

use crate::doctor::command_for;
use crate::status::WorktreeView;
use crate::vibe::{load_vibe_toml, AgentState, LaneConfig};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Collision {
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorktree {
    pub path: PathBuf,
    pub branch: String,
    pub head: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeChanges {
    pub task: String,
    pub lane: String,
    pub files: Vec<String>,
}

pub fn parse_worktree_porcelain(text: &str) -> Vec<GitWorktree> {
    let mut out = Vec::new();
    let mut path: Option<PathBuf> = None;
    let mut branch = String::new();
    let mut head = String::new();

    let flush = |path: &mut Option<PathBuf>,
                 branch: &mut String,
                 head: &mut String,
                 out: &mut Vec<GitWorktree>| {
        if let Some(p) = path.take() {
            out.push(GitWorktree {
                path: p,
                branch: std::mem::take(branch),
                head: std::mem::take(head),
            });
        } else {
            branch.clear();
            head.clear();
        }
    };

    for line in text.lines() {
        if line.is_empty() {
            flush(&mut path, &mut branch, &mut head, &mut out);
            continue;
        }
        if let Some(rest) = line.strip_prefix("worktree ") {
            flush(&mut path, &mut branch, &mut head, &mut out);
            path = Some(PathBuf::from(rest));
        } else if let Some(rest) = line.strip_prefix("branch ") {
            branch = rest.strip_prefix("refs/heads/").unwrap_or(rest).to_string();
        } else if let Some(rest) = line.strip_prefix("HEAD ") {
            head = rest.to_string();
        } else if line == "detached" {
            branch = "(detached)".into();
        }
    }
    flush(&mut path, &mut branch, &mut head, &mut out);
    out
}

pub fn detect_collisions(
    git_worktrees: &[GitWorktree],
    fleet: &[WorktreeView],
    sessions: &[(String, PathBuf)],
) -> Vec<Collision> {
    let mut collisions = Vec::new();
    collisions.extend(overlapping_paths(git_worktrees));
    collisions.extend(duplicate_branches(git_worktrees));
    collisions.extend(duplicate_fleet_targets(fleet));
    collisions.extend(duplicate_sessions(sessions));
    collisions
}

pub fn detect_file_and_lane_collisions(
    lanes: &[LaneConfig],
    changes: &[WorktreeChanges],
) -> Vec<Collision> {
    let mut collisions = Vec::new();
    let mut by_file: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for entry in changes {
        let mut seen_foreign_lanes = BTreeSet::new();
        let own_lane = lanes.iter().find(|l| l.name == entry.lane);

        for raw_file in &entry.files {
            let file = normalize_rel_path(raw_file);
            if file.is_empty() || file.starts_with(".vibe/") || file == ".vibe" {
                continue;
            }
            by_file
                .entry(file.clone())
                .or_default()
                .push(entry.task.clone());

            if let Some(own) = own_lane {
                if !own.paths.is_empty() && !matches_any_prefix(&file, &own.paths) {
                    for other in lanes {
                        if other.name != own.name
                            && !other.paths.is_empty()
                            && matches_any_prefix(&file, &other.paths)
                        {
                            seen_foreign_lanes.insert((other.name.clone(), file.clone()));
                        }
                    }
                }
            }
        }

        for (foreign_lane, sample_file) in seen_foreign_lanes {
            collisions.push(Collision {
                kind: "cross-lane-edit".into(),
                detail: format!(
                    "worktree '{}' (lane '{}') modified '{}' owned by lane '{}'",
                    entry.task, entry.lane, sample_file, foreign_lane
                ),
            });
        }
    }

    for (file, owners) in by_file {
        if owners.len() > 1 {
            collisions.push(Collision {
                kind: "duplicate-file-edit".into(),
                detail: format!(
                    "file '{}' is modified concurrently in multiple active worktrees: {}",
                    file,
                    owners.join(", ")
                ),
            });
        }
    }

    collisions
}

fn normalize_rel_path(raw: &str) -> String {
    raw.trim()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_matches('/')
        .to_string()
}

fn matches_any_prefix(file: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| {
        let norm = normalize_rel_path(p);
        if norm.is_empty() {
            return false;
        }
        file == norm || file.starts_with(&format!("{norm}/"))
    })
}

pub fn inspect_repo(repo: &Path) -> Vec<GitWorktree> {
    let output = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo)
        .output();
    match output {
        Ok(out) if out.status.success() => {
            parse_worktree_porcelain(&String::from_utf8_lossy(&out.stdout))
        }
        _ => Vec::new(),
    }
}

pub fn inspect_changed_files(worktree: &Path) -> Vec<String> {
    let mut files = BTreeSet::new();
    if let Ok(out) = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(worktree)
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                if line.len() > 3 {
                    let raw = line[3..].trim();
                    let target = raw.rsplit_once(" -> ").map(|(_, r)| r).unwrap_or(raw);
                    let clean = normalize_rel_path(target.trim_matches('"'));
                    if !clean.is_empty() {
                        files.insert(clean);
                    }
                }
            }
        }
    }
    if let Ok(out) = Command::new("git")
        .args(["diff", "--name-only", "origin/main...HEAD"])
        .current_dir(worktree)
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let clean = normalize_rel_path(line);
                if !clean.is_empty() {
                    files.insert(clean);
                }
            }
        }
    }
    files.into_iter().collect()
}

pub fn live_tmux_sessions() -> Vec<(String, PathBuf)> {
    let output = command_for("tmux")
        .args(["list-sessions", "-F", "#{session_name}"])
        .output();
    let Ok(out) = output else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let mut sessions = Vec::new();
    for name in String::from_utf8_lossy(&out.stdout).lines() {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        if let Some(path) = tmux_session_path(name) {
            sessions.push((name.to_string(), path));
        }
    }
    sessions
}

pub fn detect_live(repo: &Path, fleet: &[WorktreeView]) -> Vec<Collision> {
    let mut collisions = detect_collisions(&inspect_repo(repo), fleet, &live_tmux_sessions());
    let lanes = load_vibe_toml(repo)
        .map(|(_, cfg)| cfg.lanes)
        .unwrap_or_default();
    let active_changes: Vec<WorktreeChanges> = fleet
        .iter()
        .filter(|wt| wt.status.state.occupies_slot())
        .filter_map(|wt| {
            let p = PathBuf::from(&wt.path);
            if !p.is_dir() {
                return None;
            }
            let files = inspect_changed_files(&p);
            if files.is_empty() {
                return None;
            }
            Some(WorktreeChanges {
                task: wt.task.clone(),
                lane: wt.status.lane.clone(),
                files,
            })
        })
        .collect();
    if !active_changes.is_empty() {
        collisions.extend(detect_file_and_lane_collisions(&lanes, &active_changes));
    }
    collisions
}

fn overlapping_paths(worktrees: &[GitWorktree]) -> Vec<Collision> {
    let mut collisions = Vec::new();
    for (i, left) in worktrees.iter().enumerate() {
        for right in worktrees.iter().skip(i + 1) {
            if paths_overlap(&left.path, &right.path) {
                collisions.push(Collision {
                    kind: "overlapping-path".into(),
                    detail: format!(
                        "worktree paths overlap: {} and {}",
                        left.path.display(),
                        right.path.display()
                    ),
                });
            }
        }
    }
    collisions
}

fn duplicate_branches(worktrees: &[GitWorktree]) -> Vec<Collision> {
    let mut by_branch: BTreeMap<&str, Vec<&GitWorktree>> = BTreeMap::new();
    for wt in worktrees {
        if wt.branch.is_empty() || wt.branch == "(detached)" {
            continue;
        }
        by_branch.entry(wt.branch.as_str()).or_default().push(wt);
    }
    let mut collisions = Vec::new();
    for (branch, group) in by_branch {
        if group.len() > 1 {
            let paths = group
                .iter()
                .map(|wt| wt.path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            collisions.push(Collision {
                kind: "duplicate-branch".into(),
                detail: format!("branch {branch} is checked out in multiple worktrees: {paths}"),
            });
        }
    }
    collisions
}

fn duplicate_fleet_targets(fleet: &[WorktreeView]) -> Vec<Collision> {
    let mut collisions = Vec::new();
    let mut by_session: BTreeMap<&str, Vec<&WorktreeView>> = BTreeMap::new();
    let mut by_path: BTreeMap<String, Vec<&WorktreeView>> = BTreeMap::new();

    for wt in fleet {
        if !wt.status.state.occupies_slot() && wt.status.state != AgentState::Ready {
            continue;
        }
        if !wt.status.tmux_session.is_empty() {
            by_session
                .entry(wt.status.tmux_session.as_str())
                .or_default()
                .push(wt);
        }
        let canon = PathBuf::from(&wt.path)
            .canonicalize()
            .unwrap_or_else(|_| PathBuf::from(&wt.path));
        by_path
            .entry(canon.display().to_string())
            .or_default()
            .push(wt);
    }

    for (session, group) in by_session {
        if group.len() > 1 {
            let tasks = group
                .iter()
                .map(|wt| wt.task.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            collisions.push(Collision {
                kind: "duplicate-session".into(),
                detail: format!(
                    "tmux session {session} is claimed by multiple fleet worktrees: {tasks}"
                ),
            });
        }
    }

    for (path, group) in by_path {
        let active: Vec<_> = group
            .iter()
            .filter(|wt| wt.status.state.occupies_slot())
            .collect();
        if active.len() > 1 {
            collisions.push(Collision {
                kind: "duplicate-worktree".into(),
                detail: format!("multiple active fleet sessions target the same worktree {path}"),
            });
        }
    }
    collisions
}

fn duplicate_sessions(sessions: &[(String, PathBuf)]) -> Vec<Collision> {
    let mut by_path: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, path) in sessions {
        if !name.starts_with("jubit-") {
            continue;
        }
        let canon = path
            .canonicalize()
            .unwrap_or_else(|_| path.clone())
            .display()
            .to_string();
        by_path.entry(canon).or_default().insert(name.clone());
    }
    let mut collisions = Vec::new();
    for (path, names) in by_path {
        if names.len() > 1 {
            collisions.push(Collision {
                kind: "duplicate-session".into(),
                detail: format!(
                    "multiple active fleet sessions target {path}: {}",
                    names.into_iter().collect::<Vec<_>>().join(", ")
                ),
            });
        }
    }
    collisions
}

pub fn paths_overlap(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    a.starts_with(b) || b.starts_with(a)
}

fn tmux_session_path(session: &str) -> Option<PathBuf> {
    let output = command_for("tmux")
        .args([
            "display-message",
            "-p",
            "-t",
            session,
            "#{pane_current_path}",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(PathBuf::from(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vibe::StatusFile;

    fn view(task: &str, path: &str, session: &str, state: AgentState) -> WorktreeView {
        WorktreeView {
            task: task.into(),
            path: path.into(),
            age: "1s".into(),
            status: StatusFile::new("claude", "ui", state, "x", "", session),
        }
    }

    #[test]
    fn porcelain_parser_reads_branch_and_path() {
        let text = "\
worktree /repo
HEAD aaa
branch refs/heads/main

worktree /repo/../wt-hud
HEAD bbb
branch refs/heads/feat/hud

worktree /tmp/detached
HEAD ccc
detached
";
        let parsed = parse_worktree_porcelain(text);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].branch, "main");
        assert_eq!(parsed[1].path, PathBuf::from("/repo/../wt-hud"));
        assert_eq!(parsed[1].branch, "feat/hud");
        assert_eq!(parsed[2].branch, "(detached)");
    }

    #[test]
    fn overlapping_paths_are_flagged() {
        let worktrees = vec![
            GitWorktree {
                path: PathBuf::from("/repo"),
                branch: "main".into(),
                head: "a".into(),
            },
            GitWorktree {
                path: PathBuf::from("/repo/nested"),
                branch: "feat/nested".into(),
                head: "b".into(),
            },
        ];
        let collisions = detect_collisions(&worktrees, &[], &[]);
        assert!(collisions.iter().any(|c| c.kind == "overlapping-path"));
        assert!(paths_overlap(Path::new("/repo"), Path::new("/repo/nested")));
        assert!(!paths_overlap(
            Path::new("/tmp/wt"),
            Path::new("/tmp/wt-hud")
        ));
    }

    #[test]
    fn duplicate_branch_and_session_are_flagged() {
        let worktrees = vec![
            GitWorktree {
                path: PathBuf::from("/a"),
                branch: "feat/hud".into(),
                head: "a".into(),
            },
            GitWorktree {
                path: PathBuf::from("/b"),
                branch: "feat/hud".into(),
                head: "b".into(),
            },
        ];
        let fleet = vec![
            view("hud", "/a", "jubit-hud", AgentState::Working),
            view("hud2", "/b", "jubit-hud", AgentState::Blocked),
        ];
        let sessions = vec![
            ("jubit-hud".into(), PathBuf::from("/same")),
            ("jubit-ui".into(), PathBuf::from("/same")),
        ];
        let collisions = detect_collisions(&worktrees, &fleet, &sessions);
        assert!(collisions.iter().any(|c| c.kind == "duplicate-branch"));
        assert!(collisions.iter().any(|c| c.kind == "duplicate-session"));
    }

    #[test]
    fn cross_lane_and_duplicate_file_edits_are_flagged() {
        let cfg = crate::vibe::parse_vibe_toml(
            r#"
[[lanes]]
name = "backend"
paths = ["src/api", "server"]

[[lanes]]
name = "ui"
paths = ["src/ui", "web"]
"#,
        )
        .unwrap();
        let changes = vec![
            WorktreeChanges {
                task: "hud".into(),
                lane: "ui".into(),
                files: vec![
                    "src/ui/button.tsx".into(),
                    "src/api/crop.rs".into(),
                    ".vibe/status.json".into(),
                ],
            },
            WorktreeChanges {
                task: "theme".into(),
                lane: "ui".into(),
                files: vec!["src/ui/button.tsx".into()],
            },
        ];
        let collisions = detect_file_and_lane_collisions(&cfg.lanes, &changes);
        assert!(collisions.iter().any(|c| c.kind == "cross-lane-edit"));
        assert!(collisions.iter().any(|c| c.kind == "duplicate-file-edit"));
    }
}
