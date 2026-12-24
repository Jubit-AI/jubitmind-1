use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use jubit::serve::{router, AppState};
use jubit::vibe::{write_status, AgentState, StatusFile};
use std::fs;
use std::path::Path;
use std::process::Command;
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
    let root = fixture_root();
    let session = format!("jubit-hud-reply-{}", std::process::id());
    let dir = root.path().join("wt-hud");
    let mut status = jubit::vibe::read_status(&dir).unwrap();
    status.tmux_session = session.clone();
    jubit::vibe::write_status(&dir, &status).unwrap();
    let started = Command::new("tmux")
        .args(["new-session", "-d", "-s", &session, "cat"])
        .status()
        .unwrap();
    assert!(started.success(), "tmux new-session failed");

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
    let _ = Command::new("tmux")
        .args(["kill-session", "-t", &session])
        .status();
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
    let root = fixture_root();
    let session = format!("jubit-hud-{}", std::process::id());
    let dir = root.path().join("wt-hud");
    let mut status = jubit::vibe::read_status(&dir).unwrap();
    status.tmux_session = session.clone();
    jubit::vibe::write_status(&dir, &status).unwrap();

    let started = Command::new("tmux")
        .args([
            "new-session",
            "-d",
            "-s",
            &session,
            "sh",
            "-c",
            "echo 'Allow bash for src/ui?'; echo 'waiting on permission'; sleep 30",
        ])
        .status()
        .unwrap();
    assert!(started.success(), "tmux new-session failed");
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
    let _ = Command::new("tmux")
        .args(["kill-session", "-t", &session])
        .status();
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
    status.tmux_session = format!("jubit-missing-{}", std::process::id());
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
