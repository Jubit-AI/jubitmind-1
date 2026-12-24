use crate::status::{default_scan_roots, discover, fingerprint, resolve_task_dir, StatusReport};
use crate::tmux::{send_reply, session_name};
use crate::vibe::{read_status, write_status, AgentState};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

const INDEX_HTML: &str = include_str!("pwa/index.html");
const APP_CSS: &str = include_str!("pwa/app.css");
const APP_JS: &str = include_str!("pwa/app.js");
const MANIFEST: &str = include_str!("pwa/manifest.webmanifest");
const SW_JS: &str = include_str!("pwa/sw.js");
const ICON_SVG: &str = include_str!("pwa/icon.svg");

#[derive(Clone)]
pub struct AppState {
    pub roots: Vec<PathBuf>,
    pub tx: broadcast::Sender<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReplyBody {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct StateBody {
    pub state: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub preview_url: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub lane: Option<String>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/app.css", get(css))
        .route("/app.js", get(js))
        .route("/icon.svg", get(icon))
        .route("/manifest.webmanifest", get(manifest))
        .route("/sw.js", get(sw))
        .route("/api/health", get(health))
        .route("/api/status", get(api_status))
        .route("/api/events", get(api_events))
        .route("/api/reply/{task}", post(api_reply))
        .route("/api/state/{task}", post(api_state))
        .route("/api/logs/{task}", get(api_logs))
        .with_state(Arc::new(state))
}

pub async fn run_server(bind: &str, root: Option<PathBuf>) -> Result<(), String> {
    let roots = default_scan_roots(root.as_deref());
    let (tx, _) = broadcast::channel(16);
    let state = AppState {
        roots: roots.clone(),
        tx: tx.clone(),
    };
    tokio::spawn(watch_status(roots, tx));
    let addr: SocketAddr = bind
        .parse()
        .map_err(|e| format!("invalid bind address '{bind}': {e}"))?;
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("cannot bind {bind}: {e}"))?;
    eprintln!("jubit serve  http://{addr}");
    eprintln!("Put this behind Tailscale with:  tailscale serve --bg 7878");
    axum::serve(listener, router(state))
        .await
        .map_err(|e| e.to_string())
}

async fn watch_status(roots: Vec<PathBuf>, tx: broadcast::Sender<String>) {
    let mut last = String::new();
    loop {
        let report = discover(&roots);
        let fp = fingerprint(&report);
        if fp != last {
            last = fp;
            let _ = tx.send(serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()));
        }
        tokio::time::sleep(Duration::from_millis(800)).await;
    }
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn css() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/css; charset=utf-8"),
        )],
        APP_CSS,
    )
}

async fn js() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        APP_JS,
    )
}

async fn icon() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("image/svg+xml"),
        )],
        ICON_SVG,
    )
}

async fn manifest() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/manifest+json"),
        )],
        MANIFEST,
    )
}

async fn sw() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/javascript; charset=utf-8"),
        )],
        SW_JS,
    )
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "ok": true,
        "name": "jubit",
        "service": "JubitMind cockpit"
    }))
}

async fn api_status(State(state): State<Arc<AppState>>) -> Json<StatusReport> {
    Json(discover(&state.roots))
}

async fn api_events(
    State(state): State<Arc<AppState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.tx.subscribe();
    let initial = serde_json::to_string(&discover(&state.roots)).unwrap_or_else(|_| "{}".into());
    let first = tokio_stream::once(Ok(Event::default().event("status").data(initial)));
    let rest = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(data) => Some(Ok(Event::default().event("status").data(data))),
        Err(_) => None,
    });
    Sse::new(first.chain(rest)).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn api_reply(
    State(state): State<Arc<AppState>>,
    Path(task): Path<String>,
    Json(body): Json<ReplyBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    apply_reply(&state.roots, &task, &body.message).map_err(AppError::bad)?;
    Ok(Json(
        json!({ "ok": true, "task": task, "state": "working" }),
    ))
}

#[derive(Debug, Deserialize)]
struct LogsQuery {
    #[serde(default = "default_log_lines")]
    lines: usize,
}

fn default_log_lines() -> usize {
    30
}

async fn api_logs(
    State(state): State<Arc<AppState>>,
    Path(task): Path<String>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<crate::logs::LogPeek>, AppError> {
    let peek = crate::logs::peek_logs(&state.roots, &task, query.lines).map_err(AppError::bad)?;
    Ok(Json(peek))
}

async fn api_state(
    State(state): State<Arc<AppState>>,
    Path(task): Path<String>,
    Json(body): Json<StateBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let dir = resolve_task_dir(&state.roots, &task).map_err(AppError::not_found)?;
    let mut status = read_status(&dir).map_err(AppError::bad)?;
    let previous = status.state;
    status.state = AgentState::parse(&body.state).map_err(AppError::bad)?;
    if let Some(summary) = body.summary {
        status.summary = summary;
    }
    if let Some(url) = body.preview_url {
        status.preview_url = url;
    }
    if let Some(agent) = body.agent {
        status.agent = agent;
    }
    if let Some(lane) = body.lane {
        status.lane = lane;
    }
    status.touch();
    write_status(&dir, &status).map_err(AppError::bad)?;
    crate::osc::emit_osc7501(status.state, "jubit", &status.summary);
    crate::notify::maybe_notify(&dir, Some(previous), &status);
    Ok(Json(json!({ "ok": true, "status": status })))
}

pub fn apply_reply(roots: &[PathBuf], task: &str, message: &str) -> Result<(), String> {
    let dir = resolve_task_dir(roots, task)?;
    let mut status = read_status(&dir).unwrap_or_else(|_| {
        crate::vibe::StatusFile::new(
            "claude",
            "",
            AgentState::Working,
            "",
            "",
            session_name(task),
        )
    });
    let session = if status.tmux_session.is_empty() {
        session_name(task.trim_start_matches("wt-"))
    } else {
        status.tmux_session.clone()
    };
    send_reply(&session, message)?;
    status.state = AgentState::Working;
    status.summary = format!("You replied: {message}");
    status.tmux_session = session;
    status.touch();
    write_status(&dir, &status)?;
    crate::osc::emit_osc7501(status.state, "jubit", &status.summary);
    Ok(())
}

struct AppError {
    code: StatusCode,
    message: String,
}

impl AppError {
    fn bad(message: String) -> Self {
        Self {
            code: StatusCode::BAD_REQUEST,
            message,
        }
    }
    fn not_found(message: String) -> Self {
        Self {
            code: StatusCode::NOT_FOUND,
            message,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.code,
            Json(json!({ "ok": false, "error": self.message })),
        )
            .into_response()
    }
}
