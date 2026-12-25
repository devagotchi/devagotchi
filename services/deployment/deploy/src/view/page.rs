//! The view as a page on this computer: `http://127.0.0.1:<port>/deploy/<run>`, for every client
//! (one that renders no view, a chat on another device of the person's, a client with no MCP at
//! all: the AI pastes the link). It listens on 127.0.0.1 only and answers only a request addressed
//! to that address (a name pointed there by another site is refused), and only to a browser that
//! opened the link: the link's one-time code is spent on its first opening for a session in a
//! cookie scoped to the run's page. The operator's acts come by POST from the page's own origin.
//!
//! - `GET /deploy/<run>?t=<code>`: spends the code, sets the session, sends the browser on to
//!   `/deploy/<run>` (the code leaves the address bar).
//! - `GET /deploy/<run>`: the view, with a CSP that lets it run its own script and ask only its own
//!   address.
//! - `GET /deploy/<run>/state`: the run (`RunView`). `GET /deploy/<run>/events`: the run again at
//!   every change, as server-sent events (`id` its `seq`, so `Last-Event-ID` resumes).
//! - `POST /deploy/<run>/act`: `{action, step?}`, the operator's act; the run, or `{error}`.
//! - `POST /deploy/<run>/secret`: `{reference, value}`, a secret the run asks for, typed by the
//!   operator: kept on this computer (the one seam, `devagotchi_vault::source`), never echoed; the
//!   run, or `{error}`.
//! - `GET /deploy/<run>/record`: the run's record, as written on disk.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post},
};
use serde::Deserialize;

use super::tokens::{self, Tokens};
use crate::run::{
    desk::{Desk, now},
    model::{Act, Refusal},
};

/// The cookie that holds a page's session.
pub const COOKIE: &str = "deploy_session";

/// Where the operator's acts on this page come from, in the run's words.
pub const FROM: &str = "on this computer's page";

struct Shared {
    desk: Arc<Desk>,
    tokens: Tokens,
    port: u16,
}

/// The page, listening.
pub struct Page {
    shared: Arc<Shared>,
    pub origin: String,
}

impl Page {
    /// Listen on `127.0.0.1` at a port the system gives, serving `desk`'s runs.
    pub async fn open(desk: Arc<Desk>) -> std::io::Result<Page> {
        let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await?;
        let port = listener.local_addr()?.port();
        let shared = Arc::new(Shared {
            desk,
            tokens: Tokens::default(),
            port,
        });
        let app = Router::new()
            .route("/deploy/{run}", get(page))
            .route("/deploy/{run}/state", get(state))
            .route("/deploy/{run}/events", get(events))
            .route("/deploy/{run}/act", post(act))
            .route("/deploy/{run}/secret", post(secret))
            .route("/deploy/{run}/record", get(record))
            .layer(middleware::from_fn_with_state(shared.clone(), addressed))
            .with_state(shared.clone());
        tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, app).await {
                tracing::error!(target: "deploy", %error, "the deploy page stopped");
            }
        });
        Ok(Page {
            shared,
            origin: format!("http://127.0.0.1:{port}"),
        })
    }

    /// A new one-time link to `run`'s page.
    pub fn link(&self, run: &str) -> Result<String, Refusal> {
        let code = self.shared.tokens.link(run, now()).map_err(|error| {
            Refusal::new(
                "unavailable",
                format!("no randomness for the page's link: {error}"),
                "Try again.",
            )
        })?;
        Ok(format!("{}/deploy/{run}?t={code}", self.origin))
    }
}

/// Only requests addressed to this page's own address: another name pointed at 127.0.0.1 (DNS
/// rebinding) is refused.
async fn addressed(State(shared): State<Arc<Shared>>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
        .unwrap_or_default();
    let ours = [
        format!("127.0.0.1:{}", shared.port),
        format!("localhost:{}", shared.port),
    ];
    if !ours.iter().any(|ok| ok == host) {
        return (
            StatusCode::MISDIRECTED_REQUEST,
            "This page answers only at its own address.",
        )
            .into_response();
    }
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    response
}

/// The session the browser holds for `run`, when it opens the run's page.
fn session(shared: &Shared, run: &str, headers: &HeaderMap) -> bool {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .any(|(name, value)| name == COOKIE && shared.tokens.opens(run, value, now()))
}

fn locked() -> Response {
    let body = "<!doctype html><meta charset=utf-8><title>Link used</title><p>This link was already opened, or it expired. Ask your AI for a new one: it calls deploy_view_link.</p>";
    (
        StatusCode::FORBIDDEN,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        body,
    )
        .into_response()
}

fn refused(status: StatusCode, refusal: Refusal) -> Response {
    (status, Json(serde_json::json!({ "error": refusal }))).into_response()
}

#[derive(Deserialize)]
struct Code {
    t: Option<String>,
}

async fn page(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    Query(code): Query<Code>,
    headers: HeaderMap,
) -> Response {
    if let Some(code) = code.t {
        let Some(session) = shared.tokens.spend(&run, &code, now()) else {
            return locked();
        };
        let cookie = format!("{COOKIE}={session}; Path=/deploy/{run}; HttpOnly; SameSite=Strict");
        return (
            StatusCode::SEE_OTHER,
            [
                (header::SET_COOKIE, cookie),
                (header::LOCATION, format!("/deploy/{run}")),
            ],
        )
            .into_response();
    }
    if !session(&shared, &run, &headers) {
        return locked();
    }
    let Some(html) = super::html() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            super::MISSING,
        )
            .into_response();
    };
    let nonce = match tokens::random() {
        Ok(nonce) => nonce,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                format!("no randomness: {error}"),
            )
                .into_response();
        }
    };
    let body = html.replace("<script", &format!("<script nonce=\"{nonce}\""));
    let policy = format!(
        "default-src 'none'; script-src 'nonce-{nonce}'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
    );
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8".to_string()),
            (header::CONTENT_SECURITY_POLICY, policy),
        ],
        body,
    )
        .into_response()
}

async fn state(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !session(&shared, &run, &headers) {
        return locked();
    }
    match shared.desk.view(&run).await {
        Ok(view) => Json(view).into_response(),
        Err(refusal) => refused(StatusCode::NOT_FOUND, refusal),
    }
}

async fn events(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !session(&shared, &run, &headers) {
        return locked();
    }
    let after = headers
        .get("last-event-id")
        .and_then(|id| id.to_str().ok())
        .and_then(|id| id.parse::<u64>().ok());
    let desk = shared.desk.clone();
    let stream =
        futures_util::stream::unfold((desk, run, after), |(desk, run, after)| async move {
            let wait = Duration::from_secs(crate::run::model::MAX_WAIT_S);
            let view = match after {
                None => desk.view(&run).await,
                Some(after) => desk.wait(&run, Some(after), wait, true).await,
            };
            let view = view.ok()?;
            let seq = view.seq;
            let event = Event::default()
                .id(seq.to_string())
                .event("run")
                .json_data(&view)
                .ok()?;
            Some((
                Ok::<_, std::convert::Infallible>(event),
                (desk, run, Some(seq)),
            ))
        });
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActBody {
    action: Act,
    #[serde(default)]
    step: Option<String>,
}

async fn act(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    headers: HeaderMap,
    Json(body): Json<ActBody>,
) -> Response {
    if !session(&shared, &run, &headers) {
        return locked();
    }
    if let Err(response) = from_the_page(&shared, &headers) {
        return response;
    }
    // Through the desk's own act, so a step the operator runs is handed to the machine engine.
    match shared
        .desk
        .act(&run, body.action, body.step.as_deref(), FROM)
        .await
    {
        Ok(view) => Json(view).into_response(),
        Err(refusal) if refusal.code == "deploy_run_unknown" => {
            refused(StatusCode::NOT_FOUND, refusal)
        }
        Err(refusal) => refused(StatusCode::CONFLICT, refusal),
    }
}

/// A write comes only from the page's own origin (SameSite=Strict holds the cookie back from
/// other sites; this holds back a request a browser makes with no cookie rules at all).
#[allow(clippy::result_large_err)]
fn from_the_page(shared: &Shared, headers: &HeaderMap) -> Result<(), Response> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|origin| origin.to_str().ok())
        .unwrap_or_default();
    let ours = [
        format!("http://127.0.0.1:{}", shared.port),
        format!("http://localhost:{}", shared.port),
    ];
    if ours.iter().any(|ok| ok == origin) {
        return Ok(());
    }
    Err(refused(
        StatusCode::FORBIDDEN,
        Refusal::new(
            "deploy_page_origin",
            "This act did not come from the run's page.",
            "Use the page's own buttons.",
        ),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretBody {
    reference: String,
    value: String,
}

/// A secret the run asks for, typed by the operator in its field: into the vault, and the run
/// told; the answer never holds it.
async fn secret(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    headers: HeaderMap,
    Json(body): Json<SecretBody>,
) -> Response {
    let value = zeroize::Zeroizing::new(body.value);
    if !session(&shared, &run, &headers) {
        return locked();
    }
    if let Err(response) = from_the_page(&shared, &headers) {
        return response;
    }
    match shared
        .desk
        .save_secret(&run, &body.reference, value, FROM)
        .await
    {
        Ok(view) => Json(view).into_response(),
        Err(refusal) if refusal.code == "deploy_run_unknown" => {
            refused(StatusCode::NOT_FOUND, refusal)
        }
        Err(refusal) => refused(StatusCode::CONFLICT, refusal),
    }
}

async fn record(
    State(shared): State<Arc<Shared>>,
    Path(run): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !session(&shared, &run, &headers) {
        return locked();
    }
    let view = match shared.desk.view(&run).await {
        Ok(view) => view,
        Err(refusal) => return refused(StatusCode::NOT_FOUND, refusal),
    };
    match tokio::fs::read_to_string(&view.record).await {
        Ok(text) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response(),
        Err(error) => refused(
            StatusCode::SERVICE_UNAVAILABLE,
            Refusal::new(
                "unavailable",
                format!("The run's record could not be read: {error}"),
                "Try again.",
            ),
        ),
    }
}
