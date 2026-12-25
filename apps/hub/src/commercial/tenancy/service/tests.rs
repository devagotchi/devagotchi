//! The setup guide as the engine reads it (`model.rs` `SetupAnswer::read`, `tenancy_service_get`):
//! each step's state from its fact, counted without the optional and the unchecked; payments only
//! where the edition takes them, which the edition says (`Extensions::with_billing`), never a page.

use serde_json::{Value, json};

use super::model::{SetupAnswer, SetupFacts, SetupState, SetupStepId};
use crate::commercial::tenancy::{
    tests::tenants::hosted_with_edition, web::tests::operator::operator_cookie,
};

fn facts() -> SetupFacts {
    SetupFacts {
        hosts: false,
        records_right: false,
        mail: false,
        google: false,
        github: false,
        sign_up_chosen: false,
        plans_saved: false,
        billing: false,
        staff: 0,
    }
}

fn state(answer: &SetupAnswer, id: SetupStepId) -> Option<SetupState> {
    answer
        .steps
        .iter()
        .find(|step| step.id == id)
        .map(|step| step.state)
}

#[test]
fn each_step_is_read_from_its_fact_and_counted_without_the_optional_and_the_unchecked() {
    let fresh = SetupAnswer::read(facts());
    // Claimed; seven to do (domain, mail, Google, GitHub, who gets in, plans); search unchecked;
    // staff optional; no payments without billing.
    assert_eq!((fresh.done, fresh.of), (1, 7));
    assert_eq!(
        state(&fresh, SetupStepId::Ownership),
        Some(SetupState::Ready)
    );
    assert_eq!(
        state(&fresh, SetupStepId::Search),
        Some(SetupState::Unchecked)
    );
    assert_eq!(state(&fresh, SetupStepId::Payments), None);
    assert!(
        fresh
            .steps
            .iter()
            .find(|step| step.id == SetupStepId::Staff)
            .unwrap()
            .optional
    );

    // The domain needs its hosts and every record right.
    let hosts = SetupAnswer::read(SetupFacts {
        hosts: true,
        ..facts()
    });
    assert_eq!(state(&hosts, SetupStepId::Domain), Some(SetupState::ToDo));
    let all = SetupAnswer::read(SetupFacts {
        hosts: true,
        records_right: true,
        mail: true,
        google: true,
        github: true,
        sign_up_chosen: true,
        plans_saved: true,
        billing: true,
        staff: 2,
    });
    assert_eq!((all.done, all.of), (7, 7));
    assert_eq!(
        state(&all, SetupStepId::Payments),
        Some(SetupState::Unchecked)
    );
    assert_eq!(state(&all, SetupStepId::Staff), Some(SetupState::Ready));
    // The order the guide walks.
    let order: Vec<SetupStepId> = all.steps.iter().map(|step| step.id).collect();
    assert_eq!(
        order,
        [
            SetupStepId::Ownership,
            SetupStepId::Domain,
            SetupStepId::Mail,
            SetupStepId::Google,
            SetupStepId::Github,
            SetupStepId::Search,
            SetupStepId::SignUp,
            SetupStepId::Plans,
            SetupStepId::Payments,
            SetupStepId::Staff,
        ]
    );
}

async fn service(extensions: crate::commercial::extensions::Extensions) -> Option<Value> {
    let hub = hosted_with_edition(
        None,
        |_, _| json!({ "operators": ["github:42"] }),
        extensions,
    )
    .await?;
    let cookie = operator_cookie(&hub).await;
    let response = hub
        .http
        .get(format!("{}/api/v1/tenancy/service", hub.url))
        .header("sec-fetch-site", "same-origin")
        .header(reqwest::header::COOKIE, cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status().as_u16(), 200);
    Some(response.json().await.unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_service_says_whether_the_edition_takes_payments_and_how_far_setup_is() {
    let Some(core) = service(crate::commercial::extensions::Extensions::core()).await else {
        return;
    };
    assert_eq!(core["billing"], false, "{core}");
    let ids: Vec<&str> = core["setup"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| step["id"].as_str().unwrap())
        .collect();
    assert!(!ids.contains(&"payments"), "{ids:?}");
    assert_eq!(ids.first(), Some(&"ownership"));
    assert_eq!(core["setup"]["steps"][0]["state"], "ready");
    // No hosts of its own on this hub: the domain is still to do.
    assert_eq!(core["setup"]["steps"][1]["id"], "domain");
    assert_eq!(core["setup"]["steps"][1]["state"], "to_do");

    let paying = service(crate::commercial::extensions::Extensions::core().with_billing())
        .await
        .unwrap();
    assert_eq!(paying["billing"], true);
    assert!(
        paying["setup"]["steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|step| step["id"] == "payments" && step["state"] == "unchecked"),
        "{paying}"
    );
}
