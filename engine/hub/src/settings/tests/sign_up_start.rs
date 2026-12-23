//! A fresh commercial install starts with sign-ups closed (ADR 0020): the install's
//! `DEVAGOTCHI_HUB_SIGN_UP_START` is saved once when nothing was chosen, put in force like any saved
//! setting, and never over the operator's own choice.

use crate::site::SignUp;
use crate::tenancy::web::tests::operator::hub_on;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_install_starts_sign_ups_closed_until_the_operator_chooses() {
    let hub = or_skip!(hub_on(None, None));
    let seed = crate::settings::store::seed_sign_up;
    let wrong = seed(&hub.config, &hub.accounts, Some("sometimes")).await;
    assert_eq!(wrong.unwrap_err().code, "invalid_config");
    assert!(!seed(&hub.config, &hub.accounts, None).await.unwrap());
    assert!(
        seed(&hub.config, &hub.accounts, Some("closed"))
            .await
            .unwrap()
    );
    crate::settings::store::apply_saved(&hub.config, &hub.accounts)
        .await
        .unwrap();
    assert_eq!(hub.config.sign_up(), SignUp::Closed, "in force");

    // The operator opens sign-ups; a restart with the same install does not close them again.
    hub.accounts
        .save_hub_settings(
            "acct_operator",
            &[("tenancy.sign_up".into(), "open".into())],
        )
        .await
        .unwrap();
    assert!(
        !seed(&hub.config, &hub.accounts, Some("closed"))
            .await
            .unwrap()
    );
    crate::settings::store::apply_saved(&hub.config, &hub.accounts)
        .await
        .unwrap();
    assert_eq!(hub.config.sign_up(), SignUp::Open);
}
