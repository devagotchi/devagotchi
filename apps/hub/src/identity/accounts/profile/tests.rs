use super::{UsernameState, check_username};
use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;

#[test]
fn a_username_is_lowercase_letters_digits_and_single_dashes_and_never_the_hubs_own() {
    assert_eq!(check_username("  Jesse-Dev ").unwrap(), "jesse-dev");
    for bad in [
        "jo",
        "-jesse",
        "jesse-",
        "je--sse",
        "jesse_dev",
        "jésse",
        &"a".repeat(33),
    ] {
        assert_eq!(
            check_username(bad).unwrap_err().code,
            "invalid_username",
            "{bad}"
        );
    }
    assert_eq!(
        check_username("Admin").unwrap_err().code,
        "username_reserved"
    );
}

#[tokio::test]
async fn the_first_run_sets_a_username_once_across_tenants_and_it_signs_in() {
    for store in testing::stores().await {
        let hosted = TenancyConfig {
            mode: TenancyMode::Multi,
            ..TenancyConfig::default()
        };
        let accounts = Accounts::open(store.store.clone())
            .await
            .unwrap()
            .with_tenancy(hosted, Vec::new());
        let owner = accounts
            .ensure_owner(None, "Owner", [92; 16])
            .await
            .unwrap();
        let other = accounts
            .sign_up_password("sam@example.com", "a long password")
            .await
            .unwrap();
        // The owner, with no password yet, gives a username, a name and an address.
        let set = accounts
            .set_profile(
                &owner.id,
                "Jesse",
                "Jesse Example",
                Some("Jesse@Example.com"),
            )
            .await
            .unwrap();
        assert_eq!(set.username.as_deref(), Some("jesse"));
        assert_eq!(set.name, "Jesse Example");
        assert_eq!(set.email.as_deref(), Some("jesse@example.com"));
        assert!(!set.email_verified && set.sign_in_email.is_none() && !set.google);
        assert_eq!(
            accounts.username_state(&owner.id, "jesse").await.unwrap(),
            UsernameState::Yours
        );
        // Another tenant's account finds it taken, and is refused it.
        assert_eq!(
            accounts.username_state(&other.id, "jesse").await.unwrap(),
            UsernameState::Taken
        );
        let refused = accounts
            .set_profile(&other.id, "JESSE", "Sam", None)
            .await
            .unwrap_err();
        assert_eq!(refused.code, "username_taken");
        // A free name is free, and a password account keeps the address it signs in with.
        assert_eq!(
            accounts.username_state(&other.id, "sam").await.unwrap(),
            UsernameState::Free
        );
        let sam = accounts
            .set_profile(&other.id, "sam", "Sam", Some("elsewhere@example.com"))
            .await
            .unwrap();
        assert_eq!(sam.sign_in_email.as_deref(), Some("sam@example.com"));
        // The username signs in in place of the address; a wrong password is still wrong.
        let signed = accounts
            .sign_in_password("Sam", "a long password")
            .await
            .unwrap();
        assert_eq!(signed.id, other.id);
        assert_eq!(
            accounts
                .sign_in_password("sam", "not it")
                .await
                .unwrap_err()
                .code,
            "password_wrong"
        );
        assert_eq!(
            accounts
                .sign_in_password("nobody-here", "a long password")
                .await
                .unwrap_err()
                .code,
            "password_wrong"
        );
    }
}
