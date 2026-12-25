//! The DNS domain's tests, a file per subject. The conformance suite (`conformance`, and each
//! vendor's own catch in `limits`) runs every adapter against its vendor's stand-in
//! (`stand_in`), without Postgres. The rest go over HTTP as the router serves them, on a hosted
//! hub whose product has hosts of its own under `example.localhost`, against a stand-in
//! Cloudflare (or another vendor's), on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI
//! sets it): the screen's answer, a fix (each create, update and replacement, nothing else
//! touched, each change on the chain), its steps streamed as it runs, who may read and set, the
//! token never answered, the command line, the wildcard every space's address needs (`spaces`),
//! and the adapters not yet run against their vendor behind their flag (`flags`).

mod address;
mod answer;
mod cli;
mod conformance;
mod domain;
mod fix;
mod flags;
mod limits;
mod permissions;
mod proof;
mod rdap;
mod spaces;
pub(crate) mod stand_in;
mod stream;
mod token;

use std::net::Ipv4Addr;

use devagotchi_providers::Kind;
use reqwest::header;
use serde_json::{Value, json};

use crate::commercial::tenancy::tests::tenants::{Hosted, hosted_with};
use crate::deployment::dns::model::Address;
use crate::ops::providers::model::ProviderConnect;
use stand_in::{Kit, StandIn, VENDORS};

/// The token the stand-in takes.
pub(super) const TOKEN: &str = "cf-token-for-the-dns-tests-7a1c";
/// The server's public address in these tests.
pub(super) const IPV4: Ipv4Addr = Ipv4Addr::new(203, 0, 113, 7);

/// The service's hosts here, in the order the answer lists them.
pub(super) const HOSTS: [&str; 7] = [
    "example.localhost",
    "www.example.localhost",
    "app.example.localhost",
    "auth.example.localhost",
    "mcp.example.localhost",
    "api.example.localhost",
    "ops.example.localhost",
];

/// A hosted hub run by `github:42`, whose app is `app.example.localhost` with the site, sign-in,
/// MCP, the API and the panel on their own hosts, and the stand-in vendor it calls.
pub(super) struct World {
    pub(super) hub: Hosted,
    pub(super) port: String,
    pub(super) vendor: StandIn,
}

/// The world with the server at [`IPV4`] and Cloudflare connected with [`TOKEN`].
pub(super) async fn world() -> Option<World> {
    let world = bare(Some(Address {
        ipv4: Some(IPV4),
        ipv6: None,
    }))
    .await?;
    world.connect().await;
    Some(world)
}

/// The world with the server at `address` (none: not set) and no DNS provider connected, its
/// stand-in Cloudflare's.
pub(super) async fn bare(address: Option<Address>) -> Option<World> {
    bare_with(&stand_in::cloudflare::KIT, address).await
}

/// The world with the server at `address` and no DNS provider connected, its stand-in `kit`'s.
pub(super) async fn bare_with(kit: &'static Kit, address: Option<Address>) -> Option<World> {
    made(kit, address, None).await
}

/// The world, its spaces' addresses made under `suffix` when one is given (`tenancy.domains`).
pub(super) async fn made(
    kit: &'static Kit,
    address: Option<Address>,
    suffix: Option<&str>,
) -> Option<World> {
    let mut port = String::new();
    let hub = hosted_with(None, |_, url| {
        port = url.rsplit_once(':').unwrap().1.to_string();
        let mut extra = json!({
            "operators": ["github:42"],
            "public_url": format!("http://app.example.localhost:{port}"),
            "hosts": { "site": "example.localhost", "auth": "auth.example.localhost",
                "mcp": "mcp.example.localhost", "api": "api.example.localhost",
                "ops": "ops.example.localhost" }
        });
        if let Some(suffix) = suffix {
            extra["tenancy"] = json!({ "mode": "multi", "domains": [suffix],
                "starts_per_hour": 100, "anonymous_connect": true });
        }
        extra
    })
    .await?;
    let vendor = StandIn::start(kit, "example.localhost").await;
    hub.hub.dns.send_to(&vendor.url);
    if let Some(address) = address {
        hub.hub.dns.point_at(address);
    }
    hub.hub
        .providers
        .as_ref()
        .unwrap()
        .send_checks_to(&vendor.url);
    Some(World { hub, port, vendor })
}

impl World {
    pub(super) fn providers(&self) -> &crate::ops::providers::service::Providers {
        self.hub.hub.providers.as_ref().unwrap()
    }

    /// The stand-in's vendor connected with its credentials ([`TOKEN`] for Cloudflare), as the
    /// Providers screen connects it.
    pub(super) async fn connect(&self) {
        let kit = self.vendor.kit;
        self.providers()
            .connect(
                "github:42",
                &ProviderConnect {
                    kind: Kind::Dns,
                    provider: kit.id.into(),
                    label: None,
                    credentials: kit.credentials(),
                },
            )
            .await
            .unwrap();
    }

    /// The panel's own origin, where Cloud Admin's pages are.
    pub(super) fn ops_origin(&self) -> String {
        format!("http://ops.example.localhost:{}", self.port)
    }
}

/// The operator signed in, as their browser's cookie, and their account.
pub(super) async fn operator(world: &World) -> (String, String) {
    let cookie =
        crate::commercial::tenancy::web::tests::operator::operator_cookie(&world.hub).await;
    let id = world.hub.config.owner_id().unwrap().to_string();
    (id, cookie)
}

/// `email`'s account holding the built-in role `role`, signed in: its id and its cookie.
pub(super) async fn holding(world: &World, email: &str, role: &str) -> (String, String) {
    let accounts = &world.hub.accounts;
    let account = accounts
        .sign_up_password(email, "a long enough password")
        .await
        .unwrap();
    accounts
        .authz()
        .grant(&account.id, role, "server", None)
        .await
        .unwrap();
    // The session a sign-in opens, and for staff the panel's own beside it (ADR 0011).
    let cookie = format!(
        "dg_session={}; dg_staff={}",
        accounts.open_session(&account.id, None).await.unwrap(),
        accounts.open_staff_session(&account.id).await.unwrap()
    );
    (account.id, cookie)
}

/// What the DNS screen reads, as this hub's own page asks (`cookie` None: signed out).
pub(super) async fn get(world: &World, cookie: Option<&str>) -> (u16, Value) {
    let mut request = world
        .hub
        .http
        .get(format!("{}/api/v1/dns", world.hub.url))
        .header("sec-fetch-site", "same-origin");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A fix posted from `origin` to the panel's own name, as Cloud Admin's page there posts it (a page
/// changes things on its own name alone, ADR 0011).
pub(super) async fn fix_from(
    world: &World,
    cookie: &str,
    origin: &str,
    body: Value,
) -> (u16, Value) {
    let response = world
        .hub
        .http
        .post(format!("{}/api/v1/dns/fix", world.hub.url))
        .header(
            header::HOST,
            format!("ops.example.localhost:{}", world.port),
        )
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// A fix from the panel's own page.
pub(super) async fn fix(world: &World, cookie: &str, body: Value) -> (u16, Value) {
    fix_from(world, cookie, &world.ops_origin(), body).await
}

/// Refused with `code` and `status`, in words, leading on to `next`.
pub(super) fn refused(answer: &(u16, Value), status: u16, code: &str, next: &str) {
    let (got, body) = answer;
    assert_eq!(*got, status, "{body}");
    assert_eq!(body["error"]["code"], code, "{body}");
    assert!(
        !body["error"]["message"].as_str().unwrap().is_empty(),
        "{body}"
    );
    assert_eq!(body["error"]["next"], next, "{body}");
}

/// The latest events of the hub's home tenant, oldest first: where the changes are audited.
pub(super) async fn chain(world: &World) -> Vec<(String, String, String)> {
    let accounts = &world.hub.accounts;
    let home = accounts.home_tenant().await.unwrap();
    let mut events: Vec<(String, String, String)> = accounts
        .events(&home, 50)
        .await
        .unwrap()
        .into_iter()
        .map(|event| (event.actor, event.event, event.detail))
        .collect();
    events.reverse();
    events
}

/// One host's entry in an answer.
pub(super) fn host<'a>(answer: &'a Value, name: &str) -> &'a Value {
    answer["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|host| host["host"] == name)
        .unwrap_or_else(|| panic!("{name} in {answer}"))
}

/// `claim` for every vendor, each on its own task, so that one vendor's failure does not hide
/// another's: every vendor that fails is named with its words, and the claim fails once, after
/// all of them ran.
pub(super) async fn each<F, Fut>(claim: F)
where
    F: Fn(&'static Kit) -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let mut failed = Vec::new();
    for kit in VENDORS {
        if let Err(error) = tokio::spawn(claim(kit)).await {
            let words = match error.try_into_panic() {
                Ok(panic) => panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string()))
                    .unwrap_or_else(|| "it panicked".into()),
                Err(error) => error.to_string(),
            };
            failed.push(format!("{}: {words}", kit.id));
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} vendors failed:\n{}",
        failed.len(),
        VENDORS.len(),
        failed.join("\n")
    );
}
