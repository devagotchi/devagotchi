//! A hosted hub that lists a suffix, over HTTP: every new tenant has an address, a request on
//! it is that tenant's, a host nobody holds is refused, and a credential works only where it
//! belongs.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::super::{model::HostKind, store};
use crate::commercial::tenancy::tests::hosted::{Hosted, Person, hosted_with, query_param};
use crate::engine::store::transaction;

const SUFFIX: &str = "hub.example";

async fn hub() -> Option<Hosted> {
    hosted_with(None, |_, _| {
        json!({"tenancy": {
            "mode": "multi",
            "domains": [SUFFIX],
            "starts_per_hour": 100,
            "anonymous_connect": true
        }})
    })
    .await
}

/// The tenant `person`'s token is for, and the one address it has.
async fn address(hub: &Hosted, person: &Person) -> (String, String) {
    let grant = hub
        .accounts
        .verify_access(&person.token)
        .await
        .unwrap()
        .unwrap();
    let tenant = grant.account.tenant.clone();
    let hosts = store::hosts_of(hub.accounts.store(), &tenant)
        .await
        .unwrap();
    assert_eq!(hosts.len(), 1, "{hosts:?}");
    assert_eq!(hosts[0].1, HostKind::Random);
    (tenant, hosts[0].0.clone())
}

/// An MCP initialize with `token`, as if the request came to `host` (the hub's own when
/// `None`): its status.
async fn mcp(hub: &Hosted, host: Option<&str>, token: &str) -> StatusCode {
    let mut request = hub
        .http
        .post(format!("{}/mcp", hub.url))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::ACCEPT, "application/json, text/event-stream")
        .json(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}}}),
        );
    if let Some(host) = host {
        request = request.header(header::HOST, host);
    }
    request.send().await.unwrap().status()
}

/// `person`'s browser connects an AI client for `resource`: the token endpoint's answer.
async fn connect(hub: &Hosted, person: &Person, resource: &str) -> Value {
    let redirect = "http://127.0.0.1:9/callback";
    let registered: Value = hub
        .http
        .post(format!("{}/oauth/register", hub.url))
        .json(&json!({"client_name": "Second client", "redirect_uris": [redirect]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let client = registered["client_id"].as_str().unwrap().to_string();
    let verifier = "v".repeat(64);
    let challenge = crate::identity::accounts::oauth::s256(&verifier);
    let answer = hub
        .form(
            "/oauth/authorize",
            Some(&person.cookie),
            &crate::identity::web::consent::approval_form(&[
                ("client_id", client.as_str()),
                ("redirect_uri", redirect),
                ("code_challenge", challenge.as_str()),
                ("resource", resource),
                ("scope", "mcp offline_access"),
                ("state", "s1"),
                ("decision", "approve"),
            ]),
        )
        .await;
    let location = crate::ui::web::tests::location(&answer);
    let Some(code) = query_param(&location, "code") else {
        return json!({"refused_at": "authorize", "location": location});
    };
    hub.http
        .post(format!("{}/oauth/token", hub.url))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect),
            ("client_id", client.as_str()),
            ("code_verifier", verifier.as_str()),
            ("resource", resource),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tenant_has_an_address_and_only_its_own_credentials_work_there() {
    let Some(hub) = hub().await else {
        return;
    };
    let alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Codex").await;
    let (_, alice_host) = address(&hub, &alice).await;
    let (_, bob_host) = address(&hub, &bob).await;
    assert_ne!(alice_host, bob_host);
    for host in [&alice_host, &bob_host] {
        let label = host.strip_suffix(&format!(".{SUFFIX}")).unwrap();
        assert!(crate::identity::names::valid_label(label), "{host}");
    }

    // Discovery on a tenant's host names that host, and the hub's own sign-in.
    let metadata: Value = hub
        .http
        .get(format!(
            "{}/.well-known/oauth-protected-resource/mcp",
            hub.url
        ))
        .header(header::HOST, &alice_host)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(metadata["resource"], format!("http://{alice_host}/mcp"));
    assert_eq!(metadata["authorization_servers"][0], hub.url.as_str());

    // A host nobody holds is refused, before anything else.
    let nobody = hub
        .http
        .get(format!("{}/healthz", hub.url))
        .header(header::HOST, format!("nobody-here-11.{SUFFIX}"))
        .send()
        .await
        .unwrap();
    assert_eq!(nobody.status(), StatusCode::NOT_FOUND);

    // A token issued for the hub's own address works there, and not on a tenant's host.
    assert_eq!(mcp(&hub, None, &alice.token).await, StatusCode::OK);
    assert_eq!(
        mcp(&hub, Some(&alice_host), &alice.token).await,
        StatusCode::UNAUTHORIZED
    );

    // A token issued for Alice's address works there only.
    let at_alice = connect(&hub, &alice, &format!("http://{alice_host}/mcp")).await;
    let token = at_alice["access_token"]
        .as_str()
        .unwrap_or_else(|| panic!("{at_alice}"));
    assert_eq!(mcp(&hub, Some(&alice_host), token).await, StatusCode::OK);
    assert_eq!(mcp(&hub, None, token).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        mcp(&hub, Some(&bob_host), token).await,
        StatusCode::UNAUTHORIZED
    );

    // Bob's credential never works on Alice's address, and he gets no token for it.
    assert_eq!(
        mcp(&hub, Some(&alice_host), &bob.token).await,
        StatusCode::UNAUTHORIZED
    );
    let refused = connect(&hub, &bob, &format!("http://{alice_host}/mcp")).await;
    assert!(refused.get("access_token").is_none(), "{refused}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_label_is_one_namespace_and_tenants_without_an_address_get_one() {
    let Some(hub) = hub().await else {
        return;
    };
    let alice = hub.first_connect("Claude").await;
    let (tenant, _) = address(&hub, &alice).await;
    let db = hub.accounts.store();

    // The same label on another suffix is a clash.
    let inserted: Vec<u64> = transaction!(db, |c| {
        db.scope(c, &tenant).await?;
        let mut made = Vec::new();
        for suffix in ["a.example", "b.example"] {
            made.push(
                sqlx::query(
                    "INSERT INTO tenancy_hosts (host, tenant_id, kind, label, suffix, created_at)
                     VALUES ($1, $2, 'username', 'same-name', $3, 1) ON CONFLICT DO NOTHING",
                )
                .bind(format!("same-name.{suffix}"))
                .bind(&tenant)
                .bind(suffix)
                .execute(&mut *c)
                .await?
                .rows_affected(),
            );
        }
        Ok(made)
    })
    .unwrap();
    assert_eq!(inserted, [1, 0]);

    // Every tenant has an address now (the home tenant got one when the hub opened), so a
    // second pass names none.
    let named = store::assign_missing(db, &[SUFFIX.to_string()], &Default::default(), 1)
        .await
        .unwrap();
    assert_eq!(named, 0);
}
