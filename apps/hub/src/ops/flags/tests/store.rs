//! Keeping the rules staff set (`Flags::set`, `flags_rules`), on the test Postgres: a change is in
//! force at once where it was made, a step on the home tenant's chain, and heard by every other
//! hub process on `devagotchi_flags_changed`; clearing it gives back what the flag ships with; a
//! change refused keeps nothing.

use std::sync::Arc;
use std::time::Duration;

use devagotchi_contracts::Edition;

use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::ops::flags::model::{Condition, Context, Reason, Rule, Value};
use crate::ops::flags::service::{Flags, Refused};

const KEY: &str = crate::clients::notify::model::PUSH.key;

fn hosted_main() -> Context {
    Context::hub(Edition::Hosted, "main", "main")
}

fn on_for(account: &str) -> Vec<Rule> {
    vec![Rule {
        when: vec![Condition::Account(account.into())],
        value: Value::Bool(true),
    }]
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_is_in_force_at_once_on_the_chain_and_heard_by_every_hub_process() {
    for test in testing::stores().await {
        let accounts = Accounts::open(test.store.clone()).await.unwrap();
        let here = Flags::open(test.store.clone()).await.unwrap();
        let there = Arc::new(Flags::open(test.store.clone()).await.unwrap());
        tokio::spawn(
            there
                .clone()
                .listen(Flags::listener(&test.url).await.unwrap()),
        );
        let alice = Context {
            account: Some("acct_alice".into()),
            ..hosted_main()
        };
        assert!(!here.on(KEY, &alice));

        let recorded = here
            .set("acct_staff", KEY, &on_for("acct_alice"))
            .await
            .unwrap();
        assert!(
            recorded.starts_with("flags.changed notify.push: "),
            "{recorded}"
        );
        // Here at once, for Alice alone.
        let answer = here.get(KEY, &alice);
        assert!(answer.on());
        assert_eq!(answer.reason, Reason::TargetingMatch);
        assert!(!here.on(KEY, &hosted_main()));
        let kept = here.stored(KEY).unwrap();
        assert_eq!(kept.changed_by, "acct_staff");
        // There, once the notice arrives.
        let mut heard = false;
        for _ in 0..100 {
            if there.on(KEY, &alice) {
                heard = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(heard, "the other process did not hear the change");
        // On the home tenant's chain, by whoever made it.
        let home = accounts.home_tenant().await.unwrap();
        let chain = accounts.events(&home, 20).await.unwrap();
        assert!(
            chain.iter().any(|event| event.actor == "acct_staff"
                && event.event == "flags.changed"
                && event.detail.starts_with("notify.push: [")),
            "{chain:?}"
        );
        // A hub opened later reads it from the store.
        assert!(
            Flags::open(test.store.clone())
                .await
                .unwrap()
                .on(KEY, &alice)
        );

        // Cleared: what the flag ships with, here and there, and on the chain.
        here.set("acct_staff", KEY, &[]).await.unwrap();
        assert!(here.stored(KEY).is_none());
        assert_eq!(here.get(KEY, &alice).reason, Reason::Default);
        let mut cleared = false;
        for _ in 0..100 {
            if !there.on(KEY, &alice) {
                cleared = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(cleared, "the other process did not hear the flag cleared");
        let chain = accounts.events(&home, 20).await.unwrap();
        assert!(
            chain.iter().any(|event| event.event == "flags.changed"
                && event.detail == "notify.push: as declared"),
            "{chain:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_refused_keeps_nothing() {
    for test in testing::stores().await {
        let accounts = Accounts::open(test.store.clone()).await.unwrap();
        let flags = Flags::open(test.store.clone()).await.unwrap();
        let home = accounts.home_tenant().await.unwrap();
        let before = accounts.events(&home, 50).await.unwrap().len();
        assert!(matches!(
            flags.set("acct_staff", "nobody.declares_this", &[]).await,
            Err(Refused::Unknown(_))
        ));
        let wrong = [Rule {
            when: Vec::new(),
            value: Value::Text("on".into()),
        }];
        assert!(matches!(
            flags.set("acct_staff", KEY, &wrong).await,
            Err(Refused::Invalid(_))
        ));
        assert!(flags.stored(KEY).is_none());
        assert_eq!(accounts.events(&home, 50).await.unwrap().len(), before);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hub_without_a_store_answers_what_the_code_declares_and_keeps_nothing() {
    let flags = Flags::default();
    assert!(!flags.on(KEY, &hosted_main()));
    assert!(flags.on(KEY, &Context::hub(Edition::Hosted, "dev", "dev")));
    assert!(matches!(
        flags.set("acct_staff", KEY, &on_for("acct_alice")).await,
        Err(Refused::Store(_))
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sign_up_setting_a_hub_chose_moves_into_its_flag_and_the_setting_goes() {
    for (chosen, word) in [
        ("closed", "invite_only"),
        ("early_access", "waiting_list"),
        ("open", "open"),
        ("", ""),
    ] {
        let url = or_skip!(crate::engine::store::testing::empty_postgres());
        // A store as migration 71 left it, with the setting chosen in Cloud Admin › Sign-ups: the
        // hub's migrations to the end, then 72 taken back (its table gone, its record forgotten),
        // so the next start runs it on this store. (Migrating to 71 alone stops at 40, which
        // needs the store's own tables.)
        let first = crate::engine::store::open(&url).await.unwrap();
        let admin = first.admin();
        let schema: String = sqlx::query_scalar(
            "SELECT table_schema::text FROM information_schema.tables
             WHERE table_name = '_sqlx_migrations' ORDER BY 1 LIMIT 1",
        )
        .fetch_one(admin)
        .await
        .unwrap();
        for sql in [
            "DROP TABLE devagotchi.flags_rules".to_string(),
            format!("DELETE FROM {schema}._sqlx_migrations WHERE version = 72"),
            format!(
                "INSERT INTO devagotchi.hub_settings (key, value, updated_at, updated_by)
                 VALUES ('tenancy.sign_up', '{chosen}', 7, 'acct_operator')"
            ),
        ] {
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .execute(admin)
                .await
                .unwrap();
        }
        drop(first);
        let store = crate::engine::store::open(&url).await.unwrap();
        let flags = Flags::open(store.clone()).await.unwrap();
        let key = crate::commercial::tenancy::access::model::SIGN_UP.key;
        match flags.stored(key) {
            Some(kept) => {
                assert_eq!(
                    kept.rules,
                    vec![Rule {
                        when: Vec::new(),
                        value: Value::Text(word.into()),
                    }],
                    "{chosen}"
                );
                assert_eq!(
                    (kept.changed_by.as_str(), kept.changed_at),
                    ("acct_operator", 7)
                );
            }
            None => assert_eq!(word, "", "{chosen} was kept"),
        }
        let accounts = Accounts::open(store).await.unwrap();
        assert!(
            !accounts
                .hub_settings()
                .await
                .unwrap()
                .contains_key("tenancy.sign_up"),
            "the setting is gone"
        );
    }
}
