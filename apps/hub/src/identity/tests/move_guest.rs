//! Moving a guest account into a real one (`connect-scopes-and-guest-merge.md` §B), through
//! the engine (`identity::service::move_guest`) on a hosted hub: a guest whose AI added a
//! machine and a board moves in, and its AI's next refresh is the account's, with the same
//! switches and session end; both chains record the move; a preview writes nothing; every
//! board table is copied. Refusals are `move_guest_refusals.rs`; the decisions alone, without
//! a store, `identity/accounts/merge/tests.rs`. On the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use serde_json::{Value, json};

use super::consent::connect_tokens;
use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with, refused};
use crate::identity::accounts::{Account, hash, identities::Proven};
use crate::identity::model::{MOVE_GUEST, MoveCounts, OffersMove, Scope};
use crate::identity::service;

/// The switches the guest's AI was connected with: all but approvals.
const ON: [Scope; 4] = [
    Scope::MachinesRun,
    Scope::MachinesFiles,
    Scope::MachinesManage,
    Scope::Agenticff,
];

/// A guest whose AI (`Claude`) added the machine `laptop` and the board `notes`, and the real
/// account (signed in with a made-up GitHub id) it may move into.
pub(super) struct Moving {
    pub(super) hub: Hosted,
    pub(super) ai: Person,
    pub(super) tokens: Value,
    pub(super) client: String,
    pub(super) guest: Account,
    pub(super) into: Account,
    pub(super) stored: String,
}

pub(super) fn sam() -> Proven {
    Proven {
        provider: "github".into(),
        subject: "4242".into(),
        verified_email: None,
        name: Some("Sam".into()),
    }
}

/// The machine name `machine_add` stored, from its manual join line.
fn stored_name(added: &Value) -> String {
    let manual_payload = devagotchi_mcp::outputs::payload_of(&added);
    let manual = manual_payload["manual"].as_str().unwrap();
    let stored = manual.split("--device ").nth(1).unwrap();
    stored.split(' ').next().unwrap().to_string()
}

pub(super) async fn moving() -> Option<Moving> {
    let hub = hosted_with(None, |_, _| json!({})).await?;
    let (mut ai, tokens, client) = connect_tokens(&hub, "Claude", "mcp offline_access", &ON).await;
    let who = hub.call(&mut ai, "whoami", json!({})).await;
    let guest_payload = devagotchi_mcp::outputs::payload_of(&who);
    let guest = guest_payload["subject"].as_str().unwrap().to_string();
    let added = hub
        .call(&mut ai, "machine_add", json!({ "name": "laptop" }))
        .await;
    assert!(!refused(&added), "{added}");
    let stored = stored_name(&added);
    let code_payload = devagotchi_mcp::outputs::payload_of(&added);
    let code = code_payload["code"].as_str().unwrap();
    hub.enroll(&stored, code, "laptop-key").await.unwrap();
    let bound = hub
        .call(&mut ai, "board_bind", json!({ "project": "notes" }))
        .await;
    assert!(!refused(&bound), "{bound}");
    let guest = hub.accounts.get(&guest).await.unwrap().unwrap();
    assert!(guest.provisional, "connected with no sign-in: a guest");
    let into = hub.accounts.sign_in_identity(&sam()).await.unwrap();
    assert_ne!(guest.tenant, into.tenant);
    Some(Moving {
        hub,
        ai,
        tokens,
        client,
        guest,
        into,
        stored,
    })
}

/// Everything a move would change, as the database holds it.
pub(super) async fn state(m: &Moving) -> String {
    let admin = m.hub.accounts.store().admin();
    let (guest, into) = (&m.guest.id, &m.into.id);
    let tokens: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT tenant_id, account, count(*) FROM oauth_tokens
         WHERE account IN ($1, $2) GROUP BY 1, 2 ORDER BY 1, 2",
    )
    .bind(guest)
    .bind(into)
    .fetch_all(admin)
    .await
    .unwrap();
    let machines: Vec<(String, Option<String>, Option<i64>)> =
        sqlx::query_as("SELECT name, owner, revoked_at FROM machine_devices ORDER BY name")
            .fetch_all(admin)
            .await
            .unwrap();
    let boards: Vec<(String, String, Option<String>, Option<String>, Option<i64>)> =
        sqlx::query_as(
            "SELECT tenant_id, id, owner_id, project_name, retired_at FROM board_projects
             ORDER BY 1, 2",
        )
        .fetch_all(admin)
        .await
        .unwrap();
    let chains: Vec<(String, i64)> =
        sqlx::query_as("SELECT tenant_id, max(seq) FROM tenancy_events GROUP BY 1 ORDER BY 1")
            .fetch_all(admin)
            .await
            .unwrap();
    let accounts: Vec<(String, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT id, disabled_at, merged_into FROM auth_accounts WHERE id IN ($1, $2) ORDER BY id",
    )
    .bind(guest)
    .bind(into)
    .fetch_all(admin)
    .await
    .unwrap();
    let sessions: Vec<(String, i64)> = sqlx::query_as(
        "SELECT account, count(*) FROM auth_sessions WHERE account IN ($1, $2) GROUP BY 1 ORDER BY 1",
    )
    .bind(guest)
    .bind(into)
    .fetch_all(admin)
    .await
    .unwrap();
    format!("{tokens:?}\n{machines:?}\n{boards:?}\n{chains:?}\n{accounts:?}\n{sessions:?}")
}

/// The scope and the session end of the token family `refresh` belongs to, and its tenant
/// and account.
async fn family_of(hub: &Hosted, refresh: &str) -> (String, String, String, Option<i64>) {
    sqlx::query_as(
        "SELECT tenant_id, account, scope, family_ends_at FROM oauth_tokens WHERE hash = $1",
    )
    .bind(hash(refresh))
    .fetch_one(hub.accounts.store().admin())
    .await
    .unwrap()
}

fn code(answer: &Value) -> String {
    devagotchi_mcp::outputs::payload_of(answer)["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_guest_moves_into_a_real_account_and_its_ais_next_refresh_is_the_accounts() {
    let m = or_skip!(moving());
    let hub = &m.hub;
    let refresh = m.tokens["refresh_token"].as_str().unwrap();
    let (_, _, scope, ends) = family_of(hub, refresh).await;
    assert!(
        ends.is_some(),
        "the connection has the session end it was given"
    );

    let receipt = service::move_guest(&hub.accounts, &m.guest.id, &m.into.id, &[])
        .await
        .unwrap();
    assert_eq!(
        receipt.moved,
        MoveCounts {
            machines: 1,
            apps: 1,
            boards: 1,
            offers: 0
        }
    );
    assert_eq!(receipt.left, MoveCounts::default());
    assert_eq!(receipt.into, "Sam");
    assert!(
        receipt.sessions_ended >= 1,
        "the guest's browser session ended"
    );

    // The AI's token speaks for the account now; its next refresh is the account's, with the
    // same switches and the same session end.
    let grant = hub
        .accounts
        .verify_access(&m.ai.token)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(grant.account.id, m.into.id);
    let answer = hub
        .http
        .post(format!("{}/oauth/token", hub.url))
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh),
            ("client_id", m.client.as_str()),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 200);
    let fresh: Value = answer.json().await.unwrap();
    assert_eq!(fresh["scope"], m.tokens["scope"], "the same switches");
    let access = fresh["access_token"].as_str().unwrap().to_string();
    let grant = hub.accounts.verify_access(&access).await.unwrap().unwrap();
    assert_eq!(
        (grant.account.id.as_str(), grant.scope.as_str()),
        (m.into.id.as_str(), scope.as_str())
    );
    let renewed = family_of(hub, fresh["refresh_token"].as_str().unwrap()).await;
    assert_eq!(
        renewed,
        (m.into.tenant.clone(), m.into.id.clone(), scope, ends),
        "re-keyed to the account and its tenant; the same scope and session end"
    );

    // The AI keeps working, as the account: its machine by the name it gave it, its board.
    let mut ai = Person {
        cookie: String::new(),
        token: access,
        session: None,
    };
    let who = hub.call(&mut ai, "whoami", json!({})).await;
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&who)["subject"],
        m.into.id.as_str()
    );
    let inspected = hub
        .call(&mut ai, "machine_inspect", json!({ "machine": "laptop" }))
        .await;
    assert_eq!(
        code(&inspected),
        "broker_offline",
        "found, not unknown: {inspected}"
    );
    let device = hub.devices.get(&m.stored).await.unwrap().unwrap();
    assert_eq!(device.owner.as_deref(), Some(m.into.id.as_str()));
    assert!(device.revoked_at.is_none());
    assert_eq!(
        hub.hub.boards.account_boards(&m.into.id).unwrap(),
        ["notes"]
    );

    // The guest is closed: merged into the account, disabled, its sessions gone.
    let guest = hub.accounts.get(&m.guest.id).await.unwrap().unwrap();
    assert!(guest.disabled_at.is_some());
    let merged: Option<String> =
        sqlx::query_scalar("SELECT merged_into FROM auth_accounts WHERE id = $1")
            .bind(&m.guest.id)
            .fetch_one(hub.accounts.store().admin())
            .await
            .unwrap();
    assert_eq!(merged.as_deref(), Some(m.into.id.as_str()));
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM auth_sessions WHERE account = $1")
        .bind(&m.guest.id)
        .fetch_one(hub.accounts.store().admin())
        .await
        .unwrap();
    assert_eq!(sessions, 0);
    let retired: Option<i64> = sqlx::query_scalar(
        "SELECT retired_at FROM board_projects WHERE tenant_id = $1 AND project_name = 'notes'",
    )
    .bind(&m.guest.tenant)
    .fetch_one(hub.accounts.store().admin())
    .await
    .unwrap();
    assert!(
        retired.is_some(),
        "the guest's board is retired where it was, its history kept"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn both_tenants_chains_record_the_move_with_its_counts_and_the_receipt_names_them() {
    let m = or_skip!(moving());
    let hub = &m.hub;
    let receipt = service::move_guest(&hub.accounts, &m.guest.id, &m.into.id, &[])
        .await
        .unwrap();
    let guest_side = &hub.accounts.events(&m.guest.tenant, 1).await.unwrap()[0];
    let into_side = &hub.accounts.events(&m.into.tenant, 1).await.unwrap()[0];
    for (event, actor, way, other) in [
        (guest_side, &m.guest.id, "into", &m.into.id),
        (into_side, &m.into.id, "from", &m.guest.id),
    ] {
        assert_eq!(event.event, "account.merged");
        assert_eq!(&event.actor, actor);
        assert_eq!(
            event.detail,
            format!(
                "{way} {other}: machines 1, apps 1, boards 1, offers 0; left machines 0, boards 0; sessions ended {}",
                receipt.sessions_ended
            )
        );
    }
    let records: Vec<(&str, u32, &str)> = receipt
        .records
        .iter()
        .map(|r| (r.tenant.as_str(), r.seq, r.detail.as_str()))
        .collect();
    let seq = |event: &crate::identity::accounts::tenants::Event| u32::try_from(event.seq).unwrap();
    assert_eq!(
        records,
        [
            (
                m.guest.tenant.as_str(),
                seq(guest_side),
                guest_side.detail.as_str()
            ),
            (
                m.into.tenant.as_str(),
                seq(into_side),
                into_side.detail.as_str()
            ),
        ]
    );
    assert!(
        receipt
            .records
            .iter()
            .all(|r| r.event == "account.merged" && r.hash.len() == 64)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_preview_says_what_would_move_and_writes_nothing() {
    let m = or_skip!(moving());
    let before = state(&m).await;
    let preview = service::move_guest_preview(&m.hub.accounts, &m.guest.id, &m.into.id)
        .await
        .unwrap();
    assert_eq!(
        preview.counts,
        MoveCounts {
            machines: 1,
            apps: 1,
            boards: 1,
            offers: 0
        }
    );
    assert_eq!(preview.into, "Sam");
    assert_eq!(preview.apps, ["Claude"]);
    assert_eq!(preview.machines[0].name, "laptop");
    assert_eq!(preview.machines[0].after, m.stored);
    assert_eq!(preview.boards[0].name, "notes");
    assert_eq!(preview.offers, OffersMove::None);
    assert!(preview.clashes.is_empty());
    let offer = service::move_guest_offer(&m.hub.accounts, &m.guest.id, &m.into.id)
        .await
        .unwrap();
    assert_eq!(offer.code, MOVE_GUEST);
    assert_eq!(offer.message, preview.message);
    assert_eq!(state(&m).await, before, "neither wrote a row");
}

/// Every board table a migration made is one the move copies: a new one must join
/// `merge::BOARD_TABLES` (or `WORKFLOW_TABLES`), or a guest's boards would move without it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_board_table_is_copied() {
    use crate::identity::accounts::merge::{BOARD_TABLES, WORKFLOW_TABLES};
    let test = or_skip!(crate::engine::store::testing::postgres());
    let mut keyed: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c
         JOIN pg_attribute a ON a.attrelid = c.oid AND NOT a.attisdropped
         WHERE c.relnamespace = 'devagotchi'::regnamespace AND c.relkind = 'r'
           AND c.relname LIKE 'board\\_%' AND a.attname IN ('board_id', 'source_board')
         GROUP BY c.relname ORDER BY c.relname",
    )
    .fetch_all(test.store.admin())
    .await
    .unwrap();
    keyed.push("board_projects".into());
    keyed.sort();
    let mut copied: Vec<String> = BOARD_TABLES
        .iter()
        .map(|(table, _)| table.to_string())
        .chain(WORKFLOW_TABLES.iter().map(|table| table.to_string()))
        .collect();
    copied.sort();
    assert_eq!(keyed, copied);
}
