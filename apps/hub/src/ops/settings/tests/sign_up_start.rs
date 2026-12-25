//! Who may sign up is the flag `tenancy.sign_up` (ADR 0027): an install that names how it starts
//! (`DEVAGOTCHI_HUB_SIGN_UP_START`, one of the flag's words) keeps it once as staff's rule when
//! none was set, in force at once, and never over the operator's own choice.

use crate::commercial::tenancy::access::{Admission, model::SIGN_UP};
use crate::commercial::tenancy::web::tests::operator::hub_on;
use crate::ops::flags::model::{Rule, Value};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_install_starts_sign_ups_invite_only_until_the_operator_chooses() {
    let hub = or_skip!(hub_on(None, None));
    let seed = crate::ops::settings::service::seed_sign_up;
    // The test harness's hub chose a waiting list already: as a fresh one, it starts with none.
    hub.config
        .flags()
        .set("server", SIGN_UP.key, &[])
        .await
        .unwrap();
    let wrong = seed(&hub.config, Some("sometimes")).await;
    assert_eq!(wrong.unwrap_err().code, "invalid_config");
    // The words the setting took before the flag are not the flag's.
    assert!(seed(&hub.config, Some("closed")).await.is_err());
    assert!(!seed(&hub.config, None).await.unwrap());
    assert!(seed(&hub.config, Some("invite_only")).await.unwrap());
    assert_eq!(
        Admission::of(&hub.config),
        Admission::InviteOnly,
        "in force"
    );
    let kept = hub.config.flags().stored(SIGN_UP.key).unwrap();
    assert_eq!(kept.changed_by, "install");

    // The operator opens sign-ups; a restart with the same install does not close them again.
    let open = [Rule {
        when: Vec::new(),
        value: Value::Text("open".into()),
    }];
    hub.config
        .flags()
        .set("acct_operator", SIGN_UP.key, &open)
        .await
        .unwrap();
    assert!(!seed(&hub.config, Some("invite_only")).await.unwrap());
    assert_eq!(Admission::of(&hub.config), Admission::Open);
    assert_eq!(hub.accounts.admission(), Admission::Open, "one answer");
}

#[test]
fn what_the_flag_ships_with_is_nobody_on_a_self_hosted_hub_and_invite_only_on_the_service() {
    use crate::ops::flags::model::Context;
    use crate::ops::flags::service::evaluate;
    use devagotchi_contracts::Edition;
    let word =
        |edition, channel| match evaluate(&SIGN_UP, &[], &Context::hub(edition, channel, channel))
            .value
        {
            Value::Text(word) => word,
            Value::Bool(_) => panic!("a word"),
        };
    assert_eq!(word(Edition::SelfHosted, "release"), "nobody");
    assert_eq!(word(Edition::Hosted, "main"), "invite_only");
    assert_eq!(word(Edition::Hosted, "release"), "invite_only");
    assert_eq!(word(Edition::Hosted, "dev"), "open");
    assert_eq!(word(Edition::Hosted, "ci"), "open");
    // Each of its words names one admission, and nothing else is one.
    for admission in Admission::ALL {
        assert_eq!(Admission::from_value(admission.value()), Some(admission));
        assert!(SIGN_UP.takes(&Value::Text(admission.value().into())));
    }
    assert!(!SIGN_UP.takes(&Value::Text("closed".into())));
    assert!(!SIGN_UP.takes(&Value::Bool(true)));
}
