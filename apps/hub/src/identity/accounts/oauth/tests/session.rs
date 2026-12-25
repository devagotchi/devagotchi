//! The session a person chose on the approval page: the family a code makes ends then,
//! whatever refreshes, and its client is told why.

use super::*;
use crate::engine::config::{AI_SESSION_HOURS, DEFAULT_AI_SESSION_HOURS};

const HOUR: u64 = 3600;

/// A code for a one-hour session issued at `now`, traded for tokens at `now`.
async fn an_hour(accounts: &Accounts, client: &Client, now: u64) -> Tokens {
    let session = AiSession::from_hours(1).expect("1 hour is offered");
    let code = accounts
        .issue_code_at(
            &client.id,
            A,
            REDIRECT,
            &s256(VERIFIER),
            RESOURCE,
            "mcp offline_access",
            session,
            now,
        )
        .await
        .unwrap();
    accounts
        .exchange_code_at(&code, &client.id, REDIRECT, VERIFIER, Some(RESOURCE), now)
        .await
        .unwrap()
}

/// Every token row of the family `refresh` belongs to: (kind, expires_at, family_ends_at).
async fn family(accounts: &Accounts, refresh: &str) -> Vec<(String, i64, Option<i64>)> {
    sqlx::query_as(
        "SELECT kind, expires_at, family_ends_at FROM oauth_tokens WHERE family = (
           SELECT family FROM oauth_tokens WHERE hash = $1) ORDER BY kind",
    )
    .bind(hash(refresh))
    .fetch_all(accounts.store().admin())
    .await
    .unwrap()
}

#[test]
fn a_session_is_one_of_the_offered_lengths_and_eight_hours_by_default() {
    assert_eq!(AI_SESSION_HOURS, [1, 8, 24]);
    assert_eq!(AiSession::default().hours(), DEFAULT_AI_SESSION_HOURS);
    assert_eq!(AiSession::default().secs(), 8 * HOUR);
    for offered in ["1", "8", "24"] {
        let session = AiSession::parse(offered).expect(offered);
        assert_eq!(session.hours().to_string(), offered);
    }
    for refused in [
        "",
        "0",
        "2",
        "7",
        "25",
        "168",
        "8h",
        "-8",
        "8.0",
        "99999999999999999999",
    ] {
        assert_eq!(AiSession::parse(refused), None, "{refused:?}");
    }
}

#[tokio::test]
async fn an_exchange_ends_both_tokens_at_the_end_of_the_session_chosen() {
    for (_store, accounts) in stores().await {
        // Access tokens that would live two hours, in a one-hour session.
        let accounts = accounts.with_tokens(TokenConfig {
            access_secs: 2 * HOUR,
            ..TokenConfig::default()
        });
        let client = client(&accounts).await;
        let now = now_secs();
        let tokens = an_hour(&accounts, &client, now).await;
        assert_eq!(tokens.expires_in, HOUR, "expires_in says the session's end");
        let end = secs(now + HOUR);
        assert_eq!(
            family(&accounts, &tokens.refresh).await,
            vec![
                ("access".to_string(), end, Some(end)),
                ("refresh".to_string(), end, Some(end)),
            ]
        );
        let at = async |when: u64| {
            accounts
                .verify_access_at(&tokens.access, when)
                .await
                .unwrap()
                .is_some()
        };
        assert!(at(now + HOUR - 1).await);
        assert!(!at(now + HOUR).await, "no token outlives the session");
    }
}

#[tokio::test]
async fn a_refresh_inside_the_session_works_and_never_moves_its_end() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let now = now_secs();
        let first = an_hour(&accounts, &client, now).await;
        let access = TokenConfig::default().access_secs;
        assert_eq!(first.expires_in, access, "the session is longer than one");
        let second = accounts
            .refresh_at(&first.refresh, &client.id, Some(RESOURCE), now + HOUR / 2)
            .await
            .unwrap();
        assert_eq!(second.expires_in, access);
        // Ten minutes before the end, the new access token lives ten minutes, not fifteen.
        let late = now + HOUR - 600;
        let third = accounts
            .refresh_at(&second.refresh, &client.id, Some(RESOURCE), late)
            .await
            .unwrap();
        assert_eq!(third.expires_in, 600);
        let end = secs(now + HOUR);
        let rows = family(&accounts, &third.refresh).await;
        assert!(!rows.is_empty());
        for (kind, expires_at, ends) in rows {
            assert_eq!(ends, Some(end), "{kind}: the end the exchange set");
            assert!(
                expires_at <= end,
                "{kind} expires at {expires_at}, after {end}"
            );
        }
    }
}

#[tokio::test]
async fn a_refresh_at_or_after_the_end_is_refused_saying_the_session_ended() {
    for (_store, accounts) in stores().await {
        let client = client(&accounts).await;
        let now = now_secs();
        let tokens = an_hour(&accounts, &client, now).await;
        let refresh = async |when: u64| {
            accounts
                .refresh_at(&tokens.refresh, &client.id, Some(RESOURCE), when)
                .await
                .unwrap_err()
        };
        let ended = session_ended();
        for when in [now + HOUR, now + HOUR + 1] {
            let refused = refresh(when).await;
            assert_eq!(
                (refused.code.as_str(), refused.message.as_str()),
                ("invalid_grant", ended.message.as_str()),
                "at {when}"
            );
        }
        assert!(ended.message.contains("session the person chose has ended"));
        assert!(ended.message.contains("sign in again"));
        // Another connection's tokens clear what expired, but not this refresh token: its
        // client, coming back later, still hears why.
        let later = now + 2 * HOUR;
        an_hour(&accounts, &client, later).await;
        let refused = refresh(later + 1).await;
        assert_eq!(refused.message, ended.message);
        let rows = family(&accounts, &tokens.refresh).await;
        assert_eq!(rows.len(), 1, "only the refresh token is kept: {rows:?}");
        assert_eq!(rows[0].0, "refresh");
        // Someone presenting it for another client learns nothing of it.
        let other = accounts
            .refresh_at(&tokens.refresh, "dgc_other", Some(RESOURCE), now + HOUR)
            .await
            .unwrap_err();
        assert_eq!(other.message, invalid_grant().message);
    }
}
