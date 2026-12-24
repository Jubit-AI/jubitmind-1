use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use jubit::serve::{router, AppState};
use jubit::vibe::{write_status, AgentState, StatusFile};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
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
    let fake_bin = root.path().join("bin");
    fs::create_dir_all(&fake_bin).unwrap();
    let tmux = fake_bin.join("tmux");
    fs::write(
        &tmux,
        "#!/bin/sh\nif [ \"$1\" = \"has-session\" ]; then exit 0; fi\nexit 0\n",
    )
    .unwrap();
    let mut perms = fs::metadata(&tmux).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&tmux, perms).unwrap();

    let old_path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{old_path}", fake_bin.display()));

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
    std::env::set_var("PATH", old_path);
    assert_eq!(response.status(), StatusCode::OK);
    let status = jubit::vibe::read_status(&root.path().join("wt-hud")).unwrap();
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
