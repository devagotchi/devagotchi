//! The access matrix proven (platform-foundations R3, R4): every typed endpoint has a decision
//! in `matrix.rs`; the running hub answers each one, for a signed-out caller, a customer, every
//! built-in role and the owner, exactly as the matrix says; Postgres's `devagotchi.authz_can`
//! agrees for every caller and permission; and `docs/roles-and-permissions.md` is what the matrix
//! makes. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).
//!
//! An endpoint is called as its generated client calls it: from the hub's own page
//! (`Sec-Fetch-Site`, `Origin`), its path's `{field}` filled, a post's body `{}`. That body is
//! never a whole input, so nothing changes, and a caller the gate lets through is answered past
//! it (`invalid_request`, an answer, a refusal of its own); a refused caller is answered by the
//! gate: signed out `401` (or sent to sign in), not on the staff `404 not_found`, staff without
//! the permission `403 not_permitted`.
//!
//! The flagged endpoints are called both ways (ADR 0027 point 1): with their flags on (the test
//! hub's build is a development one, where every release flag is on) as above, and with each flag
//! turned off by staff's rule, when whoever the permission lets in is answered the flag's refusal
//! and everyone else the permission's.

use std::collections::BTreeSet;

use devagotchi_contracts::{Endpoint, GateRefusal, HttpMethod};
use reqwest::header;
use serde_json::{Value, json};

use super::matrix::{Caller, markdown};
use crate::commercial::tenancy::{
    tests::tenants::Hosted,
    web::tests::operator::{hub_on, operator_cookie},
};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::identity::authz::matrix::model::{Row, TABLE, Who};
use crate::identity::authz::model::{BUILTIN, Permission};
use crate::identity::authz::service::Authz;

#[test]
fn every_endpoint_has_a_decision_and_every_decision_an_endpoint() {
    let declared: BTreeSet<&str> = TABLE.iter().map(|row| row.endpoint).collect();
    assert_eq!(
        declared.len(),
        TABLE.len(),
        "an endpoint is in the matrix twice"
    );
    let served: BTreeSet<&str> = crate::engine::api::endpoints()
        .map(|endpoint| endpoint.name)
        .collect();
    let missing: Vec<&&str> = served.difference(&declared).collect();
    assert!(
        missing.is_empty(),
        "decide who may call these in apps/hub/src/identity/authz/matrix/model.rs: {missing:?}"
    );
    let gone: Vec<&&str> = declared.difference(&served).collect();
    assert!(
        gone.is_empty(),
        "the matrix names endpoints the hub does not serve: {gone:?}"
    );
    // The gates after the permission: the matrix's decision is the endpoint's declaration.
    for row in TABLE {
        let endpoint = crate::engine::api::endpoints()
            .find(|endpoint| endpoint.name == row.endpoint)
            .unwrap();
        assert_eq!(
            (endpoint.flag(), endpoint.entitlement()),
            (row.flag, row.entitlement),
            "{}: the matrix's flag and entitlement are not the ones its endpoint declares",
            row.endpoint
        );
    }
}

#[test]
fn the_published_matrix_is_the_one_the_code_makes() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/roles-and-permissions.md"
    );
    let made = markdown();
    if std::env::var_os("DEVAGOTCHI_WRITE_ACCESS_MATRIX").is_some() {
        std::fs::write(path, &made).unwrap();
    }
    let published = std::fs::read_to_string(path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        published == made,
        "docs/roles-and-permissions.md is not what the matrix makes: rewrite it with \
DEVAGOTCHI_WRITE_ACCESS_MATRIX=1 cargo test -p devagotchi-hub --lib \
authz::tests::proof::the_published"
    );
}

/// An account signed up with a password, let in, holding `role` if any, signed in: its id and
/// its browser's cookie.
pub(super) async fn person(hub: &Hosted, email: &str, role: Option<&str>) -> (String, String) {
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
    (account.id.clone(), signed_in(hub, &account.id).await)
}

/// The cookies a sign-in leaves for `account`: its session, and the panel's own beside it (ADR
/// 0011), as a sign-in after a grant opens it. The panel's session counts only while the account
/// holds a permission (`HubSignIn::staff_who`), so a customer holding one is still nobody there.
async fn signed_in(hub: &Hosted, account: &str) -> String {
    format!(
        "dg_session={}; dg_staff={}",
        hub.accounts.open_session(account, None).await.unwrap(),
        hub.accounts.open_staff_session(account).await.unwrap()
    )
}

/// `endpoint` called as its client calls it, as `cookie`: its status and refusal code.
async fn call(hub: &Hosted, endpoint: &Endpoint, cookie: Option<&str>) -> (u16, String) {
    let mut path = String::new();
    for segment in endpoint.path.split('/').skip(1) {
        path.push('/');
        path.push_str(if segment.starts_with('{') {
            "1"
        } else {
            segment
        });
    }
    let url = format!("{}{path}", hub.url);
    let mut request = match endpoint.method {
        HttpMethod::Get => hub.http.get(url),
        HttpMethod::Post => hub.http.post(url).json(&json!({})),
        HttpMethod::Put => hub.http.put(url).json(&json!({})),
        HttpMethod::Patch => hub.http.patch(url).json(&json!({})),
        HttpMethod::Delete => hub.http.delete(url).json(&json!({})),
    }
    .header("sec-fetch-site", "same-origin")
    .header(header::ORIGIN, &hub.url);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    let to_sign_in = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|location| location.contains("/auth/login"));
    let body: Value = response.json().await.unwrap_or(Value::Null);
    let code = body["error"]["code"]
        .as_str()
        .or_else(|| body["error"].as_str())
        .unwrap_or(if to_sign_in { "sign_in" } else { "" })
        .to_string();
    (status, code)
}

/// Each caller of the matrix, signed in as `hub` serves them.
async fn callers(hub: &Hosted) -> Vec<(Caller, Option<String>)> {
    let owner = operator_cookie(hub).await;
    let mut cookies: Vec<(Caller, Option<String>)> = Vec::new();
    for caller in Caller::all() {
        let cookie = match caller {
            Caller::SignedOut => None,
            Caller::Customer => Some(person(hub, "customer@example.com", None).await.1),
            Caller::Role(role) => {
                let email = format!("{}@example.com", role.id);
                Some(person(hub, &email, Some(role.id)).await.1)
            }
            Caller::Owner => Some(owner.clone()),
        };
        cookies.push((caller, cookie));
    }
    cookies
}

/// Whether an answer is the gate's refusal.
fn refused(status: u16, code: &str) -> bool {
    status == 401
        || (status == 403 && code == "not_permitted")
        || (status == 404 && (code == "not_found" || code.is_empty()))
        || code == "sign_in"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_hub_answers_every_endpoint_as_the_matrix_says_for_every_caller() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let cookies = callers(&hub).await;
    // What ends the caller's other sessions (the panel's among them) is called last, so every
    // other endpoint sees the caller as signed in.
    const ENDS_SESSIONS: &[&str] = &["identity_sessions_end_others", "identity_session_end"];
    let mut rows: Vec<&Row> = TABLE.iter().collect();
    rows.sort_by_key(|row| ENDS_SESSIONS.contains(&row.endpoint));
    let mut wrong = Vec::new();
    let mut calls = 0;
    for (caller, cookie) in &cookies {
        for row in &rows {
            let endpoint = crate::engine::api::endpoints()
                .find(|endpoint| endpoint.name == row.endpoint)
                .unwrap_or_else(|| panic!("{} is not served", row.endpoint));
            let (status, code) = call(&hub, endpoint, cookie.as_deref()).await;
            calls += 1;
            let expected = caller.may(row.who);
            if refused(status, &code) == expected {
                wrong.push(format!(
                    "{:<32} {:<11} expected {:<7} got {status} {code}",
                    row.endpoint,
                    caller.label(),
                    if expected { "allowed" } else { "refused" },
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {calls} calls disagree with the matrix:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!(calls, TABLE.len() * cookies.len());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn with_its_flag_off_a_flagged_endpoint_refuses_whoever_may_call_it_and_only_them() {
    let Some(hub) = hub_on(None, None).await else {
        return;
    };
    let cookies = callers(&hub).await;
    let flagged: Vec<&Row> = TABLE.iter().filter(|row| row.flag.is_some()).collect();
    assert!(!flagged.is_empty(), "no endpoint is behind a flag");
    let keys: BTreeSet<&str> = flagged.iter().filter_map(|row| row.flag).collect();
    let off = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Bool(false),
    }];
    for key in &keys {
        hub.config.flags().set("server", key, &off).await.unwrap();
    }
    let mut wrong = Vec::new();
    for (caller, cookie) in &cookies {
        for row in &flagged {
            let endpoint = crate::engine::api::endpoints()
                .find(|endpoint| endpoint.name == row.endpoint)
                .unwrap();
            let flag = crate::ops::flags::model::find(row.flag.unwrap()).unwrap();
            let gate = match flag.kind {
                crate::ops::flags::model::Kind::Release { .. } => GateRefusal::NotAvailable,
                crate::ops::flags::model::Kind::Ops => GateRefusal::TurnedOff,
            };
            let (status, code) = call(&hub, endpoint, cookie.as_deref()).await;
            let fine = if caller.may(row.who) {
                status == gate.status() && code == gate.code()
            } else {
                refused(status, &code)
            };
            if !fine {
                wrong.push(format!(
                    "{:<32} {:<11} expected {:<13} got {status} {code}",
                    row.endpoint,
                    caller.label(),
                    if caller.may(row.who) {
                        gate.code()
                    } else {
                        "refused"
                    },
                ));
            }
        }
    }
    // And on again: the flags back to what they ship with, the endpoints as the matrix says.
    for key in &keys {
        hub.config.flags().set("server", key, &[]).await.unwrap();
    }
    for (caller, cookie) in &cookies {
        for row in &flagged {
            let endpoint = crate::engine::api::endpoints()
                .find(|endpoint| endpoint.name == row.endpoint)
                .unwrap();
            let (status, code) = call(&hub, endpoint, cookie.as_deref()).await;
            if refused(status, &code) == caller.may(row.who) || code == "not_available" {
                wrong.push(format!(
                    "{:<32} {:<11} on again, got {status} {code}",
                    row.endpoint,
                    caller.label()
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} flagged calls disagree with the matrix:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

const OWNER: &str = "acct_oooooooooooooooooooooooooo";
const CUSTOMER: &str = "acct_cccccccccccccccccccccccccc";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn postgres_answers_as_the_matrix_for_every_caller_and_permission() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let authz = Authz::open(store.store.clone()).await.unwrap();
        accounts.create(OWNER, "Owner", true).await.unwrap();
        accounts.create(CUSTOMER, "Customer", false).await.unwrap();
        let mut held: Vec<(Caller, &str)> = Vec::new();
        let ids: Vec<String> = BUILTIN
            .iter()
            .enumerate()
            .map(|(n, _)| format!("acct_{}", ((b'd' + n as u8) as char).to_string().repeat(26)))
            .collect();
        for (role, id) in BUILTIN.iter().zip(&ids) {
            accounts.create(id, role.name, false).await.unwrap();
            authz.grant(id, role.id, OWNER, None).await.unwrap();
        }
        for caller in Caller::all() {
            let account = match caller {
                Caller::SignedOut => "",
                Caller::Customer => CUSTOMER,
                Caller::Role(role) => {
                    let n = BUILTIN.iter().position(|it| it.id == role.id).unwrap();
                    ids[n].as_str()
                }
                Caller::Owner => OWNER,
            };
            held.push((caller, account));
        }
        for (caller, account) in &held {
            for permission in Permission::ALL {
                let expected = caller.holds(permission);
                assert_eq!(
                    authz.can_in_postgres(account, permission).await.unwrap(),
                    expected,
                    "postgres: {} {}",
                    caller.label(),
                    permission.as_str()
                );
                assert_eq!(
                    authz.can(matches!(caller, Caller::Owner), account, permission),
                    expected,
                    "hub: {} {}",
                    caller.label(),
                    permission.as_str()
                );
            }
        }
        // Each endpoint a permission opens: exactly the callers the matrix lets in hold it
        // where the data is.
        for row in TABLE {
            if let Who::Staff(permission) = row.who {
                for (caller, account) in &held {
                    assert_eq!(
                        authz.can_in_postgres(account, permission).await.unwrap(),
                        caller.may(row.who),
                        "{} {}",
                        row.endpoint,
                        caller.label()
                    );
                }
            }
        }
    }
}
