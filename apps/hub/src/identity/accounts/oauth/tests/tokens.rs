use super::*;

#[tokio::test]
async fn lifetimes_come_from_the_config() {
    for (_store, accounts) in stores().await {
        let limits = TokenConfig {
            access_secs: 300,
            refresh_secs: 3600,
            code_secs: 30,
            max_clients: 10,
            claim_secs: 600,
        };
        let accounts = accounts.with_tokens(limits);
        let client = client(&accounts).await;
        let now = now_secs();
        let c = accounts
            .issue_code_at(
                &client.id,
                A,
                REDIRECT,
                &s256(VERIFIER),
                RESOURCE,
                "mcp",
                AiSession::default(),
                now,
            )
            .await
            .unwrap();
        assert!(
            accounts
                .exchange_code_at(&c, &client.id, REDIRECT, VERIFIER, Some(RESOURCE), now + 30)
                .await
                .is_err(),
            "the code lives 30 seconds"
        );
        // The tokens are minted on the wall clock somewhere between `before` and `after`:
        // still good just short of their lifetime from the earliest moment, gone just past
        // it from the latest, whichever second the clock turned over in.
        let before = now_secs();
        let tokens = connect(&accounts, &client).await;
        let after = now_secs();
        assert_eq!(tokens.expires_in, 300);
        assert!(
            accounts
                .verify_access_at(&tokens.access, before + 299)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            accounts
                .verify_access_at(&tokens.access, after + 301)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            accounts
                .refresh_at(&tokens.refresh, &client.id, Some(RESOURCE), after + 3601)
                .await
                .is_err(),
            "the connection lives an hour unused"
        );
    }
}

#[tokio::test]
async fn refresh_tokens_rotate_and_a_spent_one_ends_the_family() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let first = connect(&accounts, &client).await;
        let second = accounts
            .refresh(&first.refresh, &client.id, Some(RESOURCE))
            .await
            .unwrap();
        assert_ne!(second.access, first.access);
        assert!(
            accounts
                .verify_access(&first.access)
                .await
                .unwrap()
                .is_none(),
            "rotated out"
        );
        assert!(
            accounts
                .verify_access(&second.access)
                .await
                .unwrap()
                .is_some()
        );
        // The spent refresh token again: the whole family ends, the new pair included.
        assert_eq!(
            accounts
                .refresh(&first.refresh, &client.id, Some(RESOURCE))
                .await
                .unwrap_err()
                .code,
            "invalid_grant"
        );
        assert!(
            accounts
                .verify_access(&second.access)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            accounts
                .refresh(&second.refresh, &client.id, Some(RESOURCE))
                .await
                .is_err()
        );
        // Another client, another resource, or past its lifetime unused: refused.
        let third = connect(&accounts, &client).await;
        assert!(
            accounts
                .refresh(&third.refresh, "dgc_other", Some(RESOURCE))
                .await
                .is_err()
        );
        assert!(
            accounts
                .refresh(&third.refresh, &client.id, Some("https://evil.example/mcp"))
                .await
                .is_err()
        );
        let lifetime = TokenConfig::default().refresh_secs;
        assert!(
            accounts
                .refresh_at(
                    &third.refresh,
                    &client.id,
                    Some(RESOURCE),
                    now_secs() + lifetime
                )
                .await
                .is_err()
        );
        assert!(
            accounts
                .refresh(&third.refresh, &client.id, Some(RESOURCE))
                .await
                .is_ok()
        );
    }
}

#[tokio::test]
async fn two_instances_refreshing_one_token_at_once_get_one_new_pair() {
    // A client retrying a refresh against two hub instances: one rotation counts, the
    // other is refused, and the family stays alive with exactly one live access token.
    for (store, one) in stores().await {
        let two = Accounts::open(crate::engine::store::open(&store.url).await.unwrap())
            .await
            .unwrap();
        let client = client(&one).await;
        let tokens = connect(&one, &client).await;
        let (a, b) = tokio::join!(
            one.refresh(&tokens.refresh, &client.id, Some(RESOURCE)),
            two.refresh(&tokens.refresh, &client.id, Some(RESOURCE)),
        );
        assert!(
            a.is_ok() || b.is_ok(),
            "{:?} / {:?}",
            a.as_ref().err(),
            b.as_ref().err()
        );
        let live: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM oauth_tokens WHERE kind = 'access'")
                .fetch_one(one.store().admin())
                .await
                .unwrap();
        // Both succeeding would leave two; a refused second may have ended the family (0).
        assert!(live <= 1, "{live} live access tokens");
    }
}

#[tokio::test]
async fn access_tokens_expire_die_with_their_account_and_can_be_revoked() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let tokens = connect(&accounts, &client).await;
        let lifetime = TokenConfig::default().access_secs;
        assert!(
            accounts
                .verify_access_at(&tokens.access, now_secs() + lifetime)
                .await
                .unwrap()
                .is_none()
        );
        for wrong in ["", "dgh_", "dgh_nonsense", &tokens.refresh] {
            assert!(
                accounts.verify_access(wrong).await.unwrap().is_none(),
                "{wrong:?}"
            );
        }
        let disable = async |at: Option<i64>| {
            sqlx::query("UPDATE auth_accounts SET disabled_at = $1 WHERE id = $2")
                .bind(at)
                .bind(A)
                .execute(accounts.store().admin())
                .await
                .unwrap();
        };
        disable(Some(1)).await;
        assert!(
            accounts
                .verify_access(&tokens.access)
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(
            accounts
                .refresh(&tokens.refresh, &client.id, Some(RESOURCE))
                .await
                .unwrap_err()
                .code,
            "account_disabled"
        );
        disable(None).await;
        assert!(
            accounts
                .verify_access(&tokens.access)
                .await
                .unwrap()
                .is_some()
        );
        accounts.revoke_token(&tokens.refresh).await.unwrap();
        assert!(
            accounts
                .verify_access(&tokens.access)
                .await
                .unwrap()
                .is_none(),
            "the family ends"
        );
        accounts.revoke_token("dgh_unknown").await.unwrap();
        let again = connect(&accounts, &client).await;
        assert_eq!(accounts.revoke_connections(A).await.unwrap(), 2);
        assert!(
            accounts
                .verify_access(&again.access)
                .await
                .unwrap()
                .is_none()
        );
    }
}

#[tokio::test]
async fn tokens_and_codes_are_stored_only_as_hashes() {
    for (_, accounts) in stores().await {
        let client = client(&accounts).await;
        let pending = code(&accounts, &client).await;
        let tokens = connect(&accounts, &client).await;
        let hashes: Vec<String> = sqlx::query_scalar(
            "SELECT hash FROM oauth_tokens UNION ALL SELECT hash FROM oauth_codes",
        )
        .fetch_all(accounts.store().admin())
        .await
        .unwrap();
        for secret in [&tokens.access, &tokens.refresh, &pending] {
            assert!(hashes.contains(&hash(secret)));
            assert!(!hashes.contains(secret));
        }
    }
}
