//! `/admin` → Data and signals → the ClickHouse AgenticFF sends its board events to, for
//! statistics: its card and its save (`/admin/analytics`). Stored in Postgres with its password
//! sealed (`ops::analytics_settings`), checked before it is kept, in force without a restart.

use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};

use super::admin::row;
use crate::ops::warehouse;
use crate::{AppState, ops::analytics_settings::StoredClickHouse};
use crate::{
    agenticff::web::approvals::same_origin,
    commercial::tenancy::web::operator::hidden,
    ops::settings::web::owner::{AnalyticsForm, owner},
    ui::web::{
        pages::{self, escape},
        routes::{see_other, unavailable},
    },
};

/// The ClickHouse AgenticFF sends its board events to, for statistics: set here, or by the
/// hub's configuration (then shown, not changed, here).
pub(super) fn card(
    from_config: Option<&crate::engine::config::ClickHouseConfig>,
    stored: Option<&StoredClickHouse>,
    health: Option<&serde_json::Value>,
) -> String {
    let ready = health.is_some_and(|h| h["ready"] == true);
    let status = match (from_config.is_some(), health.is_some(), stored) {
        (true, _, _) => "<span class=\"tag kind\">On, from this hub's configuration</span>",
        (false, true, _) if ready => "<span class=\"tag kind\">On</span>",
        (false, true, _) => "<span class=\"tag\">On, not reaching ClickHouse</span>",
        (false, false, Some(_)) => "<span class=\"tag\">Off</span>",
        (false, false, None) => "<span class=\"tag\">Not set up</span>",
    };
    let live = health
        .map(|h| {
            let pending = h["pending"]
                .as_i64()
                .map(|n| n.to_string())
                .unwrap_or_else(|| "unknown".into());
            let last = h["last_export_at"]
                .as_u64()
                .map(pages::utc)
                .unwrap_or_else(|| "not yet".into());
            let error = h["last_error"]
                .as_str()
                .map(|e| row("Last refusal", e, ""))
                .unwrap_or_default();
            format!(
                "<ul class=\"rows\">{}{}{error}</ul>",
                row("Events waiting in Postgres", &pending, ""),
                row("Last sent", &last, ""),
            )
        })
        .unwrap_or_default();
    let steps = "<ol class=\"connect-steps\">\
<li>Use a ClickHouse this hub can reach: ClickHouse Cloud, or your own server. Give its HTTP interface: <code>https://host:8443</code> for Cloud, <code>http://host:8123</code> for your own.</li>\
<li>Give the hub a user that may create a database, or create the database yourself and give the user rights on it.</li>\
<li>Check and save. The hub checks it at once, makes the one table it needs, and sends your boards' events from then on. Your boards never wait for it: while ClickHouse is down the events wait in Postgres.</li></ol>";
    let body = if let Some(config) = from_config {
        format!(
            "<ul class=\"rows\">{}{}</ul><p class=\"note help\">Set by this hub's configuration (<code>DEVAGOTCHI_CLICKHOUSE_URL</code> or <code>clickhouse</code> in its config file). Change it there, or remove it there to set it here.</p>",
            row("ClickHouse", &config.url, ""),
            row("Database", &config.database, "")
        )
    } else {
        let url = stored.map(|s| s.url.as_str()).unwrap_or_default();
        let database = stored.map(|s| s.database.as_str()).unwrap_or("devagotchi");
        let user = stored.map(|s| s.user.as_str()).unwrap_or_default();
        let password_hint = if stored.is_some_and(|s| !s.sealed_password.is_empty()) {
            "Saved. Leave empty to keep it."
        } else {
            "If the user has one"
        };
        let enabled = stored.map(|s| s.enabled).unwrap_or(true);
        format!(
            "{steps}<form class=\"prefs\" method=\"post\" action=\"/admin/analytics\">\
<label>ClickHouse address<input type=\"url\" name=\"url\" autocomplete=\"off\" spellcheck=\"false\" value=\"{url}\" placeholder=\"https://\" required></label>\
<label>Database<input type=\"text\" name=\"database\" pattern=\"[a-z_][a-z0-9_]{{0,62}}\" maxlength=\"63\" autocomplete=\"off\" spellcheck=\"false\" value=\"{database}\" required></label>\
<label>User<input type=\"text\" name=\"user\" maxlength=\"128\" autocomplete=\"off\" spellcheck=\"false\" value=\"{user}\" placeholder=\"default\"></label>\
<label>Password<input type=\"password\" name=\"password\" autocomplete=\"new-password\" placeholder=\"{password_hint}\"></label>\
<label class=\"check\"><input type=\"checkbox\" name=\"enabled\" value=\"on\"{checked}><span>Send board events to this ClickHouse</span></label>\
<p class=\"actions\"><button class=\"approve\" type=\"submit\">Check and save</button></p></form>",
            url = escape(url),
            database = escape(database),
            user = escape(user),
            checked = if enabled { " checked" } else { "" },
        )
    };
    format!(
        "<details class=\"connector\" id=\"analytics\"{open}><summary>Statistics: ClickHouse {status}</summary>{live}{body}</details>",
        open = if health.is_some() || from_config.is_some() {
            ""
        } else {
            " open"
        },
    )
}

pub async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AnalyticsForm>,
) -> Response {
    let Some(person) = owner(&state, &headers).await else {
        return hidden();
    };
    let Some(hub) = &state.passkeys else {
        return hidden();
    };
    let refused = |status: StatusCode, why: &str| {
        pages::message(
            status,
            "Not saved",
            why,
            Some(("/admin#analytics", "Hub settings")),
        )
    };
    if !same_origin(&headers, &state.hub.config) {
        return refused(
            StatusCode::FORBIDDEN,
            "Change this from the hub's own settings page.",
        );
    }
    if state.hub.config.clickhouse.is_some() {
        return refused(
            StatusCode::CONFLICT,
            "This hub's configuration sets ClickHouse (DEVAGOTCHI_CLICKHOUSE_URL or clickhouse in its config file). Change it there, or remove it there to set it here.",
        );
    }
    let accounts = hub.accounts();
    let store = accounts.store().clone();
    let url = form.url.trim().trim_end_matches('/');
    let database = match form.database.trim() {
        "" => "devagotchi",
        database => database,
    };
    let user = form.user.trim();
    let password = form.password.trim();
    let bad = |text: &str, max: usize| text.len() > max || text.chars().any(char::is_control);
    let address_ok = (url.starts_with("https://") || url.starts_with("http://"))
        && !url.contains('@')
        && url
            .parse::<axum::http::Uri>()
            .is_ok_and(|uri| uri.host().is_some());
    if !address_ok || bad(url, 512) {
        return refused(
            StatusCode::BAD_REQUEST,
            "Give ClickHouse's HTTP interface, like https://host:8443 or http://host:8123, with no user or password in it.",
        );
    }
    if !crate::engine::store::valid_schema(database) {
        return refused(
            StatusCode::BAD_REQUEST,
            "A database name is 1 to 63 of a-z, 0-9 and _, not starting with a digit.",
        );
    }
    if bad(user, 128) || bad(password, 1024) || user.contains(char::is_whitespace) {
        return refused(StatusCode::BAD_REQUEST, "Check the user and password.");
    }
    let current = match accounts.clickhouse_setting().await {
        Ok(current) => current,
        Err(error) => {
            tracing::error!(target: "hub", "analytics settings: {error}");
            return unavailable();
        }
    };
    let sealer = hub.sealer();
    // An empty password keeps the saved one, when the address and user are the same.
    let kept = current
        .as_ref()
        .filter(|c| c.url == url && c.user == user)
        .map(|c| c.sealed_password.clone())
        .unwrap_or_default();
    let sealed = if password.is_empty() {
        kept
    } else {
        sealer.seal(warehouse::SEALED_AS, password)
    };
    let setting = StoredClickHouse {
        url: url.to_string(),
        database: database.to_string(),
        user: user.to_string(),
        sealed_password: sealed,
        enabled: form.enabled.is_some(),
        updated_at: 0,
        updated_by: String::new(),
    };
    if setting.enabled {
        let password = sealer.open_value(warehouse::SEALED_AS, &setting.sealed_password);
        if let Err(error) =
            warehouse::start_checked(&state.hub.boards, store, &setting.config(), password).await
        {
            return refused(
                StatusCode::BAD_REQUEST,
                &format!(
                    "ClickHouse did not take it, so nothing was saved: {}",
                    error.message
                ),
            );
        }
    } else {
        state.hub.boards.set_warehouse(None);
    }
    if let Err(error) = accounts.save_clickhouse(&person.id, &setting).await {
        tracing::error!(target: "hub", "saving the ClickHouse setting: {error}");
        return unavailable();
    }
    see_other("/admin?saved=ClickHouse#analytics", &[])
}
