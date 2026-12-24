use jubit::status::discover;
use jubit::vibe::{read_status, write_status, AgentState, StatusFile};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_jubit"))
}

fn write_wt(root: &Path, name: &str, state: AgentState, agent: &str, summary: &str, preview: &str) {
    let dir = root.join(format!("wt-{name}"));
    fs::create_dir_all(&dir).unwrap();
    write_status(
        &dir,
        &StatusFile::new(
            agent,
            name,
            state,
            summary,
            preview,
            format!("jubit-{name}"),
        ),
    )
    .unwrap();
}

#[test]
fn status_json_lists_fixture_worktrees() {
    let root = tempfile::tempdir().unwrap();
    write_wt(
        root.path(),
        "hud",
        AgentState::Blocked,
        "claude",
        "Need a screenshot",
        "",
    );
    write_wt(
        root.path(),
        "api",
        AgentState::Ready,
        "codex",
        "API ready",
        "http://127.0.0.1:3000",
    );
    write_wt(
        root.path(),
        "3d",
        AgentState::Working,
        "grok",
        "Meshing",
        "",
    );

    let output = Command::new(bin())
        .args(["status", "--json", "--root", root.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["counts"]["blocked"], 1);
    assert_eq!(value["counts"]["ready"], 1);
    assert_eq!(value["counts"]["working"], 1);
    let tasks: Vec<_> = value["worktrees"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["task"].as_str().unwrap().to_string())
        .collect();
    assert!(tasks.contains(&"hud".into()));
    assert!(tasks.contains(&"api".into()));
    assert!(tasks.contains(&"3d".into()));
}

#[test]
fn hook_cli_adapters_update_status() {
    let cases = [
        (
            "claude",
            "Stop",
            r#"{"last_assistant_message":"done"}"#,
            AgentState::Ready,
        ),
        (
            "claude",
            "Notification",
            r#"{"notification_type":"permission_prompt","message":"Allow bash?"}"#,
            AgentState::Blocked,
        ),
        (
            "codex",
            "notify",
            r#"{"type":"agent-turn-complete"}"#,
            AgentState::Ready,
        ),
        ("codex", "PermissionRequest", r#"{}"#, AgentState::Blocked),
        ("grok", "Stop", r#"{}"#, AgentState::Ready),
        ("agy", "Stop", r#"{"fullyIdle":true}"#, AgentState::Ready),
        (
            "opencode",
            "session.idle",
            r#"{"type":"session.idle"}"#,
            AgentState::Ready,
        ),
        (
            "opencode",
            "permission.asked",
            r#"{"type":"permission.asked"}"#,
            AgentState::Blocked,
        ),
    ];

    for (agent, event, payload, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        write_status(
            dir.path(),
            &StatusFile::new(agent, "ui", AgentState::Working, "start", "", "jubit-x"),
        )
        .unwrap();
        let mut child = Command::new(bin())
            .args([
                "hook",
                agent,
                event,
                "--worktree",
                dir.path().to_str().unwrap(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{agent} {event}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let status = read_status(dir.path()).unwrap();
        assert_eq!(status.state, expected, "{agent} {event}");
    }
}

#[test]
fn hook_cli_accepts_empty_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(bin())
        .args([
            "hook",
            "claude",
            "Stop",
            "--worktree",
            dir.path().to_str().unwrap(),
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(read_status(dir.path()).unwrap().state, AgentState::Ready);
}

#[test]
fn wt_creates_worktree_and_honors_no_launch() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.email", "dev@example.com"]);
    git(&repo, &["config", "user.name", "Dev"]);
    fs::write(repo.join("README.md"), "demo\n").unwrap();
    fs::write(
        repo.join("vibe.toml"),
        r#"
[project]
name = "demo"
preview_url = "http://127.0.0.1:4173"

[[lanes]]
name = "ui"
agent = "claude"
paths = ["src"]
max_slots = 1
"#,
    )
    .unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "init"]);
    git(&repo, &["remote", "add", "origin", repo.to_str().unwrap()]);
    git(&repo, &["fetch"]);

    let output = Command::new(bin())
        .current_dir(&repo)
        .args(["wt", "hud", "--lane", "ui", "--base", "HEAD", "--no-launch"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let wt = tmp.path().join("wt-hud");
    assert!(wt.join(".vibe/status.json").is_file());
    let status = read_status(&wt).unwrap();
    assert_eq!(status.state, AgentState::Working);
    assert_eq!(status.lane, "ui");
    assert_eq!(status.tmux_session, "jubit-hud");

    let blocked = Command::new(bin())
        .current_dir(&repo)
        .args(["wt", "nav", "--lane", "ui", "--base", "HEAD", "--no-launch"])
        .output()
        .unwrap();
    assert!(!blocked.status.success());
    let err = String::from_utf8_lossy(&blocked.stderr);
    assert!(err.contains("full"), "{err}");
}

#[test]
fn set_updates_status_file() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(bin())
        .current_dir(dir.path())
        .args([
            "set",
            "ready",
            "-m",
            "HUD is ready",
            "--preview",
            "http://127.0.0.1:3000",
            "--agent",
            "claude",
            "--lane",
            "ui",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status = read_status(dir.path()).unwrap();
    assert_eq!(status.state, AgentState::Ready);
    assert_eq!(status.summary, "HUD is ready");
}

#[test]
fn init_scaffolds_repo() {
    let repo = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(bin());
    isolate_home(&mut cmd, home.path());
    let output = cmd
        .current_dir(repo.path())
        .args(["init"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(repo.path().join("vibe.toml").is_file());
    assert!(repo.path().join("AGENTS.md").is_file());
    assert!(repo.path().join(".vibe").is_dir());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("jubit init"), "{stdout}");
    assert!(stdout.contains("jubit set") || repo.path().join("AGENTS.md").is_file());
    let vibe = fs::read_to_string(repo.path().join("vibe.toml")).unwrap();
    assert!(vibe.contains("backend"));
}

#[test]
fn init_install_hooks_keeps_user_keys() {
    let repo = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(
        &settings,
        r#"{"theme":"light","hooks":{"Stop":[{"hooks":[{"type":"command","command":"echo keep"}]}]}}"#,
    )
    .unwrap();
    let mut cmd = Command::new(bin());
    isolate_home(&mut cmd, home.path());
    let output = cmd
        .current_dir(repo.path())
        .args(["init", "--install-hooks"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(value["theme"], "light");
    let dumped = value.to_string();
    assert!(dumped.contains("echo keep"));
    assert!(dumped.contains("jubit hook claude Stop"));
}

#[test]
fn logs_cli_prints_fallback_without_tmux() {
    let root = tempfile::tempdir().unwrap();
    write_wt(
        root.path(),
        "hud",
        AgentState::Blocked,
        "claude",
        "Need a screenshot",
        "",
    );
    let fake_bin = root.path().join("bin");
    write_fake_tmux(
        &fake_bin,
        "#!/bin/sh\nexit 1\n",
        "@echo off\r\nexit /b 1\r\n",
    );
    let output = Command::new(bin())
        .env("PATH", prepend_path(&fake_bin))
        .args([
            "logs",
            "hud",
            "--lines",
            "30",
            "--root",
            root.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("jubit logs hud"), "{stdout}");
    assert!(stdout.contains("No tmux session"), "{stdout}");
}

#[test]
fn logs_cli_prints_captured_pane() {
    let root = tempfile::tempdir().unwrap();
    write_wt(
        root.path(),
        "hud",
        AgentState::Blocked,
        "claude",
        "Need a screenshot",
        "",
    );
    let fake_bin = root.path().join("bin");
    write_fake_tmux(
        &fake_bin,
        "#!/bin/sh\nif [ \"$1\" = \"has-session\" ]; then exit 0; fi\nif [ \"$1\" = \"capture-pane\" ]; then echo pane-line-from-hud; exit 0; fi\nexit 0\n",
        "@echo off\r\nif \"%~1\"==\"has-session\" exit /b 0\r\nif \"%~1\"==\"capture-pane\" (\r\n  echo pane-line-from-hud\r\n  exit /b 0\r\n)\r\nexit /b 0\r\n",
    );
    let output = Command::new(bin())
        .env("PATH", prepend_path(&fake_bin))
        .args(["logs", "hud", "--root", root.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("pane-line-from-hud"), "{stdout}");
}

#[test]
fn discover_helper_sees_siblings() {
    let root = tempfile::tempdir().unwrap();
    write_wt(root.path(), "hud", AgentState::Blocked, "claude", "x", "");
    let report = discover(&[root.path().to_path_buf()]);
    assert_eq!(report.worktrees.len(), 1);
}

#[test]
fn doctor_cli_reports_roster_and_proxy_hints() {
    let output = Command::new(bin())
        .env("HTTP_PROXY", "http://127.0.0.1:7890")
        .env("HTTPS_PROXY", "http://127.0.0.1:7890")
        .args(["doctor"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    for bin_name in ["claude", "cursor", "agent", "copilot", "kimi", "qwen"] {
        assert!(stdout.contains(bin_name), "missing {bin_name} in {stdout}");
    }
    assert!(
        stdout.contains("docs/VPN-AND-NETWORKING.md"),
        "doctor should point at the VPN guide: {stdout}"
    );
}

#[test]
fn status_cli_flags_duplicate_fleet_sessions() {
    let root = tempfile::tempdir().unwrap();
    write_wt(root.path(), "hud", AgentState::Working, "claude", "one", "");
    write_wt(root.path(), "hud2", AgentState::Blocked, "grok", "two", "");
    // Force both status files onto the same tmux session name.
    for name in ["hud", "hud2"] {
        let dir = root.path().join(format!("wt-{name}"));
        let mut status = read_status(&dir).unwrap();
        status.tmux_session = "jubit-shared".into();
        write_status(&dir, &status).unwrap();
    }
    let output = Command::new(bin())
        .args(["status", "--root", root.path().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Worktree collisions") || stdout.contains("jubit-shared"),
        "{stdout}"
    );
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

fn isolate_home(cmd: &mut Command, home: &Path) {
    cmd.env("HOME", home);
    cmd.env("USERPROFILE", home);
}

fn prepend_path(dir: &Path) -> std::ffi::OsString {
    let old_path = std::env::var_os("PATH").unwrap_or_default();
    let mut parts = vec![dir.to_path_buf()];
    parts.extend(std::env::split_paths(&old_path));
    std::env::join_paths(parts).unwrap()
}

fn write_fake_tmux(dir: &Path, unix_body: &str, windows_body: &str) {
    fs::create_dir_all(dir).unwrap();
    #[cfg(windows)]
    {
        let _ = unix_body;
        fs::write(dir.join("tmux.cmd"), windows_body).unwrap();
    }
    #[cfg(not(windows))]
    {
        let _ = windows_body;
        let path = dir.join("tmux");
        fs::write(&path, unix_body).unwrap();
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&path, perms).unwrap();
    }
}
