use crate::netcheck::is_cgnat;
use crate::status::{default_scan_roots, discover, fingerprint, resolve_task_dir, StatusReport};
use crate::tmux::{send_reply, session_name};
use crate::vibe::{read_status, write_status, AgentState};
use axum::extract::{ConnectInfo, Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{from_fn_with_state, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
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

#[derive(Debug, Clone, Default)]
pub struct SecurityConfig {
    pub allow_lan: bool,
    pub token: Option<String>,
}

impl SecurityConfig {
    pub fn from_env(allow_lan: bool) -> Self {
        let token = std::env::var("JUBIT_COCKPIT_TOKEN")
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        Self { allow_lan, token }
    }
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
    router_with_security(state, SecurityConfig::default())
}

pub fn router_with_security(state: AppState, security: SecurityConfig) -> Router {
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
        .layer(from_fn_with_state(Arc::new(security), guard_request))
        .with_state(Arc::new(state))
}

pub async fn run_server(bind: &str, root: Option<PathBuf>) -> Result<(), String> {
    run_server_with_options(bind, root, SecurityConfig::from_env(false)).await
}

pub async fn run_server_with_options(
    bind: &str,
    root: Option<PathBuf>,
    security: SecurityConfig,
) -> Result<(), String> {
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
    let svc =
        router_with_security(state, security).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, svc).await.map_err(|e| e.to_string())
}

pub fn is_trusted_peer_ip(ip: IpAddr, allow_lan: bool) -> bool {
    match ip {
        IpAddr::V4(v4) => is_trusted_v4(v4, allow_lan),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_trusted_v4(mapped, allow_lan);
            }
            if v6.is_loopback() || is_tailscale_ula(v6) {
                return true;
            }
            allow_lan && is_private_v6(v6)
        }
    }
}

fn is_trusted_v4(v4: Ipv4Addr, allow_lan: bool) -> bool {
    if v4.is_loopback() || is_cgnat(v4) {
        return true;
    }
    allow_lan && v4.is_private()
}

fn is_tailscale_ula(v6: Ipv6Addr) -> bool {
    let segs = v6.segments();
    segs[0] == 0xfd7a && segs[1] == 0x115c && segs[2] == 0xa1e0
}

fn is_private_v6(v6: Ipv6Addr) -> bool {
    let first = v6.segments()[0];
    (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
}

pub fn is_same_origin_mutation(method: &Method, headers: &HeaderMap) -> bool {
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return true;
    }
    if let Some(site) = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok()) {
        if site.eq_ignore_ascii_case("cross-site") {
            return false;
        }
    }
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some((_, rest)) = origin.split_once("://") else {
        return false;
    };
    let origin_authority = rest.split('/').next().unwrap_or("").trim();
    !origin_authority.is_empty() && origin_authority.eq_ignore_ascii_case(host.trim())
}

pub fn token_authorized(
    expected: Option<&str>,
    path: &str,
    query: Option<&str>,
    headers: &HeaderMap,
) -> bool {
    let Some(expected) = expected.filter(|s| !s.is_empty()) else {
        return true;
    };
    if !path.starts_with("/api/") || path == "/api/health" {
        return true;
    }
    if let Some(val) = headers.get("x-jubit-token").and_then(|v| v.to_str().ok()) {
        if constant_time_eq(val.trim().as_bytes(), expected.as_bytes()) {
            return true;
        }
    }
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(bearer) = auth
            .strip_prefix("Bearer ")
            .or_else(|| auth.strip_prefix("bearer "))
        {
            if constant_time_eq(bearer.trim().as_bytes(), expected.as_bytes()) {
                return true;
            }
        }
    }
    if path == "/api/events" {
        if let Some(q) = query {
            for pair in q.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    if k == "token" && constant_time_eq(v.as_bytes(), expected.as_bytes()) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn guard_request(
    State(security): State<Arc<SecurityConfig>>,
    req: Request,
    next: Next,
) -> Response {
    if let Some(ConnectInfo(peer)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
        if !is_trusted_peer_ip(peer.ip(), security.allow_lan) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "ok": false,
                    "error": "peer IP outside loopback and Tailscale CGNAT (pass --allow-lan to allow local LAN peers)"
                })),
            )
                .into_response();
        }
    }
    if !is_same_origin_mutation(req.method(), req.headers()) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({
                "ok": false,
                "error": "cross-origin mutation blocked"
            })),
        )
            .into_response();
    }
    if !token_authorized(
        security.token.as_deref(),
        req.uri().path(),
        req.uri().query(),
        req.headers(),
    ) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "ok": false,
                "error": "missing or invalid JUBIT_COCKPIT_TOKEN"
            })),
        )
            .into_response();
    }
    next.run(req).await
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_ip_guard_allows_loopback_and_tailscale_only_by_default() {
        assert!(is_trusted_peer_ip("127.0.0.1".parse().unwrap(), false));
        assert!(is_trusted_peer_ip("::1".parse().unwrap(), false));
        assert!(is_trusted_peer_ip("100.64.12.34".parse().unwrap(), false));
        assert!(is_trusted_peer_ip(
            "fd7a:115c:a1e0::1234".parse().unwrap(),
            false
        ));
        assert!(!is_trusted_peer_ip("192.168.1.40".parse().unwrap(), false));
        assert!(is_trusted_peer_ip("192.168.1.40".parse().unwrap(), true));
        assert!(!is_trusted_peer_ip("8.8.8.8".parse().unwrap(), true));
    }

    #[test]
    fn same_origin_guard_blocks_cross_origin_posts() {
        let mut ok_headers = HeaderMap::new();
        ok_headers.insert(header::HOST, HeaderValue::from_static("100.64.1.2:7878"));
        ok_headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("http://100.64.1.2:7878"),
        );
        assert!(is_same_origin_mutation(&Method::POST, &ok_headers));

        let mut bad_headers = HeaderMap::new();
        bad_headers.insert(header::HOST, HeaderValue::from_static("127.0.0.1:7878"));
        bad_headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://evil.example"),
        );
        assert!(!is_same_origin_mutation(&Method::POST, &bad_headers));
    }

    #[test]
    fn token_guard_enforces_bearer_header_or_sse_query() {
        let mut headers = HeaderMap::new();
        assert!(!token_authorized(
            Some("s3cr3t"),
            "/api/status",
            None,
            &headers
        ));
        assert!(token_authorized(
            Some("s3cr3t"),
            "/api/health",
            None,
            &headers
        ));
        assert!(token_authorized(
            Some("s3cr3t"),
            "/api/events",
            Some("token=s3cr3t"),
            &headers
        ));
        headers.insert("x-jubit-token", HeaderValue::from_static("s3cr3t"));
        assert!(token_authorized(
            Some("s3cr3t"),
            "/api/reply/hud",
            None,
            &headers
        ));
    }
}
