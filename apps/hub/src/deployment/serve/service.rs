//! How the running hub stops. On a request to stop ([`Stop`]: SIGTERM or Ctrl-C, and on
//! Windows the console's Ctrl-Break, its closing and the system's shutdown) it drains: `/readyz`
//! answers 503, a new request is answered 503 with `Connection: close`, the event streams end,
//! and the requests already in flight finish; then it stops listening. All of it within
//! [`DRAIN`] of the request; a drain that takes longer is an error, so the process exits
//! non-zero. `/readyz` answers 200 `{"ok":true}` otherwise, once the store answers within
//! [`READY_STORE`]: what a container's healthcheck asks (`cli`, `deploy/compose/compose.yaml`).

use std::{future::IntoFuture, net::SocketAddr, time::Duration};

use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use devagotchi_contracts::{BridgeError, BridgeResult};
use futures_util::StreamExt;
use tokio::sync::watch;

use crate::engine::store::Store;

/// How long the hub takes, from a request to stop, to finish what it is doing.
pub(crate) const DRAIN: Duration = Duration::from_secs(5);
/// How long `/readyz` waits for the store before it says the hub is not ready.
pub(crate) const READY_STORE: Duration = Duration::from_secs(1);
/// Where the hub says whether it takes requests.
pub(crate) const READY_PATH: &str = "/readyz";

/// The requests to stop this process, listened for from the start, so one that comes while
/// the hub starts is kept for when it serves.
pub(crate) struct Stop {
    #[cfg(unix)]
    signals: [tokio::signal::unix::Signal; 2],
    #[cfg(windows)]
    c: tokio::signal::windows::CtrlC,
    #[cfg(windows)]
    break_: tokio::signal::windows::CtrlBreak,
    #[cfg(windows)]
    close: tokio::signal::windows::CtrlClose,
    #[cfg(windows)]
    shutdown: tokio::signal::windows::CtrlShutdown,
}

impl Stop {
    pub(crate) fn listen() -> BridgeResult<Self> {
        let failed = |error: std::io::Error| BridgeError::new("signals", error.to_string());
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            Ok(Self {
                signals: [
                    signal(SignalKind::terminate()).map_err(failed)?,
                    signal(SignalKind::interrupt()).map_err(failed)?,
                ],
            })
        }
        #[cfg(windows)]
        {
            use tokio::signal::windows;
            Ok(Self {
                c: windows::ctrl_c().map_err(failed)?,
                break_: windows::ctrl_break().map_err(failed)?,
                close: windows::ctrl_close().map_err(failed)?,
                shutdown: windows::ctrl_shutdown().map_err(failed)?,
            })
        }
    }

    /// The first request to stop, by name.
    pub(crate) async fn requested(mut self) -> &'static str {
        #[cfg(unix)]
        {
            let [term, interrupt] = &mut self.signals;
            tokio::select! {
                _ = term.recv() => "SIGTERM",
                _ = interrupt.recv() => "SIGINT",
            }
        }
        #[cfg(windows)]
        {
            tokio::select! {
                _ = self.c.recv() => "Ctrl-C",
                _ = self.break_.recv() => "Ctrl-Break",
                _ = self.close.recv() => "the console closing",
                _ = self.shutdown.recv() => "the system shutting down",
            }
        }
    }
}

/// What the drain shares with every request: whether it has begun, how many requests are in
/// flight, and the store `/readyz` reaches.
#[derive(Clone)]
pub(crate) struct Lifecycle {
    draining: watch::Sender<bool>,
    in_flight: watch::Sender<usize>,
    store: Option<Store>,
}

impl Lifecycle {
    /// `store` is the one `/readyz` asks (none: it is not asked).
    pub(crate) fn new(store: Option<Store>) -> Self {
        Self {
            draining: watch::Sender::new(false),
            in_flight: watch::Sender::new(0),
            store,
        }
    }

    fn draining(&self) -> bool {
        *self.draining.borrow()
    }
}

/// One request in flight, counted until it is answered (or dropped).
struct Held(watch::Sender<usize>);

impl Held {
    fn enter(count: &watch::Sender<usize>) -> Self {
        count.send_modify(|n| *n += 1);
        Self(count.clone())
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        self.0.send_modify(|n| *n -= 1);
    }
}

/// Serve `app` on `listener` until `stop` resolves, then drain as the module says, within
/// `drain`. `Err` (`drain_timeout`) when requests were still open at its end.
pub(crate) async fn serve_until(
    listener: tokio::net::TcpListener,
    app: Router,
    life: Lifecycle,
    stop: impl std::future::Future<Output = &'static str> + Send + 'static,
    drain: Duration,
) -> BridgeResult<()> {
    let app = app
        .merge(
            Router::new()
                .route(READY_PATH, get(ready))
                .with_state(life.clone()),
        )
        .layer(middleware::from_fn_with_state(life.clone(), held));
    let (closing, closed) = watch::channel(false);
    let server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let mut closed = closed;
        let _ = closed.wait_for(|closed| *closed).await;
    })
    .into_future();
    tokio::pin!(server);
    let draining = async {
        let why = stop.await;
        let deadline = tokio::time::Instant::now() + drain;
        tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub stopping ({why}): finishing the requests in flight, {} s at most",
            drain.as_secs()
        );
        life.draining.send_replace(true);
        let mut in_flight = life.in_flight.subscribe();
        let _ = tokio::time::timeout_at(deadline, in_flight.wait_for(|n| *n == 0)).await;
        closing.send_replace(true);
        deadline
    };
    let deadline = tokio::select! {
        served = &mut server => {
            return served.map_err(|error| BridgeError::new("serve", error.to_string()));
        }
        deadline = draining => deadline,
    };
    match tokio::time::timeout_at(deadline, server).await {
        Ok(served) => served.map_err(|error| BridgeError::new("serve", error.to_string())),
        Err(_) => Err(BridgeError::new(
            "drain_timeout",
            format!(
                "requests were still open {} s after the hub was asked to stop",
                drain.as_secs()
            ),
        )),
    }
}

/// Every request: counted while in flight; once the drain has begun, answered 503 and its
/// connection closed, and an event stream ended when it begins.
async fn held(State(life): State<Lifecycle>, request: Request, next: Next) -> Response {
    if request.uri().path() == READY_PATH {
        return next.run(request).await;
    }
    let held = Held::enter(&life.in_flight);
    if life.draining() {
        drop(held);
        return stopping();
    }
    let response = next.run(request).await;
    drop(held);
    let streaming = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("text/event-stream"));
    if !streaming {
        return response;
    }
    let mut draining = life.draining.subscribe();
    let (parts, body) = response.into_parts();
    let body = body.into_data_stream().take_until(async move {
        let _ = draining.wait_for(|draining| *draining).await;
    });
    Response::from_parts(parts, Body::from_stream(body))
}

/// The answer to a request that comes while the hub stops.
fn stopping() -> Response {
    let mut response = (
        StatusCode::SERVICE_UNAVAILABLE,
        "the hub is stopping; try again in a moment\n",
    )
        .into_response();
    let headers = response.headers_mut();
    headers.insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
    headers.insert(header::CONNECTION, HeaderValue::from_static("close"));
    response
}

/// `GET /readyz`: `{"ok":true}` while the hub takes requests and its store answers, else 503
/// `{"ok":false}`. Nothing else: who may ask is anyone who reaches it.
async fn ready(State(life): State<Lifecycle>) -> Response {
    let ok = !life.draining()
        && match &life.store {
            Some(store) => tokio::time::timeout(READY_STORE, store.read())
                .await
                .is_ok_and(|connection| connection.is_ok()),
            None => true,
        };
    let status = if ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    let mut response = (status, Json(serde_json::json!({ "ok": ok }))).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
