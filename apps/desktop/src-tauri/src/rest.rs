use crate::controller::{Controller, Origin};
use crate::settings::{self, Store};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use overlay_core::*;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use tokio::net::TcpListener;
use tokio::sync::{Mutex, oneshot};

const OPENAPI: &str = include_str!("../../../../docs/openapi.json");

#[derive(Default)]
pub struct Server(Mutex<Option<oneshot::Sender<()>>>);

#[derive(Clone)]
struct Api {
    controller: Controller,
    token: String,
    port: u16,
}

pub async fn restart(app: &AppHandle) {
    let server = app.state::<Server>();
    let mut running = server.0.lock().await;
    if let Some(stop) = running.take() {
        let _ = stop.send(());
    }
    let store = app.state::<Store>();
    let s = store.get();
    if !s.rest_enabled {
        return;
    }
    let token = match settings::token() {
        Ok(t) => t,
        Err(e) => return store.report(format!("REST API is off, the token cannot be read: {e}")),
    };
    let mut attempt = TcpListener::bind(("127.0.0.1", s.rest_port)).await;
    for _ in 0..10 {
        if attempt.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        attempt = TcpListener::bind(("127.0.0.1", s.rest_port)).await;
    }
    let listener = match attempt {
        Ok(l) => l,
        Err(e) => return store.report(format!("REST API could not use port {}: {e}", s.rest_port)),
    };
    let api = Api {
        controller: app.state::<Controller>().inner().clone(),
        token,
        port: s.rest_port,
    };
    let (stop, stopped) = oneshot::channel::<()>();
    *running = Some(stop);
    tauri::async_runtime::spawn(async move {
        tokio::select! {
            _ = axum::serve(listener, router(api)) => {}
            _ = stopped => {}
        }
    });
}

fn router(api: Api) -> Router {
    Router::new()
        .route(
            "/v1/health",
            get(async || Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))),
        )
        .route("/v1/openapi.json", get(async || ([(header::CONTENT_TYPE, "application/json")], OPENAPI)))
        .route("/v1/displays", get(displays))
        .route("/v1/annotations", get(list).post(create))
        .route("/v1/annotations/batch", post(batch))
        .route("/v1/annotations/{id}", patch(update).delete(remove))
        .route("/v1/clear", post(clear))
        .route("/v1/sessions", post(create_session))
        .route("/v1/sessions/{id}", delete(end_session))
        .layer(DefaultBodyLimit::max(overlay_ipc::MAX_MESSAGE))
        .layer(from_fn_with_state(api.clone(), guard))
        .with_state(api)
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn problem(status: StatusCode, code: &str, message: &str) -> Response {
    (status, Json(json!({ "error": { "code": code, "message": message } }))).into_response()
}

async fn guard(State(api): State<Api>, headers: HeaderMap, request: Request, next: Next) -> Response {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("");
    let host = text(header::HOST);
    if host != format!("127.0.0.1:{}", api.port) && host != format!("localhost:{}", api.port) {
        return problem(StatusCode::FORBIDDEN, "forbidden", "unexpected Host header");
    }
    if headers.contains_key(header::ORIGIN) {
        return problem(StatusCode::FORBIDDEN, "forbidden", "browser requests are not allowed");
    }
    let token = text(header::AUTHORIZATION).strip_prefix("Bearer ").unwrap_or("");
    if request.uri().path() != "/v1/health" && !same(token, &api.token) {
        return problem(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "send 'Authorization: Bearer <token>', see 'overlaykit token'",
        );
    }
    next.run(request).await
}

async fn run(api: &Api, command: Command, success: StatusCode) -> Response {
    match api
        .controller
        .execute(
            command,
            Origin {
                session: "rest".into(),
                connection: 0,
            },
        )
        .await
    {
        Ok(v) => (success, Json(v)).into_response(),
        Err(e) => {
            let status = match e.code {
                ErrorCode::InvalidInput | ErrorCode::AmbiguousCoordinates | ErrorCode::VersionMismatch => StatusCode::BAD_REQUEST,
                ErrorCode::NotFound | ErrorCode::UnknownDisplay => StatusCode::NOT_FOUND,
                ErrorCode::StaleTopology => StatusCode::CONFLICT,
                ErrorCode::LimitExceeded | ErrorCode::RateLimited => StatusCode::TOO_MANY_REQUESTS,
                ErrorCode::Paused => StatusCode::LOCKED,
                ErrorCode::Forbidden => StatusCode::FORBIDDEN,
                ErrorCode::Timeout => StatusCode::GATEWAY_TIMEOUT,
                ErrorCode::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            };
            (status, Json(json!({ "error": e }))).into_response()
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Params {
    session_id: Option<String>,
    display_id: Option<String>,
    wait_render: bool,
    transition_ms: u64,
    topology_revision: Option<u64>,
}

impl Params {
    fn options(&self) -> WriteOptions {
        WriteOptions {
            wait_render: self.wait_render,
            topology_revision: self.topology_revision,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BatchBody {
    annotations: Vec<Value>,
    session_id: Option<String>,
    duration_ms: Option<u64>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ClearBody {
    session_id: Option<String>,
    display_id: Option<String>,
    all: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SessionBody {
    session_id: Option<String>,
}

async fn displays(State(api): State<Api>) -> Response {
    run(&api, Command::GetDisplays, StatusCode::OK).await
}

async fn list(State(api): State<Api>, Query(q): Query<Params>) -> Response {
    run(
        &api,
        Command::List {
            session_id: q.session_id,
            display_id: q.display_id,
        },
        StatusCode::OK,
    )
    .await
}

async fn create(State(api): State<Api>, Query(q): Query<Params>, Json(annotation): Json<Value>) -> Response {
    run(
        &api,
        Command::Create {
            annotation,
            options: q.options(),
        },
        StatusCode::CREATED,
    )
    .await
}

async fn batch(State(api): State<Api>, Query(q): Query<Params>, Json(b): Json<BatchBody>) -> Response {
    run(
        &api,
        Command::Batch {
            annotations: b.annotations,
            session_id: b.session_id,
            duration_ms: b.duration_ms,
            options: q.options(),
        },
        StatusCode::CREATED,
    )
    .await
}

async fn update(State(api): State<Api>, Path(id): Path<String>, Query(q): Query<Params>, Json(patch): Json<Value>) -> Response {
    run(
        &api,
        Command::Update {
            id,
            patch,
            transition_ms: q.transition_ms,
            options: q.options(),
        },
        StatusCode::OK,
    )
    .await
}

async fn remove(State(api): State<Api>, Path(id): Path<String>) -> Response {
    run(&api, Command::Remove { id }, StatusCode::OK).await
}

async fn clear(State(api): State<Api>, Json(b): Json<ClearBody>) -> Response {
    let scope = match b {
        ClearBody { all: true, .. } => ClearScope::All,
        ClearBody { session_id: Some(s), .. } => ClearScope::Session(s),
        ClearBody { display_id: Some(d), .. } => ClearScope::Display(d),
        _ => ClearScope::Session("rest".into()),
    };
    run(&api, Command::Clear { scope }, StatusCode::OK).await
}

async fn create_session(State(api): State<Api>, Json(b): Json<SessionBody>) -> Response {
    run(
        &api,
        Command::CreateSession {
            session_id: b.session_id,
            bind_to_connection: false,
        },
        StatusCode::CREATED,
    )
    .await
}

async fn end_session(State(api): State<Api>, Path(session_id): Path<String>) -> Response {
    run(&api, Command::EndSession { session_id }, StatusCode::OK).await
}
