//! The updates domain's tests, a file per subject: the screen's answer, the operator's changes
//! (the wish written and every refusal), who may read and change, and the alerts. Over HTTP as
//! the router serves them, on a hosted hub whose control folder is a temporary directory, on the
//! test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

mod alerts;
mod answer;
mod changes;
mod permissions;

use std::path::{Path, PathBuf};

use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};

/// A hosted hub run by `github:42`, and the folder it shares with an updater (none when `share`
/// is false: its updates are managed elsewhere).
pub(super) struct World {
    pub(super) hub: Hosted,
    pub(super) control: PathBuf,
}

pub(super) async fn world(share: bool) -> Option<World> {
    let hub = hosted_with(None, |_, _| json!({ "operators": ["github:42"] })).await?;
    let control = hub.dir.path().join("control");
    if share {
        std::fs::create_dir_all(&control).unwrap();
        hub.hub.updates.share(&control);
    }
    Some(World { hub, control })
}

/// The operator signed in, as their browser's cookie, and their account.
pub(super) async fn operator(world: &World) -> (String, String) {
    let cookie =
        crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    let id = world.hub.config.owner_id().unwrap().to_string();
    (id, cookie)
}

/// `email`'s account holding the built-in role `role`, signed in: its id and its cookie.
pub(super) async fn holding(world: &World, email: &str, role: &str) -> (String, String) {
    let accounts = &world.hub.accounts;
    let account = accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    // The session a sign-in opens, and for staff the panel's own beside it (ADR 0011).
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        accounts.open_session(&account.id, None).await.unwrap(),
        accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, cookie)
}

/// What the Updates screen reads, as this hub's own page asks (`cookie` None: signed out).
pub(super) async fn get(world: &World, cookie: Option<&str>) -> (u16, Value) {
    let mut request = world
        .hub
        .http
        .get(format!("{}/api/v1/updates", world.hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change posted to `path` (`set` or `act`) from `origin`.
pub(super) async fn post_from(
    world: &World,
    path: &str,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Value) {
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/updates/{path}", world.hub.url))
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A change from this hub's own page.
pub(super) async fn post(world: &World, path: &str, cookie: &str, body: Value) -> (u16, Value) {
    post_from(world, path, cookie, &world.hub.url.clone(), body).await
}

/// Refused with `code` and `status`, leading back to the Updates screen.
pub(super) fn refused(answer: &(u16, Value), status: u16, code: &str) {
    let (got, body) = answer;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        !body["error"]["message"].as_str().unwrap().is_empty(),
        "{body}"
    );
    assert_eq!(body["error"]["next"], "/cloud/settings/updates", "{body}");
}

/// The updater's report, written as the updater writes it.
pub(super) fn report(control: &Path, status: &Value) {
    std::fs::write(control.join("status.json"), status.to_string()).unwrap();
}

/// The wish the hub wrote, as the updater reads it.
pub(super) fn wish(control: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(control.join("wish.json")).unwrap()).unwrap()
}

/// Everything in the control folder, by name: what a staged file left behind would show.
pub(super) fn files(control: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(control)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// A report from an updater on `main` that deployed `sha256:new` over `sha256:old`, at `now`:
/// `sha256:newer` waits, and a roll back would return to `sha256:old`.
pub(super) fn deployed_report(now: i64) -> Value {
    json!({
        "checked_at": now,
        "track": "ghcr.io/example/hub:main",
        "channel": "main",
        "tag": null,
        "paused": false,
        "running": { "digest": "sha256:new", "revision": "abc1234", "since": now - 600 },
        "newest": { "digest": "sha256:newer", "revision": "def5678" },
        "previous": { "digest": "sha256:old", "revision": "0a0a0a0" },
        "last": { "at": now, "outcome": "unchanged", "digest": "sha256:new" },
        "done": { "update_now": null, "roll_back": null, "backup_now": null },
        "history": [
            { "at": now - 600, "outcome": "deployed", "digest": "sha256:new", "revision": "abc1234" },
            { "at": now - 86_400, "outcome": "deployed", "digest": "sha256:old", "revision": "0a0a0a0" }
        ],
        "backups": [
            { "at": now - 3_600, "ok": true, "db_bytes": 1_000, "state_bytes": 2_000 }
        ],
        "notes": [ { "revision": "def5678", "title": "Faster sign-in" } ]
    })
}
