use crate::config::{TenancyConfig, TenancyMode};
use crate::events::model::{Happened, Kind};
use crate::events::service::Events;
use crate::identity::accounts::Accounts;
use crate::store::testing;

#[tokio::test]
async fn each_account_reads_its_own_events_from_its_cursor_and_never_anothers() {
    for store in testing::stores().await {
        let hosted = TenancyConfig {
            mode: TenancyMode::Multi,
            ..TenancyConfig::default()
        };
        let accounts = Accounts::open(store.store.clone())
            .await
            .unwrap()
            .with_tenancy(hosted, Vec::new());
        let jesse = accounts
            .sign_up_password("jesse@example.com", "a long password")
            .await
            .unwrap();
        let sam = accounts
            .sign_up_password("sam@example.com", "another long password")
            .await
            .unwrap();
        assert_ne!(jesse.tenant, sam.tenant);
        let events = Events::new(store.store.clone());
        let responded = Happened {
            kind: Kind::MachineResponded,
            subject: "dabo",
            detail: Some("exit 0"),
            link: Some("/home"),
        };
        let first = events
            .append_for(&jesse.id, &responded)
            .await
            .unwrap()
            .unwrap();
        let online = Happened {
            kind: Kind::MachineOnline,
            subject: "dabo",
            detail: None,
            link: None,
        };
        let second = events
            .append_for(&jesse.id, &online)
            .await
            .unwrap()
            .unwrap();
        let others = Happened {
            kind: Kind::AiConnected,
            subject: "Claude",
            detail: None,
            link: None,
        };
        events.append_for(&sam.id, &others).await.unwrap().unwrap();
        assert_eq!(
            events.append_for("no-such-account", &others).await.unwrap(),
            None
        );
        assert!(second > first);

        // From the start: both, oldest first, in the catalog's words.
        let all = events.since(&jesse.tenant, &jesse.id, 0, 50).await.unwrap();
        assert_eq!(
            all.iter()
                .map(|event| event.words.as_str())
                .collect::<Vec<_>>(),
            ["Machine dabo responded: exit 0", "Machine dabo is online"]
        );
        assert_eq!(all[0].kind, "machine.responded");
        assert_eq!(all[0].link.as_deref(), Some("/home"));
        // From a cursor: only what came after it.
        let after = events
            .since(&jesse.tenant, &jesse.id, first, 50)
            .await
            .unwrap();
        assert_eq!(
            after.iter().map(|event| event.seq).collect::<Vec<_>>(),
            [second]
        );
        // Another account's stream, even asked for under this tenant, is not there.
        assert!(
            events
                .since(&jesse.tenant, &sam.id, 0, 50)
                .await
                .unwrap()
                .is_empty()
        );
        let theirs = events.since(&sam.tenant, &sam.id, 0, 50).await.unwrap();
        assert_eq!(theirs.len(), 1);
        assert_eq!(theirs[0].words, "Claude connected");
        // Under the other tenant's scope, Jesse's rows do not exist at all.
        assert!(
            events
                .since(&sam.tenant, &jesse.id, 0, 50)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
