//! The edge's certificate check: `GET /tls/ask?domain=<name>` (`super::super::model::TLS_ASK_PATH`),
//! what the bundled Caddy's on-demand TLS asks before it gets a certificate for a name: yes for a
//! space's live domain, a live space's address under one of the suffixes, the service's own listed
//! names and its public address; no for anything else. The edge asks on whatever name it calls the
//! hub by, signed in as nobody.

use axum::{
    extract::{Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use super::super::service::TlsAsk;
use crate::AppState;

#[derive(Deserialize)]
pub struct AskQuery {
    #[serde(default)]
    domain: String,
}

/// `GET /tls/ask?domain=<name>`: 200 when the edge may get a certificate for `name` now, 404 when
/// not, 429 past the second's limit (which also bounds the store's lookups below):
///
/// - a space's live domain (C15), from memory;
/// - under one of the spaces' suffixes (`tenancy.domains`), only a live space's address: its
///   random name or its username, the space not disabled (one lookup). Wildcard DNS sends every
///   name under a suffix here, so no other name there gets one: not the suffix itself, nor a name
///   nobody holds;
/// - else one of the service's own names on its list whose DNS does not point elsewhere, or the
///   server's public address on it (ADR 0011, POA&M 108;
///   `crate::deployment::hosts::service::certificate_allowed`), from memory.
pub async fn tls_ask(State(state): State<AppState>, Query(query): Query<AskQuery>) -> Response {
    let yes = || (StatusCode::OK, "yes").into_response();
    let no = || (StatusCode::NOT_FOUND, "no").into_response();
    match state
        .hub
        .domains
        .ask(&query.domain, crate::engine::system::now_secs())
    {
        TlsAsk::Yes => return yes(),
        TlsAsk::Busy => {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                [(header::RETRY_AFTER, "1")],
                "not now",
            )
                .into_response();
        }
        TlsAsk::No => {}
    }
    let Some(name) = crate::commercial::tenancy::hosts::model::normalize(&query.domain) else {
        return no();
    };
    let suffixes = state.hub.config.tenant_suffixes();
    let under_a_suffix = suffixes
        .iter()
        .any(|suffix| super::super::model::within(&name, suffix));
    if under_a_suffix {
        let (true, Some(sign_in)) = (
            crate::commercial::tenancy::hosts::http::routes_hosts(&state),
            state.passkeys.as_ref(),
        ) else {
            return no();
        };
        return match crate::commercial::tenancy::hosts::store::live_address(
            &sign_in.accounts().store,
            &name,
        )
        .await
        {
            Ok(true) => yes(),
            Ok(false) => no(),
            Err(error) => {
                tracing::warn!(target: "hub", "tls ask: {name}'s space was not found: {}", error.message);
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    [(header::RETRY_AFTER, "5")],
                    "not now",
                )
                    .into_response()
            }
        };
    }
    if crate::deployment::hosts::service::certificate_allowed(&state.hub.names.snapshot(), &name) {
        yes()
    } else {
        no()
    }
}
