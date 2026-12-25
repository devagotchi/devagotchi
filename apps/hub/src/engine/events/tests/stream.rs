use std::time::Duration;

use serde_json::json;

use crate::commercial::tenancy::tests::tenants::hosted_with;
use crate::engine::events::model::{Acting, ActorKind, EventsListAnswer, Happened, Kind, Named};
use crate::engine::events::service::Events;

const DABO: Named<'static> = Named {
    id: "dabo",
    name: "dabo",
};

fn responded<'a>(acting: Option<&'a Acting>, code: i32) -> Happened<'a> {
    Happened {
        kind: Kind::MachineResponded,
        actor_kind: ActorKind::Machine,
        actor: DABO,
        subject: None,
        acting,
        facts: json!({ "operation": "op-1", "state": "succeeded", "exit_code": code }),
        link: Some("/home"),
    }
}

#[tokio::test]
async fn each_account_reads_its_own_events_as_facts_with_who_acted_and_never_anothers() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let accounts = &hub.accounts;
    let jesse = accounts
        .sign_up_password("jesse@example.com", "a long password")
        .await
        .unwrap();
    let sam = accounts
        .sign_up_password("sam@example.com", "another long password")
        .await
        .unwrap();
    assert_ne!(jesse.tenant, sam.tenant);
    let events = Events::new(accounts.store.clone());
    let claude = Acting {
        session: Some("0123456789ab".to_string()),
        client: Some("Claude Code".to_string()),
    };
    let first = events
        .append_for(&jesse.id, &responded(Some(&claude), 0))
        .await
        .unwrap()
        .unwrap();
    let online = Happened {
        kind: Kind::MachineOnline,
        actor_kind: ActorKind::Machine,
        actor: DABO,
        subject: None,
        acting: None,
        facts: json!({}),
        link: None,
    };
    let second = events
        .append_for(&jesse.id, &online)
        .await
        .unwrap()
        .unwrap();
    let connected = Happened {
        kind: Kind::AiConnected,
        actor_kind: ActorKind::Ai,
        actor: Named {
            id: "claude",
            name: "Claude",
        },
        subject: None,
        acting: None,
        facts: json!({}),
        link: None,
    };
    events
        .append_for(&sam.id, &connected)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        events
            .append_for("no-such-account", &connected)
            .await
            .unwrap(),
        None
    );
    assert!(second > first);

    // From the start: both, oldest first, worded from their facts, with who acted and through
    // which client and session.
    let all = events.since(&jesse.tenant, &jesse.id, 0, 50).await.unwrap();
    let words: Vec<_> = all.iter().map(|event| event.words.as_str()).collect();
    assert_eq!(
        words,
        ["Machine dabo responded: exit 0", "Machine dabo is online"]
    );
    assert_eq!(all[0].kind, "machine.responded");
    assert_eq!(all[0].actor.kind, "machine");
    assert_eq!(all[0].actor.name, "dabo");
    assert_eq!(all[0].client.as_deref(), Some("Claude Code"));
    assert_eq!(all[0].session.as_deref(), Some("0123456789ab"));
    assert_eq!(all[0].facts["exit_code"], 0);
    assert_eq!(all[0].link.as_deref(), Some("/home"));
    assert_eq!(all[1].client, None);
    // From a cursor, over HTTP: only what came after it.
    let session = accounts.open_session(&jesse.id, None).await.unwrap();
    let after: EventsListAnswer = hub
        .http
        .get(format!("{}/api/v1/activity?after={first}", hub.url))
        .header(reqwest::header::COOKIE, format!("dg_session={session}"))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(after.cursor, second);
    let seqs: Vec<_> = after.events.iter().map(|event| event.seq).collect();
    assert_eq!(seqs, [second]);
    assert_eq!(after.events[0].words, "Machine dabo is online");
    // Another account's stream, even asked for under this tenant, is not there.
    let crossed = events.since(&jesse.tenant, &sam.id, 0, 50).await.unwrap();
    assert!(crossed.is_empty());
    let theirs = events.since(&sam.tenant, &sam.id, 0, 50).await.unwrap();
    assert_eq!(theirs.len(), 1);
    assert_eq!(theirs[0].words, "Claude connected");
    assert_eq!(theirs[0].actor.kind, "ai");
    // Under the other tenant's scope, Jesse's rows do not exist at all.
    let hidden = events.since(&sam.tenant, &jesse.id, 0, 50).await.unwrap();
    assert!(hidden.is_empty());
}

/// Two appends for one account commit in `seq` order: while one is uncommitted the next waits
/// for it, so a reader's cursor never passes an event still to commit.
#[tokio::test]
async fn an_accounts_appends_commit_in_the_order_of_their_seq() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let accounts = &hub.accounts;
    let jesse = accounts
        .sign_up_password("jesse@example.com", "a long password")
        .await
        .unwrap();
    let store = accounts.store.clone();
    let events = Events::new(store.clone());

    // An append left uncommitted.
    let mut held = store.begin().await.unwrap();
    store.scope(&mut held, &jesse.tenant).await.unwrap();
    let first = crate::engine::events::store::append_in(
        &mut held,
        &jesse.tenant,
        &jesse.id,
        &responded(None, 1),
        1,
    )
    .await
    .unwrap();
    // The next append for the same account waits for it.
    let next = {
        let events = events.clone();
        let account = jesse.id.clone();
        tokio::spawn(async move { events.append_for(&account, &responded(None, 2)).await })
    };
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !next.is_finished(),
        "an append went ahead of an uncommitted one"
    );
    // Nothing is readable yet: a reader's cursor stays before both.
    let early = events.since(&jesse.tenant, &jesse.id, 0, 50).await.unwrap();
    assert!(early.is_empty());
    held.commit().await.unwrap();
    let second = tokio::time::timeout(Duration::from_secs(10), next)
        .await
        .expect("the waiting append ends once the first commits")
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(second > first);
    let all = events.since(&jesse.tenant, &jesse.id, 0, 50).await.unwrap();
    let seqs: Vec<_> = all.iter().map(|event| event.seq).collect();
    assert_eq!(seqs, [first, second]);
}
