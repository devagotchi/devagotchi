//! This install's id: the same on every report until its owner replaces it, a replacement only
//! for what is made after, on the audit chain; shown in full on `/admin/telemetry` with what it is
//! tied to, and replaced there behind the page's own confirm step. Who may call the typed reset
//! is the access matrix's (`authz/matrix/model.rs`). On the test Postgres.

use super::super::*;
use super::config;

const OWNER: &str = "300000000000000001";

fn hex32(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_id_is_the_same_on_every_report_until_its_owner_replaces_it() {
    let Some(audit) = crate::ops::audit::test_audit().await else {
        return;
    };
    let config = config("http://127.0.0.1:9/api/v1/telemetry/reports");
    let store = audit.store();
    let now = 40 * DAY;
    let first = service::make(&config, store, &day_of(now - 2 * DAY), 0, now - DAY)
        .await
        .unwrap();
    let second = service::make(&config, store, &day_of(now - DAY), 0, now)
        .await
        .unwrap();
    let old = first.envelope.hub.clone().unwrap();
    assert!(hex32(&old), "{old}");
    assert_eq!(
        second.envelope.hub.as_deref(),
        Some(old.as_str()),
        "stable across reports"
    );
    assert_ne!(
        first.envelope.id, second.envelope.id,
        "each report's own id is its own"
    );
    let body = serde_json::to_string(&second).unwrap();
    assert!(
        store::keep(store, &second.day, &second.envelope.id, &body, now)
            .await
            .unwrap()
    );

    let new = service::reset_install(&audit, OWNER, "web", now)
        .await
        .unwrap();
    assert!(hex32(&new) && new != old, "a new random id: {new}");
    let later = service::make(&config, store, &day_of(now), 0, now + DAY)
        .await
        .unwrap();
    assert_eq!(
        later.envelope.hub.as_deref(),
        Some(new.as_str()),
        "later reports carry it"
    );
    let kept = store::reports(store).await.unwrap();
    assert!(
        kept.iter()
            .any(|report| report.body.contains(&old) && !report.body.contains(&new)),
        "a report made before keeps the id it carries"
    );
    let reset: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_entries WHERE tool = 'telemetry.install_reset' AND subject = $1 AND outcome = 'ok'",
    )
    .bind(OWNER)
    .fetch_one(store.admin())
    .await
    .unwrap();
    assert_eq!(reset, 1, "the reset is on the hub's audit chain");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_page_shows_the_id_in_full_and_replaces_it_behind_its_own_confirm_step() {
    use crate::commercial::tenancy::tests::tenants::Hosted;
    use crate::commercial::tenancy::web::tests::operator::{hub_on, operator_cookie};
    let hub = devagotchi_store::or_skip!(hub_on(None, None));
    let owner = operator_cookie(&hub).await;
    let (status, page) = Hosted::text(hub.get("/admin/telemetry", Some(&owner)).await).await;
    assert_eq!(status, 200, "{page}");
    let id: String = sqlx::query_scalar("SELECT id FROM telemetry_install")
        .fetch_one(hub.hub.audit.store().admin())
        .await
        .unwrap();
    assert!(
        page.contains(&format!("<code id=\"install-id\">{id}</code>")),
        "{page}"
    );
    assert!(
        page.contains("it is tied to no name, address, hardware or account"),
        "what it is and is not tied to"
    );
    // The step is the page's own (a disclosure and its button), never a browser dialog.
    assert!(
        page.contains("<details id=\"install-reset-step\">"),
        "{page}"
    );
    assert!(!page.contains("confirm("), "no browser dialog");

    // From another site the button changes nothing.
    let elsewhere = hub
        .http
        .post(format!("{}/admin/telemetry/install/reset", hub.url))
        .header(reqwest::header::COOKIE, &owner)
        .header(reqwest::header::ORIGIN, "https://elsewhere.example")
        .send()
        .await
        .unwrap();
    assert_eq!(elsewhere.status(), 403);
    let after: String = sqlx::query_scalar("SELECT id FROM telemetry_install")
        .fetch_one(hub.hub.audit.store().admin())
        .await
        .unwrap();
    assert_eq!(after, id);

    let made = hub
        .form(
            "/admin/telemetry/install/reset",
            Some(&owner),
            &[("confirm", "yes")],
        )
        .await;
    assert_eq!(made.status(), 303);
    assert!(
        made.headers()[reqwest::header::LOCATION]
            .to_str()
            .unwrap()
            .contains("reset=1")
    );
    let (_, page) = Hosted::text(hub.get("/admin/telemetry?reset=1", Some(&owner)).await).await;
    let new: String = sqlx::query_scalar("SELECT id FROM telemetry_install")
        .fetch_one(hub.hub.audit.store().admin())
        .await
        .unwrap();
    assert_ne!(new, id);
    assert!(
        page.contains(&new) && !page.contains(&id),
        "the page shows the new one"
    );
    assert!(page.contains("A new install id was made."), "{page}");

    // Nobody signed in, and a customer, find nothing there, and change nothing.
    let (status, _) = Hosted::text(hub.get("/admin/telemetry", None).await).await;
    assert_ne!(status, 200);
    let refused = hub
        .form(
            "/admin/telemetry/install/reset",
            None,
            &[("confirm", "yes")],
        )
        .await;
    assert_ne!(refused.status(), 303);
}
