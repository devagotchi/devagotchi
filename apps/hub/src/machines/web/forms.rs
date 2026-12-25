//! "Add a machine" and "Revoke" on the Machines page (increment 29a). A signed-in person
//! names a machine and gets a one-time code for it, shown once in this response and never
//! put in a URL; the machine that enrolls with it belongs to that account alone. Forms
//! only, from this hub's own pages (`same_origin`), like the approvals page.

use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use axum::{Json, http::header, response::IntoResponse};
use serde::Deserialize;

use crate::identity::auth::AuthError;

use crate::{AppState, machines::devices};
use crate::{
    agenticff::web::approvals::same_origin,
    ui::web::{
        pages::{self, escape},
        routes::{Who, not_set_up, see_other, unavailable, who},
    },
};

#[derive(Deserialize)]
pub struct Named {
    name: String,
}

/// `added`, with the one audit line every door that adds a machine writes: the action's
/// (`machine_add`, the name `MACHINES_ADD` and its tool audit under), so this page's form
/// and an app's `POST /api/v1/machines` are on the record as the button and the tool are.
async fn audited(
    state: &AppState,
    owner: &crate::identity::Subject,
    name: &str,
    added: devagotchi_contracts::BridgeResult<(String, String)>,
) -> devagotchi_contracts::BridgeResult<(String, String)> {
    let action = crate::machines::http::MACHINES_ADD.audit_name();
    match state.hub.recorded(owner, action, "", name, added).await {
        Ok(rmcp::Json(added)) => Ok(added),
        Err(rmcp::Json(error)) => Err(error),
    }
}

/// The signed-in person behind a form post from this hub's own page, or the page to show.
async fn person(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<crate::identity::Subject, Box<Response>> {
    if state.web.is_none() && state.passkeys.is_none() {
        return Err(Box::new(not_set_up()));
    }
    if !same_origin(headers, &state.hub.config) {
        return Err(Box::new(pages::message(
            StatusCode::FORBIDDEN,
            "Not from this hub",
            "Use the Machines page itself.",
            Some(("/account", "Your machines")),
        )));
    }
    match who(state, headers).await {
        Who::Person(subject) => Ok(subject),
        Who::SignedOut => Err(Box::new(see_other("/auth/login?return_to=/account", &[]))),
        Who::Unavailable => Err(Box::new(unavailable())),
        Who::NotSetUp => Err(Box::new(not_set_up())),
    }
}

pub async fn add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Named>,
) -> Response {
    let owner = match person(&state, &headers).await {
        Ok(owner) => owner,
        Err(page) => return *page,
    };
    let name = form.name.trim().to_ascii_lowercase();
    let site = pages::site();
    let added = state.hub.add_own_machine(&owner, &name).await;
    match audited(&state, &owner, &name, added).await {
        Ok((stored, code)) => code_page(
            &state.hub.config.public_url,
            &name,
            &stored,
            &code,
            state.hub.downloads.is_some(),
        ),
        Err(error) => pages::message(
            match error.code.as_str() {
                "device_store" => StatusCode::SERVICE_UNAVAILABLE,
                "early_access" | "plan_limit" => StatusCode::FORBIDDEN,
                _ => StatusCode::CONFLICT,
            },
            match error.code.as_str() {
                "early_access" => &site.messages.access.waiting_title,
                "plan_limit" => &site.messages.access.limit_title,
                _ => "No code issued",
            },
            &error.message,
            Some(("/account", "Back to your machines")),
        ),
    }
}

pub async fn revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<Named>,
) -> Response {
    let owner = match person(&state, &headers).await {
        Ok(owner) => owner,
        Err(page) => return *page,
    };
    match state.hub.revoke_own_machine(&owner, form.name.trim()).await {
        Ok(_) => see_other("/account", &[]),
        Err(error) => pages::message(
            StatusCode::CONFLICT,
            "Not revoked",
            &error.message,
            Some(("/account", "Back to your machines")),
        ),
    }
}

/// The code, once, with what to run on the machine. The page is never cached. With a
/// downloads directory the hub hands out its own build: one line per OS (`/join`).
fn code_page(hub: &str, name: &str, stored: &str, code: &str, joinable: bool) -> Response {
    let until = pages::utc(crate::engine::system::now_secs() + devices::CODE_TTL_SECS);
    let product = escape(pages::site().name());
    let hub = hub.trim_end_matches('/');
    let (hub, name, stored, code) = (escape(hub), escape(name), escape(stored), escape(code));
    let how = if joinable {
        format!(
            "<p>Paste one line on that machine. It installs {product} for the user who runs it, gives \
the machine its own key, joins it as <strong>{name}</strong> and starts it, now and with the \
computer. The line works once, until {until}; this page is the only place it is shown.</p>\
<h2>Linux</h2><p class=\"meta\">No sudo needed:</p>\
<pre class=\"what\">curl -fsSL {hub}/join/{code} | sh</pre>\
<p class=\"meta\">A server, for a dedicated account that runs from boot: the same line with \
<code>| sudo sh</code>.</p>\
<h2>Windows</h2><p class=\"meta\">In PowerShell (no administrator needed):</p>\
<pre class=\"what\">irm {hub}/join/{code}.ps1 | iex</pre>"
        )
    } else {
        format!(
            "<p>This code adds one machine as <strong>{name}</strong>. It works once, until {until}, and \
this page is the only place it is shown.</p><pre class=\"what\">{code}</pre>\
<h2>Linux</h2><p class=\"meta\">With the {product} installer on that machine:</p>\
<pre class=\"what\">echo {code} | ./install-devagotchi.sh --hub {hub} --device {stored} --enroll --exec-policy account</pre>\
<h2>Windows</h2><p class=\"meta\">In PowerShell, next to the installer:</p>\
<pre class=\"what\">$env:DEVAGOTCHI_ENROLL_CODE = '{code}'; .\\install-devagotchi.ps1 -Autostart -ExecPolicy account -Hub {hub} -Device {stored}; Remove-Item Env:\\DEVAGOTCHI_ENROLL_CODE</pre>"
        )
    };
    pages::html(
        StatusCode::OK,
        "Add a machine",
        &format!(
            "<h1>Add {name}</h1>{how}\
<p class=\"note\">When it joins you get a notification on the phones you turned on, and it \
shows up under your machines. Only your account reaches it.</p>\
<p><a class=\"button\" href=\"/account\">Your machines</a></p>"
        ),
    )
}

fn json_reply(status: StatusCode, body: serde_json::Value) -> Response {
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

/// `POST /api/v1/machines` `{ "name": "..." }` with `Authorization: Bearer <token>`: the
/// same one-time code "Add a machine" issues, for an app the person is signed in to (the
/// site's Connect page). Bearer only, never the hub's cookie, so another site cannot
/// make a signed-in browser issue codes. The code is in this response once and nowhere else.
pub async fn add_json(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(form): Json<Named>,
) -> Response {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value
                .strip_prefix("Bearer ")
                .or_else(|| value.strip_prefix("bearer "))
        })
        .map(str::trim);
    let Some(token) = bearer else {
        return json_reply(
            StatusCode::UNAUTHORIZED,
            serde_json::json!({ "error": "signed_out" }),
        );
    };
    let owner = match state.verifier.verify(token).await {
        Ok(subject) => subject,
        Err(AuthError::Invalid(why)) => {
            crate::identity::bearer::log_refusal(why);
            return json_reply(
                StatusCode::UNAUTHORIZED,
                serde_json::json!({ "error": "invalid_token" }),
            );
        }
        Err(AuthError::Unavailable(_)) => {
            return json_reply(
                StatusCode::SERVICE_UNAVAILABLE,
                serde_json::json!({ "error": "issuer_unavailable" }),
            );
        }
    };
    let name = form.name.trim().to_ascii_lowercase();
    let added = state.hub.add_own_machine(&owner, &name).await;
    let code = match audited(&state, &owner, &name, added).await {
        Ok((_, code)) => code,
        Err(error) => {
            let status = match error.code.as_str() {
                "device_store" => StatusCode::SERVICE_UNAVAILABLE,
                "early_access" | "plan_limit" => StatusCode::FORBIDDEN,
                _ => StatusCode::CONFLICT,
            };
            return json_reply(
                status,
                serde_json::json!({ "error": error.code, "message": error.message }),
            );
        }
    };
    let hub = state.hub.config.public_url.trim_end_matches('/');
    let commands = state.hub.downloads.is_some().then(|| {
        serde_json::json!({
            "linux": crate::clients::mcp::join_line(hub, "linux", &code),
            "windows": crate::clients::mcp::join_line(hub, "windows", &code),
            "server": crate::clients::mcp::join_line(hub, "server", &code),
        })
    });
    json_reply(
        StatusCode::CREATED,
        serde_json::json!({
            "name": name,
            "code": code,
            "expires_at": crate::engine::system::now_secs() + devices::CODE_TTL_SECS,
            "commands": commands,
        }),
    )
}
