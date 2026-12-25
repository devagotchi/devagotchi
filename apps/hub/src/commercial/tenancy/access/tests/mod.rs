//! Early access and plans in the store, on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets
//! it), a file per subject: waiting and being let in (`waiting`), the operator's admissions and
//! plan changes (`operator`), and plans held and walled by tenant (`plans`). The helpers are here.

use std::{net::IpAddr, sync::Mutex};

use super::*;

mod operator;
mod plans;
mod waiting;
use crate::{
    engine::config::{TenancyConfig, TenancyMode, tenancy::UnsecuredLimits},
    engine::store::testing::{self, TestStore},
    identity::accounts::identities::Proven,
    site::{SiteCell, tests::neutral_with},
};

const HUB: &str = "https://hub.example.org";

/// The neutral site (plans `free` and `team`); its free plan connects one AI app at a time.
fn site() -> Arc<Site> {
    Arc::new(neutral_with(move |dir| {
        let path = dir.join("site.json");
        let mut value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        value["plans"][0]["limits"]["clients"] = 1.into();
        std::fs::write(&path, value.to_string()).unwrap();
    }))
}

/// Who may sign up on `accounts`' hub from now on: the flag `tenancy.sign_up` set to `word` for
/// everyone, as Cloud Admin › Sign-ups sets it.
async fn sign_up(accounts: &Accounts, word: &str) {
    let rules = [crate::ops::flags::model::Rule {
        when: Vec::new(),
        value: crate::ops::flags::model::Value::Text(word.into()),
    }];
    accounts
        .flags
        .set("server", model::SIGN_UP.key, &rules)
        .await
        .unwrap();
}

/// The flags on `store`, for accounts that ask them.
async fn flags(store: &crate::engine::store::Store) -> Arc<crate::ops::flags::service::Flags> {
    Arc::new(
        crate::ops::flags::service::Flags::open(store.clone())
            .await
            .unwrap(),
    )
}

fn hosted() -> TenancyConfig {
    TenancyConfig {
        mode: TenancyMode::Multi,
        starts_per_hour: 100,
        max_unsecured: 100,
        unsecured: UnsecuredLimits {
            machines: 10,
            clients: 10,
            idle_days: 14,
        },
        ..TenancyConfig::default()
    }
}

/// Accounts on every store, a hosted hub reading `cell`, `operators` its operators.
async fn stores(cell: &Arc<SiteCell>, operators: &[&str]) -> Vec<(TestStore, Arc<Accounts>)> {
    let mut out = Vec::new();
    for store in testing::stores().await {
        let accounts = Accounts::open(store.store.clone())
            .await
            .unwrap()
            .with_tenancy(hosted(), operators.iter().map(|o| o.to_string()).collect())
            .with_site(cell.clone(), HUB)
            .with_flags(flags(&store.store).await);
        out.push((store, Arc::new(accounts)));
    }
    out
}

fn ip(n: u8) -> IpAddr {
    IpAddr::from([198, 51, 100, n])
}

fn proven(provider: &str, subject: &str, email: Option<&str>) -> Proven {
    Proven {
        provider: provider.into(),
        subject: subject.into(),
        verified_email: email.map(str::to_string),
        name: None,
    }
}

/// A person's first connect: their account (with its access) and its browser session.
async fn first_connect(accounts: &Accounts, n: u8) -> (Account, String) {
    accounts.start_unsecured(ip(n), "Claude").await.unwrap()
}

/// What a request of `session`'s sees: its access, settled now.
async fn seen(accounts: &Accounts, session: &str) -> Access {
    accounts
        .session(session)
        .await
        .unwrap()
        .expect("a live session")
        .account
        .access
        .expect("an account in a tenant has its access")
}

fn events(list: &[tenants::Event], name: &str) -> Vec<tenants::Event> {
    list.iter().filter(|e| e.event == name).cloned().collect()
}
