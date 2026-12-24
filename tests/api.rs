use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use jubit::serve::{router, AppState};
use jubit::vibe::{write_status, AgentState, StatusFile};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use tower::ServiceExt;

fn fixture_root() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    write_named(root.path(), "hud", AgentState::Blocked, "Need a crop");
    write_named(root.path(), "api", AgentState::Ready, "Ship it");
    write_named(root.path(), "3d", AgentState::Working, "Baking lights");
    root
}

fn write_named(root: &Path, name: &str, state: AgentState, summary: &str) {
    let dir = root.join(format!("wt-{name}"));
    fs::create_dir_all(&dir).unwrap();
    write_status(
        &dir,
        &StatusFile::new(
            "claude",
            name,
            state,
            summary,
            "http://127.0.0.1:3000",
            format!("jubit-{name}"),
        ),
    )
    .unwrap();
}

fn app(root: &Path) -> axum::Router {
    let (tx, _) = tokio::sync::broadcast::channel(8);
    router(AppState {
        roots: vec![root.to_path_buf()],
        tx,
    })
}

fn tmux_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

fn unique_session(prefix: &str) -> String {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    )
}

fn tmux_output(args: &[&str]) -> std::io::Result<std::process::Output> {
    jubit::doctor::command_for("tmux").args(args).output()
}

fn kill_tmux_session(session: &str) {
    let _ = tmux_output(&["kill-session", "-t", session]);
}

fn start_tmux_session(session: &str, command: &[&str]) -> Result<(), String> {
    let mut last_err = String::from("tmux new-session failed");
    for attempt in 0..10 {
        let mut args = vec!["new-session", "-d", "-s", session];
        args.extend_from_slice(command);
        match tmux_output(&args) {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                last_err = String::from_utf8_lossy(&output.stderr).trim().to_string();
                if last_err.is_empty() {
                    last_err = format!("tmux new-session exited {}", output.status);
                }
                if last_err.contains("duplicate session") {
                    kill_tmux_session(session);
                }
            }
            Err(err) => {
                last_err = err.to_string();
                if err.kind() == std::io::ErrorKind::NotFound {
                    return Err(last_err);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(40 * (attempt as u64 + 1)));
    }
    Err(last_err)
}

fn tmux_can_start_session() -> bool {
    let session = unique_session("jubit-probe");
    let ok = start_tmux_session(&session, &[]).is_ok();
    if ok {
        kill_tmux_session(&session);
    }
    ok
}

fn skip_without_tmux() -> bool {
    if tmux_can_start_session() {
        false
    } else {
        eprintln!("skipping: tmux is not available to start a session");
        true
    }
}

fn pane_hold_command() -> [&'static str; 3] {
    #[cfg(windows)]
    {
        [
            "cmd",
            "/C",
            "echo Allow bash for src/ui?& echo waiting on permission& timeout /t 30 /nobreak >nul",
        ]
    }
    #[cfg(not(windows))]
    {
        [
            "sh",
            "-c",
            "echo 'Allow bash for src/ui?'; echo 'waiting on permission'; sleep 30",
        ]
    }
}

#[tokio::test]
async fn health_ok() {
    let root = fixture_root();
    let response = app(root.path())
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["ok"], true);
}

#[tokio::test]
async fn status_returns_three_worktrees() {
    let root = fixture_root();
    let response = app(root.path())
        .oneshot(
            Request::builder()
                .uri("/api/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["worktrees"].as_array().unwrap().len(), 3);
    assert_eq!(value["counts"]["blocked"], 1);
    assert_eq!(value["counts"]["ready"], 1);
    assert_eq!(value["counts"]["working"], 1);
}

#[tokio::test]
async fn reply_sends_tmux_and_marks_working() {
    let _guard = tmux_lock().lock().await;
    if skip_without_tmux() {
        return;
    }
    let root = fixture_root();
    let session = unique_session("jubit-hud-reply");
    let dir = root.path().join("wt-hud");
    let mut status = jubit::vibe::read_status(&dir).unwrap();
    status.tmux_session = session.clone();
    jubit::vibe::write_status(&dir, &status).unwrap();
    let hold = pane_hold_command();
    start_tmux_session(&session, &hold).unwrap_or_else(|err| {
        panic!("tmux new-session failed: {err}");
    });

    let response = app(root.path())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/reply/hud")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"message":"use the blue button"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    kill_tmux_session(&session);
    assert_eq!(response.status(), StatusCode::OK);
    let status = jubit::vibe::read_status(&dir).unwrap();
    assert_eq!(status.state, AgentState::Working);
    assert!(status.summary.contains("blue button"));
}

#[tokio::test]
async fn cockpit_html_is_embedded() {
    let root = fixture_root();
    let response = app(root.path())
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("Needs You"));
    assert!(html.contains("Ready to Preview"));
}

#[tokio::test]
async fn logs_returns_tmux_pane_text() {
    let _guard = tmux_lock().lock().await;
    if skip_without_tmux() {
        return;
    }
    let root = fixture_root();
    let session = unique_session("jubit-hud");
    let dir = root.path().join("wt-hud");
    let mut status = jubit::vibe::read_status(&dir).unwrap();
    status.tmux_session = session.clone();
    jubit::vibe::write_status(&dir, &status).unwrap();

    let hold = pane_hold_command();
    start_tmux_session(&session, &hold).unwrap_or_else(|err| {
        panic!("tmux new-session failed: {err}");
    });
    std::thread::sleep(std::time::Duration::from_millis(200));

    let response = app(root.path())
        .oneshot(
            Request::builder()
                .uri("/api/logs/hud?lines=30")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    kill_tmux_session(&session);
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["task"], "hud");
    assert_eq!(value["missing"], false);
    let text = value["text"].as_str().unwrap();
    assert!(text.contains("Allow bash"), "{text}");
}

#[tokio::test]
async fn logs_fallback_when_tmux_missing() {
    let root = fixture_root();
    let dir = root.path().join("wt-hud");
    let mut status = jubit::vibe::read_status(&dir).unwrap();
    status.tmux_session = unique_session("jubit-missing");
    jubit::vibe::write_status(&dir, &status).unwrap();

    let response = app(root.path())
        .oneshot(
            Request::builder()
                .uri("/api/logs/hud")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["missing"], true);
    let text = value["text"].as_str().unwrap();
    assert!(text.contains("No tmux session"), "{text}");
}

#[tokio::test]
async fn cockpit_js_has_peek_logs_toggle() {
    let root = fixture_root();
    let response = app(root.path())
        .oneshot(
            Request::builder()
                .uri("/app.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let js = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(js.contains("Peek Logs"));
    assert!(js.contains("/api/logs/"));
}

#[tokio::test]
async fn security_layer_blocks_untrusted_lan_cross_origin_and_missing_token() {
    use axum::extract::ConnectInfo;
    use jubit::serve::{router_with_security, SecurityConfig};
    use std::net::SocketAddr;

    let root = fixture_root();
    let (tx, _) = tokio::sync::broadcast::channel(8);
    let state = AppState {
        roots: vec![root.path().to_path_buf()],
        tx,
    };

    // 1. LAN IP rejected when allow_lan = false, accepted for Tailscale 100.64.x.y
    let lan_peer: SocketAddr = "192.168.1.77:51234".parse().unwrap();
    let mut lan_req = Request::builder()
        .uri("/api/status")
        .body(Body::empty())
        .unwrap();
    lan_req.extensions_mut().insert(ConnectInfo(lan_peer));
    let lan_res = router_with_security(state.clone(), SecurityConfig::default())
        .oneshot(lan_req)
        .await
        .unwrap();
    assert_eq!(lan_res.status(), StatusCode::FORBIDDEN);

    let ts_peer: SocketAddr = "100.64.10.20:51234".parse().unwrap();
    let mut ts_req = Request::builder()
        .uri("/api/status")
        .body(Body::empty())
        .unwrap();
    ts_req.extensions_mut().insert(ConnectInfo(ts_peer));
    let ts_res = router_with_security(state.clone(), SecurityConfig::default())
        .oneshot(ts_req)
        .await
        .unwrap();
    assert_eq!(ts_res.status(), StatusCode::OK);

    // 2. Cross-origin POST rejected with 403
    let csrf_res = router_with_security(state.clone(), SecurityConfig::default())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/reply/hud")
                .header("host", "127.0.0.1:7878")
                .header("origin", "https://attacker.example")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"message":"rm -rf"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(csrf_res.status(), StatusCode::FORBIDDEN);

    // 3. Optional token enforced on /api/status while /api/health stays public
    let secured = SecurityConfig {
        allow_lan: false,
        token: Some("top-secret-pin".into()),
    };
    let unauth = router_with_security(state.clone(), secured.clone())
        .oneshot(
            Request::builder()
                .uri("/api/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let authed = router_with_security(state, secured)
        .oneshot(
            Request::builder()
                .uri("/api/status")
                .header("x-jubit-token", "top-secret-pin")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(authed.status(), StatusCode::OK);
}
