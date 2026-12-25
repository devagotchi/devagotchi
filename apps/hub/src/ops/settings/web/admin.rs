//! `/admin`: the hub's own settings, for its owner, grouped by what they are for and guided
//! step by step. Sign-in providers are set here (Google, GitHub, Sign in with Shippin through
//! Nomen, and any other OpenID Connect provider), and so is the ClickHouse AgenticFF sends its
//! board events to; both are stored in Postgres with their secrets sealed and take effect
//! without a restart. The page also says where AgenticFF keeps its boards (which Postgres,
//! which schema) and how to move them to a Postgres of your own. The other sections say what
//! is set and where to change it. Anyone but the owner gets an unknown path's answer.

use crate::engine::config::live::Group;
use crate::{
    AppState, engine::config::providers::ProviderConfig,
    identity::accounts::sign_in_settings::NewSignIn,
};
use crate::{
    agenticff::web::approvals::same_origin,
    commercial::tenancy::web::operator::hidden,
    identity::web::sign_in_cards,
    ops::settings::web::owner::{Shown, SignInForm, owner},
    ui::web::{
        pages::{self, Tab, escape},
        routes::{see_other, unavailable},
    },
};
use axum::{
    Form,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::Response,
};

pub(crate) use super::owner::is_owner;

/// Where AgenticFF keeps its boards: this hub's own store, and how to point it at a Postgres
/// the person already runs (it cannot move itself while it runs: its settings are in it).
fn database_card(store: &crate::engine::store::Store) -> String {
    let move_steps = "<ol class=\"connect-steps\">\
<li>Make a database for it in your Postgres, or use one that holds other things: the hub keeps its tables in a schema of their own and never touches the rest.</li>\
<li>Give it a login that may create a schema in that database. The hub then makes a role without BYPASSRLS for itself, so every tenant's rows stay apart.</li>\
<li>Set <code>DEVAGOTCHI_HUB_STORAGE_URL=postgres://user@host:5432/database</code> (the password from your secret store, not a file) and, for a schema other than <code>devagotchi</code>, <code>DEVAGOTCHI_HUB_STORAGE_SCHEMA</code>. Restart the hub.</li>\
<li>A new database starts empty. To keep this hub's boards and accounts, restore its backup into the new database first.</li></ol>";
    let (status, rows) = (
        "<span class=\"tag kind\">Postgres</span>",
        format!(
            "<ul class=\"rows\">{}{}{}</ul>",
            row("Database", store.place(), ""),
            row("Schema", store.schema().unwrap_or("devagotchi"), ""),
            row(
                "Tenants kept apart by the database",
                if store.enforced() { "Yes" } else { "No" },
                if store.enforced() {
                    ""
                } else {
                    "The hub's login may bypass row-level security. Run it as a role without superuser or BYPASSRLS."
                }
            ),
        ),
    );
    format!(
        "<details class=\"connector\" id=\"database\"><summary>Where AgenticFF keeps its boards {status}</summary>{rows}\
<p class=\"meta\">To use a Postgres you already run:</p>{move_steps}</details>"
    )
}

pub(super) fn row(label: &str, value: &str, how: &str) -> String {
    format!(
        "<li><strong>{}</strong> <span class=\"meta\">{}</span><p class=\"meta\">{}</p></li>",
        escape(label),
        escape(value),
        how
    )
}

pub async fn page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(shown): Query<Shown>,
) -> Response {
    if owner(&state, &headers).await.is_none() {
        return hidden();
    }
    let Some(hub) = &state.passkeys else {
        return hidden();
    };
    let stored = match hub.accounts().sign_in_settings().await {
        Ok(stored) => stored,
        Err(error) => {
            tracing::error!(target: "hub", "sign-in settings: {error}");
            return unavailable();
        }
    };
    let cards = sign_in_cards::render(&state, &stored, &hub.providers);
    let flash = shown
        .saved
        .as_deref()
        .map(|name| {
            format!(
                "<p class=\"note\" id=\"flash\" role=\"status\">Saved {}. It applies now.</p>",
                escape(name)
            )
        })
        .unwrap_or_default();
    let store = hub.accounts().store();
    let stored_clickhouse = match hub.accounts().clickhouse_setting().await {
        Ok(stored) => stored,
        Err(error) => {
            tracing::error!(target: "hub", "analytics settings: {error}");
            return unavailable();
        }
    };
    let health = match state.hub.boards.warehouse() {
        Some(warehouse) => Some(warehouse.health().await),
        None => None,
    };
    let database = database_card(store);
    let analytics = super::analytics::card(
        state.hub.config.clickhouse.as_ref(),
        stored_clickhouse.as_ref(),
        health.as_ref(),
    );
    let stored_sinks = match hub.accounts().stored_sinks().await {
        Ok(stored) => stored,
        Err(error) => {
            tracing::warn!(target: "hub", "signal sinks: {error}");
            return unavailable();
        }
    };
    let stored_vaultix = match hub.accounts().stored_vaultix().await {
        Ok(stored) => stored,
        Err(error) => {
            tracing::error!(target: "hub", "vaultix settings: {error}");
            return unavailable();
        }
    };
    let live = |group| super::live::card(&state, group);
    // Visits are counted only on a hosted hub, so only its owner sees how long they are kept.
    // A single environment offers local users; organizations remain on hosted hubs.
    let (visits, people_chip, people) = if state.hub.config.hosting().serves_customer_pages() {
        let orgs = row(
            "Organisations",
            "Members, teams, roles and invites",
            "<a href=\"/orgs\">Manage organisations</a>",
        );
        (
            live(Group::Analytics),
            "<a class=\"chip\" href=\"#people\">People</a>".to_string(),
            format!(
                "<section class=\"card\" id=\"people\"><h2>People</h2>{}<ul class=\"rows\">{orgs}</ul></section>",
                live(Group::SignUp)
            ),
        )
    } else {
        crate::identity::web::people::section()
    };
    let clients = format!("{} clients", devagotchi_connectors::all().len());
    let body = format!(
        "<h1>Hub settings</h1><p class=\"meta\">For this hub's owner. Changes apply as soon as you save.</p>{flash}\
<nav class=\"chips\" aria-label=\"Sections\"><a class=\"chip\" href=\"#sign-in\">Sign-in</a>\
<a class=\"chip\" href=\"#access\">AI access</a>{people_chip}\
<a class=\"chip\" href=\"#running\">Machines and workflows</a>\
<a class=\"chip\" href=\"#data\">Data and signals</a></nav>\
<section class=\"card\" id=\"sign-in\"><h2>Sign-in</h2><p class=\"note help\">How people sign in to this hub: \
Google, GitHub, Shippin, or any OpenID Connect provider. Shippin's switch is on once you save an issuer, or once install.sh --nomen set one; turn that switch off and the button goes. The issuer is the one you type; nothing is filled in for you. Secrets are encrypted in this hub's Postgres.</p>{cards}{passwords}\
{mail}{owner}</section>\
<section class=\"card\" id=\"access\"><h2>AI access</h2><ul class=\"rows\">{connect}{keys}{connections}</ul>{vaultix}</section>\
{people}\
<section class=\"card\" id=\"running\"><h2>Machines and workflows</h2>{machines}{workflows}</section>\
<section class=\"card\" id=\"data\"><h2>Data and signals</h2><p class=\"note help\">Where AgenticFF keeps its boards, \
and where it sends their events for statistics.</p><p><a href=\"/admin/audit\">{audit_title}</a></p>{telemetry}{feedback}{database}{analytics}{visits}{signals}{deploy_time}</section>",
        audit_title = escape(&pages::site().messages.app.hub_audit.title),
        deploy_time = super::live::deploy_time_card(),
        telemetry = crate::ops::telemetry::web::admin_line(&state),
        feedback = live(Group::Feedback),
        passwords = live(Group::Passwords),
        machines = live(Group::Machines),
        workflows = live(Group::Workflows),
        mail = format!(
            "{}<p class=\"note help\">Which provider sends this hub's email, a test, the last sends and the records its domain needs: <a href=\"/cloud/settings/email\">Cloud Admin › Settings › Email</a>.</p>",
            live(Group::Email)
        ),
        owner = live(Group::Owner),
        connect = row(
            "Connect an AI",
            &clients,
            "<a href=\"/connect\">Exact steps for each client</a>"
        ),
        keys = row(
            "API keys",
            "For agents that cannot sign in",
            "<a href=\"/app/keys\">Manage keys</a>"
        ),
        connections = row(
            "Connections",
            "Outside services agents and apps call through this hub",
            "<a href=\"/connections\">Your connections</a>"
        ),
        vaultix = crate::ops::settings::web::vaultix::card(stored_vaultix.as_ref()),
        signals = crate::ops::settings::web::sinks::card(&state, &stored_sinks),
    );
    let mut response = pages::app(StatusCode::OK, "Hub settings", &body, Tab::Me);
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    response
}

pub async fn save_sign_in(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(path): Path<String>,
    Form(form): Form<SignInForm>,
) -> Response {
    let Some(person) = owner(&state, &headers).await else {
        return hidden();
    };
    let Some(hub) = &state.passkeys else {
        return hidden();
    };
    let refused = |status: StatusCode, why: &str| {
        pages::message(status, "Not saved", why, Some(("/admin", "Hub settings")))
    };
    if !same_origin(&headers, &state.hub.config) {
        return refused(
            StatusCode::FORBIDDEN,
            "Change this from the hub's own settings page.",
        );
    }
    let accounts = hub.accounts();
    let current = match accounts.sign_in_settings().await {
        Ok(current) => current,
        Err(error) => {
            tracing::error!(target: "hub", "sign-in settings: {error}");
            return unavailable();
        }
    };
    // Which provider: a guided one, a new one by the name given, or one added before.
    let (name, kind) = if let Some((guide_name, kind)) = sign_in_cards::guide(&path) {
        (guide_name.to_string(), kind)
    } else if path == "new" {
        let name = form.name.trim().to_string();
        if sign_in_cards::is_guide(&name) || current.iter().any(|s| s.name == name) {
            return refused(
                StatusCode::CONFLICT,
                "A provider of that name is set up already; change it in its own card.",
            );
        }
        (name, "oidc")
    } else if current.iter().any(|s| s.name == path && s.kind == "oidc") {
        (path.clone(), "oidc")
    } else {
        return hidden();
    };
    let client_id = form.client_id.trim();
    let secret = form.client_secret.trim();
    let issuer = form.issuer.trim().trim_end_matches('/');
    let label = form.label.trim();
    let bad = |text: &str, max: usize| text.len() > max || text.chars().any(char::is_control);
    if client_id.is_empty()
        || bad(client_id, 512)
        || bad(secret, 2048)
        || bad(issuer, 512)
        || bad(label, 40)
    {
        return refused(
            StatusCode::BAD_REQUEST,
            "Paste the client ID from the provider.",
        );
    }
    if kind == "oidc" {
        // The config file's own rules: a name of [a-z0-9-], an https issuer.
        let described = serde_json::json!({
            "kind": "oidc", "name": name, "issuer": issuer, "client_id": client_id,
        });
        let checked = serde_json::from_value::<ProviderConfig>(described)
            .map_err(|error| error.to_string())
            .and_then(|config| config.check(&|_: &str| None));
        if let Err(why) = checked {
            let why = why
                .trim_start_matches(&format!("auth.providers {name}: "))
                .to_string();
            return refused(StatusCode::BAD_REQUEST, &format!("Not saved: {why}."));
        }
    }
    let sealed = if secret.is_empty() {
        match current.iter().find(|s| s.name == name) {
            Some(existing) => existing.sealed_secret.clone(),
            // An OpenID Connect provider may have a public client (PKCE only).
            None if kind == "oidc" => String::new(),
            None => return refused(StatusCode::BAD_REQUEST, "Paste the client secret too."),
        }
    } else {
        hub.providers.sealer().seal(&name, secret)
    };
    if let Err(error) = accounts
        .save_sign_in(
            &person.id,
            &NewSignIn {
                name: &name,
                kind,
                label,
                issuer: if kind == "oidc" { issuer } else { "" },
                client_id,
                sealed_secret: &sealed,
                enabled: form.enabled.is_some(),
            },
        )
        .await
    {
        tracing::error!(target: "hub", "saving a sign-in: {error}");
        return unavailable();
    }
    if let Err(error) = hub.reload_providers().await {
        tracing::error!(target: "hub", "applying sign-ins: {error}");
        return unavailable();
    }
    see_other(&format!("/admin?saved={name}#sign-in-{name}"), &[])
}
