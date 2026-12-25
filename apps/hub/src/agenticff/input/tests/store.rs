//! Requests in the store, below the page: who may read one, answering once, the end of its
//! time and the sweep, and what the tenant's chain says.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{NeedClass, SecretSet};

use crate::agenticff::input::service::{Ask, Inputs, WAITS_SECS, checked, page_url, valid_id};
use crate::agenticff::input::store::{Answer, StoredNeed};
use crate::engine::system::now_secs;
use crate::identity::{Subject, accounts::Accounts};

const A: &str = "acct_aaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "acct_bbbbbbbbbbbbbbbbbbbbbbbbbb";
const HUB: &str = "https://hub.example.org/";

/// `id` of `tenant`, as its AI app `Claude` calls.
fn subject(id: &str, tenant: &str) -> Subject {
    Subject {
        id: id.to_string(),
        via: "hub",
        name: None,
        tenant: Some(tenant.to_string()),
        org: None,
        provisional_until: None,
        agent: None,
        claim_code: None,
        provisional_warning: false,
        access: None,
        client: Some("Claude".to_string()),
    }
}

/// What `connection_add` asks for Resend, and a question an AI must not guess.
fn ask() -> Ask<'static> {
    Ask {
        action: "connection_add",
        summary: "Connect Resend (email) as resend".to_string(),
        message: "I need your Resend (email) key.".to_string(),
        given: BTreeMap::from([
            ("service".to_string(), "resend".to_string()),
            ("name".to_string(), "resend".to_string()),
        ]),
        needs: vec![
            StoredNeed {
                field: "key".to_string(),
                class: NeedClass::Secret,
                question: "Your Resend (email) key".to_string(),
                choices: Vec::new(),
                hint: "re_…".to_string(),
                link: Some("https://resend.com/api-keys".to_string()),
            },
            StoredNeed {
                field: "region".to_string(),
                class: NeedClass::Ask,
                question: "Which region?".to_string(),
                choices: vec!["eu".to_string(), "us".to_string()],
                hint: String::new(),
                link: None,
            },
        ],
    }
}

#[tokio::test]
async fn a_request_is_its_accounts_alone_answered_once_and_ended_on_time() {
    let test = or_skip!(crate::engine::store::testing::postgres());
    let accounts = Accounts::open(test.store.clone()).await.unwrap();
    accounts.create(A, "Jesse", true).await.unwrap();
    accounts.create(B, "Friend", false).await.unwrap();
    let tenant = accounts.home_tenant().await.unwrap();
    let (a, b) = (subject(A, &tenant), subject(B, &tenant));
    let inputs = Inputs::new(&accounts);

    // Asked: the contract's answer, with the page on this hub and an id nobody guesses.
    let asked = inputs.ask(&a, &tenant, ask(), HUB).await.unwrap();
    assert_eq!(asked.code, "needs_input");
    assert!(valid_id(&asked.request), "{}", asked.request);
    assert_eq!(
        asked.next,
        format!("https://hub.example.org/input?request={}", asked.request)
    );
    assert_eq!(asked.next, page_url(HUB, &asked.request));
    let fields: Vec<(&str, NeedClass, bool)> = asked
        .needs
        .iter()
        .map(|need| (need.field.as_str(), need.class, need.choices.is_some()))
        .collect();
    assert_eq!(
        fields,
        [
            ("key", NeedClass::Secret, false),
            ("region", NeedClass::Ask, true)
        ]
    );
    let other = inputs.ask(&a, &tenant, ask(), HUB).await.unwrap();
    assert_ne!(other.request, asked.request);

    // A's own, whole, with the AI app that asked; B, beside A in the same tenant, is refused
    // exactly as for a request that does not exist.
    let now = now_secs();
    let request = inputs.open(&a, &tenant, &asked.request, now).await.unwrap();
    assert_eq!(
        (request.account.as_str(), request.asked_by.as_deref()),
        (A, Some("Claude"))
    );
    for id in [
        asked.request.as_str(),
        "in_00000000000000000000000000000000",
        "nonsense",
    ] {
        let refused = inputs.of(&b, &tenant, id).await.unwrap_err();
        assert_eq!(refused.code, "input_not_yours", "{id}");
    }

    // A whole answer: each ask, one of its choices, each secret unless one is kept.
    let answers = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(field, answer)| (field.to_string(), answer.to_string()))
            .collect()
    };
    let none = BTreeSet::new();
    let kept = BTreeSet::from(["key".to_string()]);
    for (given, kept, code) in [
        (answers(&[("key", "re_x"), ("region", "eu")]), &none, None),
        (answers(&[("key", ""), ("region", "eu")]), &kept, None),
        (
            answers(&[("key", " "), ("region", "eu")]),
            &none,
            Some("input_missing"),
        ),
        (
            answers(&[("key", "re_x"), ("region", "mars")]),
            &none,
            Some("input_missing"),
        ),
        (answers(&[("key", "re_x")]), &none, Some("input_missing")),
        (
            answers(&[("key", "re_x"), ("region", "eu"), ("owner", "me")]),
            &none,
            Some("invalid_request"),
        ),
    ] {
        let result = checked(&request, &given, kept);
        assert_eq!(
            result.err().map(|error| error.code),
            code.map(str::to_string)
        );
    }

    // Answered once; then it refuses, and a second answer is refused too.
    let answer = Answer {
        recorded: "resend: resend".to_string(),
        secrets: vec![SecretSet::new(
            "key",
            "Resend (email) key",
            "2026-12-05T10:00:00Z".to_string(),
        )],
    };
    inputs.answer(&tenant, &request, A, &answer).await.unwrap();
    let again = inputs.answer(&tenant, &request, A, &answer).await;
    assert_eq!(again.unwrap_err().code, "input_answered");
    let refused = inputs.open(&a, &tenant, &asked.request, now).await;
    assert_eq!(refused.unwrap_err().code, "input_answered");
    let read = inputs.of(&a, &tenant, &asked.request).await.unwrap();
    assert_eq!(read.answer, Some(answer));
    assert!(read.expires_at >= now + WAITS_SECS, "readable for its AI");

    // Past its time it refuses; once its time is gone, the tenant's next request deletes it.
    let ended = inputs.open(&a, &tenant, &other.request, now + WAITS_SECS + 1);
    assert_eq!(ended.await.unwrap_err().code, "input_expired");
    sqlx::query("UPDATE devagotchi.input_requests SET expires_at = 1 WHERE id = $1")
        .bind(&other.request)
        .execute(test.store.admin())
        .await
        .unwrap();
    inputs.ask(&a, &tenant, ask(), HUB).await.unwrap();
    assert!(
        accounts
            .input_request(&tenant, &other.request)
            .await
            .unwrap()
            .is_none(),
        "swept"
    );
    assert!(
        accounts
            .input_request(&tenant, &asked.request)
            .await
            .unwrap()
            .is_some(),
        "an answered request stays readable for its time"
    );

    // The chain: each request asked and the one answered, by its id and action, never an
    // answer.
    let events = accounts.events(&tenant, 100).await.unwrap();
    let said: Vec<(&str, &str)> = events
        .iter()
        .filter(|event| event.event.starts_with("input."))
        .map(|event| (event.event.as_str(), event.detail.as_str()))
        .collect();
    let asked_line = format!("{}: connection_add", asked.request);
    assert!(
        said.contains(&("input.asked", asked_line.as_str())),
        "{said:?}"
    );
    assert!(
        said.contains(&("input.answered", asked.request.as_str())),
        "{said:?}"
    );
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(!format!("{events:?}").contains("re_x"));
}
