//! The join domain's HTTP for a machine added with no join code (free-edition plan, D2):
//! the `/add` scripts, then the device grant their link asks for.
//!
//! `/add`: the one line that adds a machine with no join code, as Desktop Commander's
//! remote device is added. `curl -fsSL <hub>/add/<name> | sh` (Linux and macOS: the script
//! picks the Mac's installer and archive on Darwin) and `irm <hub>/add/<name>.ps1 | iex`
//! (Windows) install for the user who runs them, with no
//! sudo and no administrator, start with the computer, and join once the machine's person
//! approves the code it shows on `/device` (below). Without a name (`/add`, `/add.ps1`)
//! the machine asks to join under its own host name. The line carries no secret: what lets
//! the machine in is the person's approval in the browser where they are signed in.
//!
//! The script holds the hub's URL, the name, the build version and the SHA-256 of every file
//! it downloads from this hub's `/dist`, each checked against a strict pattern and written in
//! single quotes, as `/join/<code>`'s are.
//!
//! The device grant: the one line from `/add` installs for the user who runs it, then `devagotchi link connect` asks here for a device
//! grant (RFC 8628, the hub's own: `identity/accounts/oauth/device.rs`) with the name it joins
//! as, shows the person the code and `/device`, and polls. The person approves it on `/device`
//! in the browser where they are signed in; the next poll is answered with a one-time join
//! code issued to the approving account (`Hub::add_own_machine`, as "Add a machine" and
//! `machine_add` issue them), which the link spends in its hello like any other. So the
//! approval is the device grant, the binding is the join code, and the machine never holds a
//! person's token.
//!
//! - `POST /join/device` `{"name": "web-1"}`: the device code, the user code and where to
//!   approve it.
//! - `POST /join/device/token` `{"device_code": "dgd_…"}`: `authorization_pending`,
//!   `slow_down`, `access_denied` or `expired_token` (400, RFC 8628 §3.5), or once approved
//!   `{"device", "name", "code"}`: the name it is stored under, the name its person knows it
//!   by, and the code. A refusal to add it (a limit, a name in use) is the hub's coded error.
//!
//! Open to anyone, as `/join/<code>` is: a machine has no account yet. Nothing joins until a
//! signed-in person approves the code on this hub's own page.

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;

use super::{Shell, fill, safe_url, text};
use crate::{
    AppState,
    engine::config::valid_name,
    identity::{
        accounts::oauth::MachinePoll,
        web::{device::device_wait, oauth::oauth_error},
    },
    machines::downloads::Downloads,
};

const SH: &str = include_str!("add.sh");
const PS1: &str = include_str!("add.ps1");

/// The `/add` script for `shell`, joining as `name` (`None`: the machine's host name). `None`
/// when a value could not be written safely, or the hub lacks that installer.
pub fn add_script(
    shell: Shell,
    hub: &str,
    name: Option<&str>,
    downloads: &Downloads,
) -> Option<String> {
    let hub = hub.trim_end_matches('/');
    if !safe_url(hub) || name.is_some_and(|name| !valid_name(name)) {
        return None;
    }
    let (template, installer) = match shell {
        Shell::Sh => (SH, "install-devagotchi.sh"),
        Shell::PowerShell => (PS1, "install-devagotchi.ps1"),
    };
    downloads.sha256(installer)?;
    Some(fill(
        template,
        hub,
        downloads,
        &[("@NAME@", name.unwrap_or_default().to_string())],
    ))
}

/// The one line `machine_add` and the pages hand out for `os` (`linux`, `macos` or `windows`):
/// Linux and macOS share one, which picks its installer by `uname -s`.
pub(crate) fn add_line(hub: &str, os: &str, name: &str) -> String {
    let hub = hub.trim_end_matches('/');
    match os {
        "windows" => format!("irm {hub}/add/{name}.ps1 | iex"),
        _ => format!("curl -fsSL {hub}/add/{name} | sh"),
    }
}

async fn serve(state: &AppState, shell: Shell, name: Option<&str>) -> Response {
    let Some(downloads) = state.hub.downloads.clone() else {
        return text(
            StatusCode::NOT_FOUND,
            "this hub hands out no builds\n".into(),
        );
    };
    if state.passkeys.is_none() {
        return text(
            StatusCode::NOT_FOUND,
            "this hub has no accounts to approve a machine with; add it with a join code\n".into(),
        );
    }
    match add_script(shell, &state.hub.config.public_url, name, &downloads) {
        Some(body) => text(StatusCode::OK, body),
        None if name.is_some_and(|name| !valid_name(name)) => text(
            StatusCode::NOT_FOUND,
            "a machine name is 1 to 63 lowercase letters, digits and dashes\n".into(),
        ),
        None => text(
            StatusCode::INTERNAL_SERVER_ERROR,
            "this hub could not write that script\n".into(),
        ),
    }
}

/// `/add`: this Linux machine or Mac, by its host name.
pub async fn this_machine(State(state): State<AppState>) -> Response {
    serve(&state, Shell::Sh, None).await
}

/// `/add.ps1`: this Windows PC, by its name.
pub async fn this_pc(State(state): State<AppState>) -> Response {
    serve(&state, Shell::PowerShell, None).await
}

/// `/add/<name>` (Linux and macOS) and `/add/<name>.ps1` (Windows).
pub async fn named(State(state): State<AppState>, Path(asked): Path<String>) -> Response {
    let (name, shell) = match asked.strip_suffix(".ps1") {
        Some(name) => (name, Shell::PowerShell),
        None => (asked.strip_suffix(".sh").unwrap_or(&asked), Shell::Sh),
    };
    serve(&state, shell, Some(name)).await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Poll {
    device_code: String,
}

fn no_accounts() -> Response {
    oauth_error(
        StatusCode::NOT_FOUND,
        "not_found",
        "this hub has no accounts to approve a machine with; add it with a join code (machine_add)",
    )
}

fn store_failed() -> Response {
    oauth_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "temporarily_unavailable",
        "the hub could not reach its store; try again",
    )
}

/// A device grant for a machine that asks to join as `name`.
pub async fn start(State(state): State<AppState>, Json(asked): Json<Asked>) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return no_accounts();
    };
    let name = asked.name.trim().to_ascii_lowercase();
    match hub.accounts().start_machine_device(&name).await {
        Ok(started) => {
            let base = state.hub.config.public_url.trim_end_matches('/');
            let mut response = Json(json!({
                "device_code": started.device_code,
                "user_code": started.user_code,
                "verification_uri": format!("{base}/device"),
                "verification_uri_complete": format!("{base}/device?code={}", started.user_code),
                "expires_in": started.expires_in,
                "interval": started.interval,
            }))
            .into_response();
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            response
        }
        Err(error) if error.code == "invalid_name" => {
            oauth_error(StatusCode::BAD_REQUEST, "invalid_name", &error.message)
        }
        Err(error) if error.code == "slow_down" => {
            oauth_error(StatusCode::TOO_MANY_REQUESTS, "slow_down", &error.message)
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            store_failed()
        }
    }
}

/// The machine's poll: why not yet, or the join code its approver's account was issued.
pub async fn token(State(state): State<AppState>, Json(poll): Json<Poll>) -> Response {
    let Some(hub) = state.passkeys.clone() else {
        return no_accounts();
    };
    let (account, machine) = match hub.accounts().poll_machine_device(&poll.device_code).await {
        Ok(MachinePoll::Waiting(why)) => {
            return oauth_error(StatusCode::BAD_REQUEST, why, device_wait(why));
        }
        Ok(MachinePoll::Approved { account, machine }) => (account, machine),
        Err(error) if error.code == "account_disabled" => {
            return oauth_error(StatusCode::FORBIDDEN, &error.code, &error.message);
        }
        Err(error) => {
            tracing::error!(target: "hub", "account store: {}", error.message);
            return store_failed();
        }
    };
    let subject = hub.accounts().subject(&account, "device");
    match state.hub.add_own_machine(&subject, &machine).await {
        Ok((device, code)) => {
            let mut response = Json(json!({
                "device": device,
                "name": machine,
                "code": code,
            }))
            .into_response();
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            response
        }
        Err(error) => oauth_error(
            match error.code.as_str() {
                "device_store" => StatusCode::SERVICE_UNAVAILABLE,
                "early_access" | "plan_limit" => StatusCode::FORBIDDEN,
                _ => StatusCode::CONFLICT,
            },
            &error.code,
            &error.message,
        ),
    }
}
