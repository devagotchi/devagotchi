//! The sign-up fields (`identity::profile::fields`, POA&M 325): the rule as data and its defaults,
//! today's rule (`rule.rs`); what every path asks by it: sign-up, an invite's plan, the profile gate,
//! Add a customer and the claim (`paths.rs`); and the page's endpoints, with who may read and change
//! them (`api.rs`). On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`) where they keep anything.

mod api;
mod paths;
mod rule;

use std::sync::Arc;

use serde_json::json;

use crate::engine::config::{TenancyConfig, TenancyMode};
use crate::engine::store::testing;
use crate::identity::accounts::Accounts;
use crate::identity::profile::fields::model::{AccountField, AccountKind, Ask, FieldChange};

const PASSWORD: &str = "a long and unusual passphrase";

/// A hosted hub's accounts on `store`, open to sign-ups (or as `rule` says), with a free plan (the
/// default, 16 and older) and a paid one (18 and older).
async fn hosted(store: &testing::TestStore, rule: &str) -> (Accounts, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let site = crate::commercial::tenancy::tests::access::site_dir(dir.path(), "site", |value| {
        value["plans"] = json!([
            { "id": "free", "name": "Free", "price": "Free", "free": true, "default": true },
            { "id": "pro", "name": "Pro", "price": "$12 a month" }
        ]);
    });
    let site = crate::site::Site::load(&site).unwrap();
    let accounts = Accounts::open(store.store.clone())
        .await
        .unwrap()
        .with_tenancy(
            TenancyConfig {
                mode: TenancyMode::Multi,
                ..Default::default()
            },
            Vec::new(),
        )
        .with_site(
            Arc::new(crate::site::SiteCell::new(Arc::new(site))),
            "http://127.0.0.1:1",
        );
    let flags = Arc::new(
        crate::ops::flags::service::Flags::open(store.store.clone())
            .await
            .unwrap(),
    );
    let value = crate::commercial::tenancy::access::Admission::from_word(rule)
        .unwrap()
        .value();
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(value.into()),
    }];
    flags
        .set(
            "server",
            crate::commercial::tenancy::access::model::SIGN_UP.key,
            &rules,
        )
        .await
        .unwrap();
    (accounts.with_flags(flags), dir)
}

/// One cell to set.
fn cell(
    kind: AccountKind,
    plan: Option<&str>,
    field: AccountField,
    ask: Option<Ask>,
) -> FieldChange {
    FieldChange {
        kind,
        plan: plan.map(str::to_string),
        field,
        ask,
    }
}
