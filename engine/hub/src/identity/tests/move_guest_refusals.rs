//! A move that is refused, as the engine refuses it on a hosted hub: a name both accounts use
//! with no answer (and the answers, once given), each refusal of rule B5, and a guest's
//! sign-in of another account offering the move instead of the refusal it once got. Nothing
//! is written by any refusal. On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use super::move_guest::{moving, sam, state};
use crate::identity::accounts::identities::Proven;
use crate::identity::model::{ClashAnswer, ClashChoice, ClashKind, MOVE_GUEST};
use crate::identity::service;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_name_both_use_is_refused_without_an_answer_and_nothing_is_written() {
    let m = or_skip!(moving());
    let hub = &m.hub;
    // The account has a machine and a board by the guest's names.
    let subject = hub.accounts.subject(&m.into, "passkey");
    let (stored, code) = hub.hub.add_own_machine(&subject, "laptop").await.unwrap();
    hub.enroll(&stored, &code, "sams-laptop-key").await.unwrap();
    hub.hub.boards.bind(&m.into.id, "notes", &[]).unwrap();

    let preview = service::move_guest_preview(&hub.accounts, &m.guest.id, &m.into.id)
        .await
        .unwrap();
    let clashes: Vec<(ClashKind, &str)> = preview
        .clashes
        .iter()
        .map(|c| (c.kind, c.name.as_str()))
        .collect();
    assert_eq!(
        clashes,
        [(ClashKind::Machine, "laptop"), (ClashKind::Board, "notes")]
    );

    let before = state(&m).await;
    let machine = ClashAnswer {
        kind: ClashKind::Machine,
        name: "laptop".into(),
        choice: ClashChoice::KeepYours,
        rename: None,
    };
    for answers in [vec![], vec![machine.clone()]] {
        let refused = service::move_guest(&hub.accounts, &m.guest.id, &m.into.id, &answers)
            .await
            .unwrap_err();
        assert_eq!(refused.code, "clash_unanswered", "{answers:?}");
        assert_eq!(state(&m).await, before, "a refused move writes nothing");
    }

    // Answered: the guest's machine is revoked (the account's is kept), its board comes in
    // under the name the person gave.
    let board = ClashAnswer {
        kind: ClashKind::Board,
        name: "notes".into(),
        choice: ClashChoice::Rename,
        rename: Some("guest-notes".into()),
    };
    let receipt = service::move_guest(&hub.accounts, &m.guest.id, &m.into.id, &[machine, board])
        .await
        .unwrap();
    assert_eq!((receipt.moved.machines, receipt.left.machines), (0, 1));
    assert_eq!(receipt.moved.boards, 1);
    let guests = hub.devices.get(&m.stored).await.unwrap().unwrap();
    assert!(guests.revoked_at.is_some());
    let sams = hub.devices.get(&stored).await.unwrap().unwrap();
    assert!(sams.revoked_at.is_none());
    assert_eq!(
        hub.hub.boards.account_boards(&m.into.id).unwrap(),
        ["guest-notes", "notes"]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_a_guest_moves_into_another_live_account_of_its_own_person() {
    let m = or_skip!(moving());
    let hub = &m.hub;
    let admin = hub.accounts.store().admin();
    let refusal = async |guest: &str, into: &str| {
        let preview = service::move_guest_preview(&hub.accounts, guest, into)
            .await
            .unwrap_err()
            .code;
        let confirm = service::move_guest(&hub.accounts, guest, into, &[])
            .await
            .unwrap_err()
            .code;
        assert_eq!(preview, confirm, "the preview and the confirm agree");
        confirm
    };
    let other = Proven {
        subject: "4343".into(),
        ..sam()
    };
    let real = hub.accounts.sign_in_identity(&other).await.unwrap();
    let before = state(&m).await;
    // The same account.
    assert_eq!(refusal(&m.guest.id, &m.guest.id).await, "same_account");
    // A real account is no guest.
    assert_eq!(refusal(&real.id, &m.into.id).await, "not_a_guest");
    // The guest belongs to another person's organisation.
    sqlx::query("INSERT INTO tenancy_tenants (id, created_at, kind) VALUES ('t-00000000-0000-4000-8000-0000000000c1', 1, 'organisation')")
        .execute(admin)
        .await
        .unwrap();
    sqlx::query("INSERT INTO org_members (tenant_id, subject, role, added_by, added_at) VALUES ('t-00000000-0000-4000-8000-0000000000c1', $1, 'member', $2, 1)")
        .bind(&m.guest.id)
        .bind(&real.id)
        .execute(admin)
        .await
        .unwrap();
    assert_eq!(
        refusal(&m.guest.id, &m.into.id).await,
        "guest_in_organisation"
    );
    sqlx::query("DELETE FROM org_members WHERE subject = $1")
        .bind(&m.guest.id)
        .execute(admin)
        .await
        .unwrap();
    // The account is disabled.
    sqlx::query("UPDATE auth_accounts SET disabled_at = 1 WHERE id = $1")
        .bind(&m.into.id)
        .execute(admin)
        .await
        .unwrap();
    assert_eq!(refusal(&m.guest.id, &m.into.id).await, "account_disabled");
    sqlx::query("UPDATE auth_accounts SET disabled_at = NULL WHERE id = $1")
        .bind(&m.into.id)
        .execute(admin)
        .await
        .unwrap();
    assert_eq!(state(&m).await, before, "no refusal wrote a row");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn linking_a_guest_to_a_sign_in_that_reaches_another_account_offers_the_move() {
    let m = or_skip!(moving());
    let hub = &m.hub;
    let offered = hub
        .accounts
        .link_identity(&m.guest.id, &sam())
        .await
        .unwrap_err();
    assert_eq!(offered.code, MOVE_GUEST, "no longer refused as taken");
    let reached = hub.accounts.linked_to(&sam()).await.unwrap().unwrap();
    assert_eq!(reached.id, m.into.id);
    // An account that is no guest is still refused.
    let other = Proven {
        subject: "4444".into(),
        ..sam()
    };
    let real = hub.accounts.sign_in_identity(&other).await.unwrap();
    let taken = hub
        .accounts
        .link_identity(&real.id, &sam())
        .await
        .unwrap_err();
    assert_eq!(taken.code, "identity_taken");
}
