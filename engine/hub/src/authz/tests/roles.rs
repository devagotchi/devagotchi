//! The built-in roles on Postgres: each one may do exactly what the code says, in the hub's check
//! and in Postgres's alike; the owner may do everything without a grant; a grant that ran out
//! counts for nothing; and the staff roles of before are these roles now.

use crate::authz::links::Role;
use crate::authz::model::{BUILTIN, Permission};
use crate::authz::service::Authz;
use crate::identity::accounts::Accounts;
use crate::store::testing;

const OWNER: &str = "acct_oooooooooooooooooooooooooo";
const STAFF: &str = "acct_ssssssssssssssssssssssssss";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_built_in_role_may_do_exactly_what_the_code_says_in_the_hub_and_in_postgres() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let authz = Authz::open(store.store.clone()).await.unwrap();
        accounts.create(OWNER, "Owner", true).await.unwrap();
        for (n, role) in BUILTIN.iter().enumerate() {
            // An account id is `acct_` and 26 lowercase letters: one letter per role.
            let letter = (b'b' + n as u8) as char;
            let account = format!("acct_{}", letter.to_string().repeat(26));
            accounts.create(&account, role.name, false).await.unwrap();
            authz.grant(&account, role.id, OWNER, None).await.unwrap();
            for permission in Permission::ALL {
                let expected = role.holds(permission);
                assert_eq!(
                    authz.can(false, &account, permission),
                    expected,
                    "{} {}",
                    role.id,
                    permission.as_str()
                );
                assert_eq!(
                    authz.can_in_postgres(&account, permission).await.unwrap(),
                    expected,
                    "postgres: {} {}",
                    role.id,
                    permission.as_str()
                );
            }
        }
        // The owner holds every permission without a grant, in both places.
        for permission in Permission::ALL {
            assert!(authz.can(true, OWNER, permission));
            assert!(authz.can_in_postgres(OWNER, permission).await.unwrap());
        }
        // Nobody named, nothing allowed.
        assert!(
            !authz
                .can_in_postgres("", Permission::ServiceRead)
                .await
                .unwrap()
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_grant_ends_when_it_says_and_a_revoked_one_at_once() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        let authz = Authz::open(store.store.clone()).await.unwrap();
        accounts.create(OWNER, "Owner", true).await.unwrap();
        accounts.create(STAFF, "Sam", false).await.unwrap();

        let refused = authz
            .grant(STAFF, "no-such-role", OWNER, None)
            .await
            .unwrap_err();
        assert_eq!(refused.code, "unknown_role");
        let past = authz
            .grant(STAFF, "support", OWNER, Some(1))
            .await
            .unwrap_err();
        assert_eq!(past.code, "invalid_grant");

        let until = crate::machines::now_secs() + 3600;
        authz
            .grant(STAFF, "support", OWNER, Some(until))
            .await
            .unwrap();
        assert!(authz.can(false, STAFF, Permission::SupportAccess));
        assert!(!authz.can_at_for_test(STAFF, Permission::SupportAccess, until + 1));
        assert!(!authz.can(false, STAFF, Permission::BillingManage));

        assert!(authz.revoke(STAFF, "support", OWNER).await.unwrap());
        assert!(!authz.can(false, STAFF, Permission::SupportAccess));
        assert!(
            !authz
                .can_in_postgres(STAFF, Permission::SupportAccess)
                .await
                .unwrap()
        );
        assert!(
            !authz.revoke(STAFF, "support", OWNER).await.unwrap(),
            "held no more"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_staff_role_link_gives_its_built_in_role() {
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone()).await.unwrap();
        accounts.create(OWNER, "Owner", true).await.unwrap();
        accounts.create(STAFF, "Sam", false).await.unwrap();
        let authz = Authz::open(store.store.clone()).await.unwrap();

        let link = accounts
            .authz()
            .issue_role_link(Role::Staff, OWNER)
            .await
            .unwrap();
        assert_eq!(
            accounts
                .authz()
                .spend_role_link(&link, STAFF)
                .await
                .unwrap(),
            Role::Staff
        );
        authz.reload().await.unwrap();
        let grants = authz.grants().await.unwrap();
        assert!(
            grants
                .iter()
                .any(|grant| grant.account == STAFF && grant.role == "read-only"),
            "{grants:?}"
        );
        assert!(authz.can(false, STAFF, Permission::CustomersRead));
        assert!(!authz.can(false, STAFF, Permission::CustomersManage));
        let holders = accounts.authz().role_holders().await.unwrap();
        assert!(
            holders
                .iter()
                .any(|holder| holder.account == STAFF && holder.role == Role::Staff)
        );
        assert!(
            accounts
                .authz()
                .revoke(STAFF, Role::Staff.authz_id(), OWNER)
                .await
                .unwrap()
        );
        authz.reload().await.unwrap();
        assert!(!authz.can(false, STAFF, Permission::CustomersRead));
    }
}
