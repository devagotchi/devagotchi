//! RDAP against a stand-in: IANA's bootstrap file and a registry, each answering as RFC 9224 and
//! RFC 9083 give them (the bootstrap's `services`, a domain object with its registrar entity,
//! status, events and nameservers; 404 for a name not registered, 429 for one asked too often, a
//! redirect followed); and the reading of both, without a server. No real registry is asked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde_json::{Value, json};

use crate::deployment::dns::domain::rdap::model::{Bootstrap, domain};
use crate::deployment::dns::domain::rdap::service::{Lookup, Rdap};

/// What the stand-in registry answers, by name: a domain object, or a status of its own.
#[derive(Clone)]
pub(crate) enum Held {
    Domain(Value),
    Status(u16),
    Redirect(String),
}

type Table = Arc<Mutex<HashMap<String, Held>>>;

/// The stand-in: the bootstrap file at `/dns.json` naming `<url>/registry/` for `.test` and
/// `.localhost`, an http-only server for `.plain`, and nothing for `.none`.
pub(crate) struct Registry {
    pub(crate) url: String,
    table: Table,
}

/// A domain object as a gTLD registry gives it: its registrar (IANA ID and jCard name), status,
/// its registration and expiration events, and its nameservers.
pub(crate) fn object(
    name: &str,
    iana: u32,
    registrar: &str,
    expires: &str,
    nameservers: &[&str],
) -> Value {
    json!({
        "objectClassName": "domain",
        "rdapConformance": ["rdap_level_0", "icann_rdap_response_profile_1"],
        "handle": "2336799_DOMAIN_TEST-VRSN",
        "ldhName": name.to_ascii_uppercase(),
        "status": ["client transfer prohibited", "active"],
        "events": [
            { "eventAction": "registration", "eventDate": "2019-03-04T10:00:00Z" },
            { "eventAction": "expiration", "eventDate": expires },
            { "eventAction": "last update of RDAP database", "eventDate": "2026-12-23T08:00:00Z" }
        ],
        "entities": [{
            "objectClassName": "entity",
            "handle": iana.to_string(),
            "roles": ["registrar"],
            "publicIds": [{ "type": "IANA Registrar ID", "identifier": iana.to_string() }],
            "vcardArray": ["vcard", [["version", {}, "text", "4.0"], ["fn", {}, "text", registrar]]]
        }],
        "nameservers": nameservers.iter().map(|server| json!({
            "objectClassName": "nameserver", "ldhName": server.to_ascii_uppercase()
        })).collect::<Vec<_>>(),
        "secureDNS": { "delegationSigned": false }
    })
}

impl Registry {
    pub(crate) async fn start() -> Self {
        let table: Table = Arc::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let bootstrap = json!({
            "version": "1.0",
            "publication": "2026-12-02T20:00:03Z",
            "description": "RDAP bootstrap file for Domain Name System registrations",
            "services": [
                [["test", "localhost"], [format!("{url}/registry/")]],
                [["plain"], ["http://rdap.example.invalid/"]]
            ]
        });
        let app = Router::new()
            .route(
                "/dns.json",
                get(move || async move { Json(bootstrap.clone()) }),
            )
            .route("/registry/domain/{name}", get(answer))
            .route("/moved/domain/{name}", get(moved))
            .with_state(table.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self { url, table }
    }

    pub(crate) fn hold(&self, name: &str, held: Held) {
        self.table.lock().unwrap().insert(name.to_string(), held);
    }

    /// An RDAP client asking this stand-in.
    pub(crate) fn client(&self) -> Rdap {
        let rdap = Rdap::default();
        rdap.send_to(&self.url);
        rdap
    }
}

/// The registry's other server, where a redirect leads: what is held as `moved/<name>`.
async fn moved(State(table): State<Table>, Path(name): Path<String>) -> Response {
    answer(State(table), Path(format!("moved/{name}"))).await
}

async fn answer(State(table): State<Table>, Path(name): Path<String>) -> Response {
    let held = table
        .lock()
        .unwrap()
        .get(&name.to_ascii_lowercase())
        .cloned();
    let error = |status: u16, title: &str| {
        (
            StatusCode::from_u16(status).unwrap(),
            [(header::CONTENT_TYPE, "application/rdap+json")],
            Json(json!({ "errorCode": status, "title": title, "description": ["As the stand-in registry says."] })),
        )
            .into_response()
    };
    match held {
        Some(Held::Domain(body)) => (
            [(header::CONTENT_TYPE, "application/rdap+json")],
            Json(body),
        )
            .into_response(),
        Some(Held::Status(status)) => error(status, "Too Many Requests"),
        Some(Held::Redirect(to)) => (StatusCode::FOUND, [(header::LOCATION, to)]).into_response(),
        None => error(404, "Not Found"),
    }
}

#[test]
fn the_bootstrap_names_the_longest_matching_entry_s_servers_https_first() {
    let registry = Bootstrap::parse(
        &json!({
            "version": "1.0", "publication": "2026-12-02T20:00:03Z",
            "services": [
                [["com", "net"], ["http://rdap.example/com/", "https://rdap.example/com/"]],
                [["uk"], ["https://rdap.example/uk/"]],
                [["co.uk"], ["https://rdap.example/co-uk/"]]
            ]
        })
        .to_string(),
    )
    .unwrap();
    assert_eq!(
        registry.bases("App.Example.COM."),
        ["https://rdap.example/com/", "http://rdap.example/com/"]
    );
    assert_eq!(
        registry.bases("example.co.uk"),
        ["https://rdap.example/co-uk/"]
    );
    assert_eq!(
        registry.bases("example.org.uk"),
        ["https://rdap.example/uk/"]
    );
    assert!(registry.bases("example.org").is_empty());
    assert!(
        registry.bases("examplecom").is_empty(),
        "label by label, not by text"
    );
    assert!(Bootstrap::parse(r#"{"version":"2.0","services":[]}"#).is_err());
    assert!(Bootstrap::parse(r#"{"version":"1.0","services":[["com"]]}"#).is_err());
}

#[test]
fn a_domain_object_gives_its_registrar_status_dates_and_nameservers() {
    let body = object(
        "example.test",
        146,
        "GoDaddy.com, LLC",
        "2027-03-04T10:00:00Z",
        &["anna.ns.cloudflare.com", "bob.ns.cloudflare.com."],
    );
    let read = domain(&body.to_string()).unwrap();
    assert_eq!(read.domain, "example.test");
    let registrar = read.registrar.unwrap();
    assert_eq!(
        (registrar.name.as_str(), registrar.iana_id),
        ("GoDaddy.com, LLC", Some(146))
    );
    assert_eq!(read.status, ["client transfer prohibited", "active"]);
    assert_eq!(read.registered.as_deref(), Some("2019-03-04T10:00:00Z"));
    assert_eq!(read.expires.as_deref(), Some("2027-03-04T10:00:00Z"));
    assert_eq!(
        read.nameservers,
        ["anna.ns.cloudflare.com", "bob.ns.cloudflare.com"]
    );

    // A redacted name falls back to the handle; no registrar entity is none.
    let mut redacted = body.clone();
    redacted["entities"][0]["vcardArray"][1][1][3] = json!("");
    assert_eq!(
        domain(&redacted.to_string())
            .unwrap()
            .registrar
            .unwrap()
            .name,
        "146"
    );
    let mut bare = body.clone();
    bare["entities"] = json!([]);
    assert!(domain(&bare.to_string()).unwrap().registrar.is_none());
    assert!(domain(r#"{"objectClassName":"entity"}"#).is_err());
    assert!(domain("not json").is_err());
}

#[tokio::test]
async fn a_lookup_asks_from_the_name_up_to_its_registration() {
    let registry = Registry::start().await;
    let rdap = registry.client();
    registry.hold(
        "example.test",
        Held::Domain(object(
            "example.test",
            146,
            "GoDaddy.com, LLC",
            "2027-03-04T10:00:00Z",
            &["ns1.example.test"],
        )),
    );
    let Lookup::Found {
        registration,
        source,
    } = rdap.lookup("app.Example.test.").await
    else {
        panic!("found");
    };
    assert_eq!(registration.domain, "example.test");
    assert_eq!(
        source,
        format!("{}/registry/domain/example.test", registry.url)
    );

    assert!(matches!(
        rdap.lookup("nothing.test").await,
        Lookup::NotRegistered { .. }
    ));
    assert_eq!(
        rdap.lookup("example.none").await,
        Lookup::NoService { tld: "none".into() }
    );
    assert_eq!(
        rdap.lookup("example.plain").await,
        Lookup::NoService {
            tld: "plain".into()
        },
        "a registry over plain HTTP is not asked"
    );
    let Lookup::Failed(why) = rdap.lookup("bücher.test").await else {
        panic!("a name not in letters, digits and hyphens");
    };
    assert!(why.contains("xn--"), "{why}");
}

#[tokio::test]
async fn a_redirect_is_followed_and_a_registry_that_limits_is_said_so() {
    let registry = Registry::start().await;
    let rdap = registry.client();
    // A relative Location, followed to the registry's other server.
    registry.hold(
        "moved.test",
        Held::Redirect("/moved/domain/moved.test".into()),
    );
    registry.hold(
        "moved/moved.test",
        Held::Domain(object(
            "moved.test",
            1910,
            "Cloudflare, Inc.",
            "2028-01-01T00:00:00Z",
            &[],
        )),
    );
    let Lookup::Found { source, .. } = rdap.lookup("moved.test").await else {
        panic!("followed");
    };
    assert_eq!(source, format!("{}/moved/domain/moved.test", registry.url));

    // A redirect that leads back to itself is not followed forever.
    registry.hold(
        "loop.test",
        Held::Redirect("/registry/domain/loop.test".into()),
    );
    let Lookup::Failed(why) = rdap.lookup("loop.test").await else {
        panic!("a loop");
    };
    assert!(why.contains("redirected more than"), "{why}");
    // One off HTTPS (and off the stand-in) is not asked.
    registry.hold(
        "away.test",
        Held::Redirect("http://rdap.example.invalid/domain/away.test".into()),
    );
    let Lookup::Failed(why) = rdap.lookup("away.test").await else {
        panic!("not https");
    };
    assert!(why.contains("not an https://"), "{why}");

    registry.hold("busy.test", Held::Status(429));
    let Lookup::Failed(why) = rdap.lookup("busy.test").await else {
        panic!("limited");
    };
    assert!(why.contains("429") && why.contains("try again"), "{why}");
}
