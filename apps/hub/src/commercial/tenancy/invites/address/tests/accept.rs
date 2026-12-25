//! What accepting an invite with a friendly address gives the space (POA&M 322), on the test
//! Postgres: the address beside its random one, in the sign-up's transaction, answering for that
//! space; a label taken meanwhile leaves the random address and says so; the owner's own space,
//! which holds its username already, keeps it.

use super::{SUFFIX, hosted, person, to, url};
use crate::commercial::tenancy::hosts::HostKind;
use crate::commercial::tenancy::hosts::store as hosts;
use crate::commercial::tenancy::invites::model::InviteMake;
use crate::commercial::tenancy::invites::{service, store};
use crate::engine::store::testing;

#[tokio::test]
async fn accepting_gives_the_space_its_friendly_address_beside_its_random_one() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let made = service::make(
            &accounts,
            &to("grace@example.com", Some("grace-hopper")),
            "acct_x",
            "https://hub.example.com",
        )
        .await
        .unwrap();
        let (grace, address) = accounts
            .sign_up_person(&person("grace", "grace@example.com"), Some(&made.code))
            .await
            .unwrap();
        let address = address.expect("the invite proposed one");
        assert!(address.given, "{}", address.message);
        assert_eq!(address.proposed, url("grace-hopper"));
        assert_eq!(address.answers, Some(url("grace-hopper")));
        // The space holds it beside its random address, and the address answers for that space.
        let held = hosts::hosts_of(accounts.store(), &grace.tenant)
            .await
            .unwrap();
        let kinds: Vec<HostKind> = held.iter().map(|(_, kind)| *kind).collect();
        assert_eq!(kinds.len(), 2, "{held:?}");
        assert!(kinds.contains(&HostKind::Random) && kinds.contains(&HostKind::Username));
        let host = format!("grace-hopper.{SUFFIX}");
        assert_eq!(
            hosts::tenant_of(accounts.store(), &host).await.unwrap(),
            Some(grace.tenant.clone())
        );
        assert!(hosts::live_address(accounts.store(), &host).await.unwrap());
        // Cloud Admin reads what accepting it made, the space's addresses among it.
        let listed = store::list(accounts.store()).await.unwrap();
        let made = listed[0].1[0].made.as_ref().unwrap();
        assert!(made.addresses.contains(&host), "{:?}", made.addresses);
        assert_eq!(made.addresses.len(), 2);
    }
}

#[tokio::test]
async fn a_label_taken_meanwhile_leaves_the_space_its_random_address_and_says_so() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        // Free when the invite is made.
        let made = service::make(
            &accounts,
            &to("grace@example.com", Some("grace-hopper")),
            "acct_x",
            "https://hub.example.com",
        )
        .await
        .unwrap();
        // Another space takes it before Grace accepts.
        let plain = InviteMake {
            label: "Lin".into(),
            ..to("lin@example.com", None)
        };
        let plain = service::make(&accounts, &plain, "acct_x", "x")
            .await
            .unwrap();
        let (lin, _) = accounts
            .sign_up_person(&person("lin", "lin@example.com"), Some(&plain.code))
            .await
            .unwrap();
        let names = accounts.site().names.clone();
        let domains = [SUFFIX.to_string()];
        hosts::take_username(
            accounts.store(),
            &lin.tenant,
            "grace-hopper",
            SUFFIX,
            &domains,
            &names,
            1,
        )
        .await
        .unwrap();
        // The accept page says the space would not get it now.
        let kept = store::list(accounts.store()).await.unwrap();
        let theirs = kept
            .iter()
            .find(|(invite, _)| invite.id == made.invite.id)
            .unwrap();
        assert_eq!(
            accounts.invite_address_now(&theirs.0).await.unwrap(),
            Some((url("grace-hopper"), false))
        );
        // Accepting still makes her account and space on what the invite gives; the address is
        // refused cleanly and the space keeps its random one.
        let (grace, address) = accounts
            .sign_up_person(&person("grace", "grace@example.com"), Some(&made.code))
            .await
            .unwrap();
        let address = address.unwrap();
        assert!(!address.given);
        assert!(
            address.message.contains("was taken before you accepted"),
            "{}",
            address.message
        );
        let held = hosts::hosts_of(accounts.store(), &grace.tenant)
            .await
            .unwrap();
        assert_eq!(held.len(), 1, "{held:?}");
        assert_eq!(held[0].1, HostKind::Random);
        assert_eq!(address.answers, Some(format!("https://{}", held[0].0)));
        let access = accounts.access_of(&grace.tenant).await.unwrap().unwrap();
        assert_eq!(access.plan.as_deref(), Some("pro"));
        assert_eq!(
            hosts::tenant_of(accounts.store(), &format!("grace-hopper.{SUFFIX}"))
                .await
                .unwrap(),
            Some(lin.tenant),
            "the label stays the space's that took it first"
        );
    }
}

#[tokio::test]
async fn the_owner_invited_as_a_customer_takes_the_invites_friendly_address() {
    for test in testing::stores().await {
        let (accounts, _dir) = hosted(&test).await;
        let code = accounts.issue_claim_code().await.unwrap().unwrap().code;
        accounts
            .claim_builtin(&code, "correct horse battery staple")
            .await
            .unwrap();
        // The owner is staff: the claim gives them no username address (ADR 0020, amended
        // 2026-12-25). An invite they send themselves gives their space the friendly one.
        let owner = accounts
            .make_master(&person("ada", "ada@example.com"))
            .await
            .unwrap();
        let made = service::make(
            &accounts,
            &to("ada@example.com", Some("ada-works")),
            &owner.id,
            "https://hub.example.com",
        )
        .await
        .unwrap();
        let (home, address) = accounts.accept_invite(&owner.id, &made.code).await.unwrap();
        let address = address.expect("the invite proposed one");
        assert!(address.given, "{}", address.message);
        assert_eq!(address.answers, Some(url("ada-works")));
        let held = hosts::hosts_of(accounts.store(), &home).await.unwrap();
        assert!(
            held.iter().any(|(host, _)| host.starts_with("ada-works.")),
            "{held:?}"
        );
        assert!(
            held.iter().all(|(host, _)| !host.starts_with("ada.")),
            "no address at the owner's username: {held:?}"
        );
    }
}
