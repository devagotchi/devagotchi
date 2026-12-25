//! `/admin` → AI access → Vaultix (connections gateway X5): the Vaultix this hub reads its
//! connections' secrets from, and the hub's machine identity there (universal auth: a client
//! id and a client secret). Saved in Postgres (`settings::store::StoredVaultix`) with the client
//! secret sealed under the hub's key, checked before it is saved (the hub signs in, reading
//! nothing), in force at once. Only the hub's own environment reads through it
//! (`connections::vaultix`).

use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use crate::AppState;
use crate::connections::{VAULTIX_SEALED_AS, valid_vaultix_url};
use crate::ops::settings::store::StoredVaultix;
use crate::{
    agenticff::web::approvals::same_origin,
    commercial::tenancy::web::operator::hidden,
    ops::settings::web::owner::owner,
    ui::web::{
        pages::{self, escape},
        routes::{see_other, unavailable},
    },
};

/// The card: what is set, and the form that sets it.
pub(crate) fn card(stored: Option<&StoredVaultix>) -> String {
    let status = match stored {
        Some(vaultix) if vaultix.enabled => "<span class=\"tag kind\">On</span>",
        Some(_) => "<span class=\"tag\">Off</span>",
        None => "<span class=\"tag\">Not set up</span>",
    };
    let url = stored.map(|s| s.url.as_str()).unwrap_or_default();
    let client_id = stored.map(|s| s.client_id.as_str()).unwrap_or_default();
    let hint = if stored.is_some_and(|s| !s.sealed_secret.is_empty()) {
        "Saved. Leave empty to keep it."
    } else {
        "The machine identity's client secret"
    };
    let enabled = stored.is_none_or(|s| s.enabled);
    format!(
        "<details class=\"connector\" id=\"vaultix\"{open}><summary>Vaultix {status}</summary>\
<p class=\"note help\">A connection's key may live in your Vaultix instead of here: the hub reads it at each call and keeps nothing. \
Only this hub's own environment reads through it. The client secret is encrypted in this hub's Postgres.</p>\
<ol class=\"connect-steps\">\
<li>In Vaultix, make a machine identity with Universal Auth, and give it read access to the secrets your connections use, and nothing else.</li>\
<li>Give its client id and client secret here. Check and save: the hub signs in to Vaultix, reading nothing, and saves only if that works.</li>\
<li>On Connections, connect a service with a reference such as <code>vaultix://&lt;project id&gt;/prod/apps#RESEND_API_KEY</code>.</li></ol>\
<form class=\"prefs\" method=\"post\" action=\"/admin/vaultix\">\
<label>Vaultix address<input type=\"url\" name=\"url\" autocomplete=\"off\" spellcheck=\"false\" value=\"{url}\" placeholder=\"https://vaultix.example.com\" required maxlength=\"512\"></label>\
<label>Client id<input type=\"text\" name=\"client_id\" autocomplete=\"off\" spellcheck=\"false\" value=\"{client_id}\" required maxlength=\"256\"></label>\
<label>Client secret<input type=\"password\" name=\"client_secret\" autocomplete=\"new-password\" placeholder=\"{hint}\" maxlength=\"1024\"></label>\
<label class=\"check\"><input type=\"checkbox\" name=\"enabled\" value=\"on\"{checked}><span>Read connections' secrets from this Vaultix</span></label>\
<p class=\"actions\"><button class=\"approve\" type=\"submit\">Check and save</button></p></form></details>",
        open = if stored.is_none() { " open" } else { "" },
        url = escape(url),
        client_id = escape(client_id),
        checked = if enabled { " checked" } else { "" },
    )
}

#[derive(Debug, Deserialize)]
pub(crate) struct VaultixForm {
    #[serde(default)]
    url: String,
    #[serde(default)]
    client_id: String,
    #[serde(default)]
    client_secret: String,
    #[serde(default)]
    enabled: Option<String>,
}

pub async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<VaultixForm>,
) -> Response {
    let Some(person) = owner(&state, &headers).await else {
        return hidden();
    };
    let (Some(hub), Some(connections)) = (&state.passkeys, &state.hub.connections) else {
        return hidden();
    };
    let refused = |status: StatusCode, why: &str| {
        pages::message(
            status,
            "Not saved",
            why,
            Some(("/admin#vaultix", "Hub settings")),
        )
    };
    if !same_origin(&headers, &state.hub.config) {
        return refused(
            StatusCode::FORBIDDEN,
            "Change this from the hub's own settings page.",
        );
    }
    let url = form.url.trim().trim_end_matches('/').to_string();
    if let Err(why) = valid_vaultix_url(&format!("{url}/")) {
        return refused(StatusCode::BAD_REQUEST, &why);
    }
    let client_id = form.client_id.trim();
    let secret = form.client_secret.trim();
    let bad = |text: &str, max: usize| text.len() > max || text.chars().any(char::is_control);
    if client_id.is_empty() || bad(client_id, 256) || bad(secret, 1024) {
        return refused(
            StatusCode::BAD_REQUEST,
            "Check the client id and the client secret.",
        );
    }
    let accounts = hub.accounts();
    let current = match accounts.stored_vaultix().await {
        Ok(current) => current,
        Err(error) => {
            tracing::error!(target: "hub", "vaultix settings: {error}");
            return unavailable();
        }
    };
    let sealer = connections.sealer();
    // An empty client secret keeps the saved one, for the same Vaultix and client id.
    let sealed = if secret.is_empty() {
        current
            .filter(|c| c.url == url && c.client_id == client_id)
            .map(|c| c.sealed_secret)
            .unwrap_or_default()
    } else {
        sealer.seal(VAULTIX_SEALED_AS, secret)
    };
    let vaultix = StoredVaultix {
        url,
        client_id: client_id.to_string(),
        sealed_secret: sealed,
        enabled: form.enabled.is_some(),
    };
    if vaultix.enabled {
        let Some(opened) = sealer.open_value(VAULTIX_SEALED_AS, &vaultix.sealed_secret) else {
            return refused(
                StatusCode::BAD_REQUEST,
                "Give the machine identity's client secret.",
            );
        };
        if let Err(error) = connections.vaultix_sign_in(&vaultix, &opened).await {
            return refused(
                StatusCode::BAD_REQUEST,
                &format!("Nothing was saved: {}", error.message),
            );
        }
    }
    if let Err(error) = accounts.save_vaultix(&person.id, &vaultix).await {
        tracing::error!(target: "hub", "saving the vaultix setting: {error}");
        return unavailable();
    }
    see_other("/admin?saved=Vaultix#vaultix", &[])
}
