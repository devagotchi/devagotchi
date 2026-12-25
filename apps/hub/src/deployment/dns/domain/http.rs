//! The domain's typed endpoint (`.ai/engine/patterns/api.md`): [`DNS_DOMAIN_GET`], what the hub
//! understands of the service's own domain, for Cloud Admin › Settings › DNS, the setup guide and
//! the deployment view. Read with `service:read`, from this hub's own pages, as the DNS screen's
//! answer is (`super::super::http::person`); anyone else gets the empty `not_found`.
//!
//! `GET /api/v1/dns/domain` answers a `DomainAnswer` (`super::model`): who answers the domain's
//! DNS (`dns.host`, matched from its nameservers), where it is registered and until when
//! (`registration`, from RDAP), what to do next (`next`) and where (`dns.host.connect`,
//! `moving`), and the whole in words (`message`, `why_dns_host`). It takes no input: the domain
//! is the service's own (its site's name, else its app's). A lookup that fails answers 200 with
//! the part that failed said in its `reading` and `message`, never a refusal: the rest of the
//! answer still stands.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use devagotchi_contracts::{Ai, Endpoint, HttpMethod};
use serde_json::json;

use super::service;
use crate::AppState;
use crate::deployment::dns::http::{person, untried};
use crate::deployment::dns::model::DNS_PATH;
use crate::deployment::dns::service::Reach;

/// `dns_domain_get`: the service's own domain, understood.
pub const DNS_DOMAIN_GET: Endpoint = Endpoint {
    name: "dns_domain_get",
    method: HttpMethod::Get,
    path: "/api/v1/dns/domain",
    input: None,
    output: "DomainAnswer",
    refusals: &[
        "not_found",
        "not_from_this_hub",
        "sign_in_required",
        "not_permitted",
        "dns_no_names",
        "issuer_unavailable",
    ],
    ai: Ai::PersonOnly(
        "the operator reads where the service's domain lives from Cloud Admin or on the server (devagotchi hub dns domain)",
    ),
    gate: None,
};

/// [`DNS_DOMAIN_GET`].
pub(crate) async fn dns_domain_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let (me, _) = match person(&state, &headers, false).await {
        Ok(person) => person,
        Err(refusal) => return refusal,
    };
    let Some(providers) = state.hub.providers.clone() else {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": { "code": "not_found", "message": "Nothing here.", "next": "/" } }))).into_response();
    };
    let reach = Reach {
        providers: &providers,
        untried: untried(&state, &me),
    };
    let resolver = state.hub.domains.resolver();
    match service::answer(&state.hub.dns, &resolver, &state.hub.config, reach, None).await {
        Ok(answer) => ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response(),
        Err(why) => {
            if let crate::deployment::dns::service::Refused::Store(error) = &why {
                tracing::error!(target: "hub", "dns domain: {}", error.message);
            }
            let (status, next) = match why.code() {
                "dns_no_names" => (StatusCode::CONFLICT, DNS_PATH),
                _ => (StatusCode::SERVICE_UNAVAILABLE, DNS_PATH),
            };
            (
                status,
                [(header::CACHE_CONTROL, "no-store")],
                Json(json!({ "error": { "code": why.code(), "message": why.message(), "next": next } })),
            )
                .into_response()
        }
    }
}
