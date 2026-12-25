//! The levels on the test Postgres: a window on and off by its own end or early, its limits, each
//! change on the home tenant's chain, read back by another process.

use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::ops::observe::levels::service::{Levels, Refused};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_window_ends_by_itself_or_early_within_its_limits_and_every_change_is_on_the_chain() {
    for test in testing::stores().await {
        let accounts = Accounts::open(test.store.clone()).await.unwrap();
        let levels = Levels::default();
        levels.attach(test.store.clone());
        let now = 1_800_000_000;
        assert!(matches!(
            levels
                .set(
                    "acct_staff",
                    2,
                    Some("acct_sam"),
                    None,
                    Some(25 * 3600),
                    now
                )
                .await,
            Err(Refused::TooLong(_))
        ));
        assert!(matches!(
            levels
                .set("acct_staff", 3, None, None, Some(3601), now)
                .await,
            Err(Refused::TooLong(_))
        ));
        let recorded = levels
            .set("acct_staff", 2, Some("acct_sam"), None, Some(3600), now)
            .await
            .unwrap();
        assert!(
            recorded.starts_with("observe.advanced_on level 2 for acct_sam until "),
            "{recorded}"
        );
        assert!(levels.advanced_for("acct_sam", now + 10).is_some());
        assert!(
            levels.advanced_for("acct_sam", now + 3600).is_none(),
            "ends by itself"
        );
        assert!(
            levels.advanced_for("acct_ann", now + 10).is_none(),
            "nobody else's"
        );
        // Turned on again: one window, the new one.
        levels
            .set("acct_sam", 2, Some("acct_sam"), None, Some(7200), now + 60)
            .await
            .unwrap();
        let open = levels.open(now + 120);
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].by, "acct_sam");
        // Off early, then off again is refused.
        levels
            .set("acct_staff", 2, Some("acct_sam"), None, None, now + 120)
            .await
            .unwrap();
        assert!(levels.open(now + 130).is_empty());
        assert!(matches!(
            levels
                .set("acct_staff", 2, Some("acct_sam"), None, None, now + 130)
                .await,
            Err(Refused::NotOn)
        ));
        let ended = levels.ended(now + 130, 10).await.unwrap();
        assert_eq!(ended[0].ended_by.as_deref(), Some("acct_staff"));
        // Level 3, read by another process.
        levels
            .set("acct_owner", 3, None, None, Some(600), now + 200)
            .await
            .unwrap();
        let other = Levels::default();
        other.attach(test.store.clone());
        other.refresh(now + 201).await.unwrap();
        assert!(other.open(now + 201).iter().any(|kept| kept.level == 3));
        levels
            .set("acct_owner", 3, None, None, None, now + 300)
            .await
            .unwrap();
        devagotchi_diagnostics::trace::debug_off();
        let home = accounts.home_tenant().await.unwrap();
        let chain = accounts.events(&home, 40).await.unwrap();
        for event in [
            "observe.advanced_on",
            "observe.advanced_off",
            "observe.debug_on",
            "observe.debug_off",
        ] {
            assert!(
                chain.iter().any(|step| step.event == event),
                "{event}: {chain:?}"
            );
        }
    }
}
