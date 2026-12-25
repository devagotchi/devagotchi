//! Turning a phone into an approval notifier: the one page script (the service worker is the UI
//! build's, `web::ui_build::worker`),
//! the app manifest (the icon is the site's, `media.rs`), and `POST /push/subscribe`, where a signed-in person's
//! browser leaves the address and public keys the hub pushes to (`crate::push`).

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;

use crate::AppState;
use crate::{
    agenticff::web::approvals::same_origin,
    ui::web::routes::{Who, who},
};

pub(crate) fn asset(body: String, content_type: &'static str, cache: &'static str) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

pub async fn script() -> Response {
    asset(
        include_str!("../../../ui/web/assets/push.js").to_string(),
        "text/javascript; charset=utf-8",
        "no-cache",
    )
}

/// The installed app's manifest: the site's name, colours and icon; on a build that is not a
/// release, the dev app's (`Site::manifest_for`, D3).
pub async fn manifest(State(state): State<AppState>) -> Response {
    asset(
        state
            .hub
            .config
            .site()
            .manifest_for(crate::ops::diagnostics::channel()),
        "application/manifest+json",
        "no-cache",
    )
}

#[derive(Deserialize)]
pub struct Keys {
    p256dh: String,
    auth: String,
}

#[derive(Deserialize)]
pub struct Subscription {
    endpoint: String,
    keys: Keys,
}

pub(crate) fn plain(status: StatusCode, code: &str) -> Response {
    (status, Json(serde_json::json!({ "error": code }))).into_response()
}

pub async fn subscribe(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(sub): Json<Subscription>,
) -> Response {
    if state.hub.push.is_none() {
        return plain(StatusCode::NOT_FOUND, "push_not_set_up");
    }
    if !same_origin(&headers, &state.hub.config) {
        return plain(StatusCode::FORBIDDEN, "not_same_origin");
    }
    let subject = match who(&state, &headers).await {
        Who::Person(subject) => subject,
        Who::SignedOut => return plain(StatusCode::UNAUTHORIZED, "signed_out"),
        Who::NotSetUp => return plain(StatusCode::NOT_FOUND, "push_not_set_up"),
        Who::Unavailable => return plain(StatusCode::SERVICE_UNAVAILABLE, "issuer_unavailable"),
    };
    // The people who approve here (`Hub::may_approve`): on a hosted hub, every account.
    if !state.hub.may_approve(&subject) {
        return plain(StatusCode::FORBIDDEN, "not_a_person");
    }
    // As `notify_push_subscribe`: behind `notify.push`.
    if !crate::ops::flags::http::on(&state, super::model::PUSH.key, Some(&subject)) {
        return plain(
            StatusCode::NOT_FOUND,
            devagotchi_contracts::GateRefusal::NotAvailable.code(),
        );
    }
    match save(&state, &subject.id, &sub).await {
        Ok(()) => (StatusCode::NO_CONTENT, ()).into_response(),
        Err(response) => response,
    }
}

/// Why a phone's subscription was not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NotKept {
    /// The hub sends no notifications (no VAPID key, no push service).
    NotSetUp,
    /// The subscription is not one a browser makes: its keys or its address are wrong.
    Bad,
    /// The store did not answer.
    Store,
}

impl NotKept {
    pub(crate) fn code(self) -> &'static str {
        match self {
            NotKept::NotSetUp => "push_not_set_up",
            NotKept::Bad => "bad_subscription",
            NotKept::Store => "store",
        }
    }
}

/// Check a phone's subscription (its address, `p256dh` and `auth` keys) and keep it for
/// `account`: what `/push/subscribe` and the typed `notify_push_subscribe` do for a signed-in
/// person, and a workflow's link (`workflow.rs`) for the account its AI started it for. A
/// workflow's phone step waiting on it wakes.
pub(crate) async fn keep(
    state: &AppState,
    account: &str,
    endpoint: &str,
    p256dh: &str,
    auth: &str,
) -> Result<(), NotKept> {
    let Some(push) = state.hub.push.clone() else {
        return Err(NotKept::NotSetUp);
    };
    let (p256dh, auth) = (p256dh.trim_end_matches('='), auth.trim_end_matches('='));
    let key_ok = URL_SAFE_NO_PAD.decode(p256dh).is_ok_and(|k| k.len() == 65);
    let auth_ok = URL_SAFE_NO_PAD.decode(auth).is_ok_and(|a| a.len() == 16);
    let endpoint_ok = endpoint.len() <= 2048
        && reqwest::Url::parse(endpoint).is_ok_and(|u| u.scheme() == "https" || cfg!(test));
    if !key_ok || !auth_ok || !endpoint_ok {
        return Err(NotKept::Bad);
    }
    match push
        .devices()
        .add_push(account, endpoint, p256dh, auth)
        .await
    {
        Ok(()) => {
            if let Some(workflows) = &state.hub.workflows {
                workflows.changed();
            }
            Ok(())
        }
        Err(_) => Err(NotKept::Store),
    }
}

/// [`keep`], refused as `/push/subscribe` refuses: `{"error": <code>}`.
pub(crate) async fn save(
    state: &AppState,
    account: &str,
    sub: &Subscription,
) -> Result<(), Response> {
    keep(
        state,
        account,
        &sub.endpoint,
        &sub.keys.p256dh,
        &sub.keys.auth,
    )
    .await
    .map_err(|why| {
        let status = match why {
            NotKept::NotSetUp => StatusCode::NOT_FOUND,
            NotKept::Bad => StatusCode::BAD_REQUEST,
            NotKept::Store => StatusCode::INTERNAL_SERVER_ERROR,
        };
        plain(status, why.code())
    })
}

/// The phone notifier: the service worker, the manifest, the page script and
/// `POST /push/subscribe`.
pub(crate) fn routes() -> axum::Router<AppState> {
    use axum::routing::{get, post};
    axum::Router::new()
        .route("/push/subscribe", post(subscribe))
        .route("/sw.js", get(crate::ui::web::ui_build::worker))
        .route("/manifest.webmanifest", get(manifest))
        .route("/assets/push.js", get(script))
}
