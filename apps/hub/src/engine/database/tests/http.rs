//! Settings › Database over HTTP, as Cloud Admin's page calls it, on the test Postgres (a pgvector
//! server, as CI's and the local test container are): staff read the database's version, size,
//! connections and their limit, health, pgvector's version and every migration history at the
//! level this build carries, and `/healthz` names pgvector too; the vault lists each secret the
//! service keeps sealed by the name it is sealed under, with its domain, table, time and hint,
//! and no answer carries a secret or its sealed form; customers and the signed out find nothing.

use reqwest::header;
use serde_json::Value;

use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};
use crate::connections::store::Held;
use crate::identity::accounts::sign_in_settings::NewSignIn;

/// An account signed up with a password, let in, holding `role` if any, signed in: its browser's
/// cookies (its session and the panel's beside it, as a sign-in leaves them).
async fn person(hub: &Hosted, email: &str, role: Option<&str>) -> String {
    let account = hub
        .accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    hub.accounts
        .admit(std::slice::from_ref(&account.tenant), None, "server")
        .await
        .unwrap();
    if let Some(role) = role {
        hub.accounts
            .authz()
            .grant(&account.id, role, "server", None)
            .await
            .unwrap();
    }
    format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(&account.id, None).await.unwrap(),
        hub.accounts.open_staff_session(&account.id).await.unwrap()
    )
}

/// `path` read from the panel's own page, as `cookie`'s browser: its status and body.
async fn get(hub: &Hosted, path: &str, cookie: Option<&str>) -> (u16, String) {
    let mut request = hub
        .http
        .get(format!("{}{path}", hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.text().await.unwrap())
}

fn json(body: &str) -> Value {
    serde_json::from_str(body).unwrap_or_else(|_| panic!("not JSON: {body}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn staff_read_the_database_with_pgvector_and_every_history_and_customers_find_nothing() {
    let hub = or_skip!(hub_on(None, None));
    let owner = operator_cookie(&hub).await;
    let read_only = person(&hub, "ro@example.com", Some("read-only")).await;
    let customer = person(&hub, "carol@example.com", None).await;

    let (status, body) = get(&hub, "/api/v1/database", Some(&owner)).await;
    assert_eq!(status, 200, "{body}");
    let answer = json(&body);
    let major = answer["server"]["major"].as_u64().unwrap();
    assert!(major >= 18, "{answer}");
    assert!(
        answer["server"]["version"]
            .as_str()
            .unwrap()
            .starts_with(&major.to_string())
    );
    assert!(answer["server"]["size_bytes"].as_u64().unwrap() > 0);
    assert!(!answer["server"]["place"].as_str().unwrap().contains('@'));
    let connections = &answer["connections"];
    let (in_use, here, limit) = (
        connections["in_use"].as_u64().unwrap(),
        connections["here"].as_u64().unwrap(),
        connections["limit"].as_u64().unwrap(),
    );
    assert!(here >= 1 && in_use >= here && limit > in_use, "{answer}");
    assert_eq!(answer["health"]["read_only"], false);
    assert_eq!(answer["health"]["tenant_rls"], true);
    // pgvector is there, with its version, among the database's extensions.
    let vector = &answer["wanted"][0];
    assert_eq!(vector["name"], "vector", "{answer}");
    assert!(
        vector["missing"].is_null(),
        "this test runs on a pgvector server (tests/throwaway_postgres.sh, pgvector/pgvector): {vector}"
    );
    let version = vector["version"].as_str().unwrap();
    assert!(
        answer["extensions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|extension| extension["name"] == "vector" && extension["version"] == version)
    );
    assert_eq!(vector["needed_by"][0], "search_by_meaning");
    // Every history at the level this build carries: the hub's own includes 0078, pgvector's.
    let histories = answer["histories"].as_array().unwrap();
    let kinds: Vec<&str> = histories
        .iter()
        .map(|history| history["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["hub", "boards", "store"], "{answer}");
    for history in histories {
        assert_eq!(history["newest"], history["known"], "{history}");
    }
    assert!(histories[0]["newest"].as_u64().unwrap() >= 78);

    // `/healthz` names it too.
    let (_, health) = get(&hub, "/healthz", None).await;
    let health = json(&health);
    assert_eq!(
        health["store"]["extensions"]["vector"]["version"], version,
        "{health}"
    );

    // Staff whose role holds service:read read it; a customer and the signed out find nothing.
    let (status, _) = get(&hub, "/api/v1/database", Some(&read_only)).await;
    assert_eq!(status, 200);
    for (path, cookie) in [
        ("/api/v1/database", Some(customer.as_str())),
        ("/api/v1/database/vault", Some(customer.as_str())),
        ("/api/v1/database", None),
        ("/api/v1/database/vault", None),
    ] {
        let (status, body) = get(&hub, path, cookie).await;
        assert_eq!(
            (status, json(&body)["error"]["code"].as_str()),
            (404, Some("not_found")),
            "{path}: {body}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_vault_lists_each_sealed_secret_by_name_and_no_answer_carries_one() {
    let hub = or_skip!(hub_on(None, None));
    let owner = operator_cookie(&hub).await;
    let sealer = hub.passkeys.as_ref().unwrap().sealer();
    let (client_secret, key) = ("google-client-secret-1", "re_live_key_never_shown_4f2a");
    let sealed_secret = sealer.seal("google", client_secret);
    hub.accounts
        .save_sign_in(
            "github:42",
            &NewSignIn {
                name: "google",
                kind: "google",
                label: "",
                issuer: "",
                client_id: "client.apps.example.com",
                sealed_secret: &sealed_secret,
                enabled: true,
            },
        )
        .await
        .unwrap();
    let home = hub.accounts.home_tenant().await.unwrap();
    let sealed_key = sealer.seal(
        &crate::connections::Connections::sealed_as(&home, "resend"),
        key,
    );
    hub.accounts
        .save_connection(
            &home,
            "github:42",
            "resend",
            "resend",
            Held::Sealed {
                key: &sealed_key,
                hint: "4f2a",
            },
        )
        .await
        .unwrap();
    // A customer's own key is theirs: not listed for the service's staff.
    let carol = hub
        .accounts
        .sign_up_password("carol@example.com", "a long enough password")
        .await
        .unwrap();
    let carols = sealer.seal(
        &crate::connections::Connections::sealed_as(&carol.tenant, "stripe"),
        "carols-own-key",
    );
    hub.accounts
        .save_connection(
            &carol.tenant,
            &carol.id,
            "stripe",
            "stripe",
            Held::Sealed {
                key: &carols,
                hint: "9z9z",
            },
        )
        .await
        .unwrap();

    let (status, body) = get(&hub, "/api/v1/database/vault", Some(&owner)).await;
    assert_eq!(status, 200, "{body}");
    for never in [client_secret, key, &sealed_secret, &sealed_key, &carols] {
        assert!(!body.contains(never), "{body}");
    }
    let answer = json(&body);
    let secrets = answer["secrets"].as_array().unwrap();
    let names: Vec<&str> = secrets
        .iter()
        .map(|secret| secret["name"].as_str().unwrap())
        .collect();
    let resend = format!("connection:{home}:resend");
    assert_eq!(names, [resend.as_str(), "google"], "{answer}");
    assert_eq!(secrets[0]["domain"], "connections");
    assert_eq!(secrets[0]["table"], "connector_keys");
    assert_eq!(secrets[0]["hint"], "4f2a");
    assert!(secrets[0]["sealed_at"].as_u64().unwrap() > 0);
    assert_eq!(secrets[1]["domain"], "identity");
    assert_eq!(secrets[1]["what"], "sign_in_secret");
    assert_eq!(secrets[1]["table"], "auth_sign_in_settings");
    assert!(secrets[1]["hint"].is_null());
    // Its database answer carries nothing secret either.
    let (_, database) = get(&hub, "/api/v1/database", Some(&owner)).await;
    for never in [client_secret, key, &sealed_secret, &sealed_key] {
        assert!(!database.contains(never));
    }
}
