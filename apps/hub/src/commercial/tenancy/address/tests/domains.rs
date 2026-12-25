//! A space's own domain over HTTP on the test Postgres, its DNS a stand-in: added under the
//! rules and the plan, live only once both records check out, its MCP discovery its own, the
//! edge's certificate check yes for it alone; moved to another space only on that space's own
//! proof; replaced; removed.

use std::net::Ipv4Addr;

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::dns::StandIn;
use super::{EDGE, SUFFIX, address, change, code, domain, get, hub, starter, token};
use crate::commercial::tenancy::tests::hosted::Hosted;

async fn ask(hub: &Hosted, name: &str) -> StatusCode {
    // The edge calls the hub by its own name for it, which is no address the hub routes.
    get(
        hub,
        &format!("/tls/ask?domain={name}"),
        None,
        Some("hub:8787"),
    )
    .await
    .status()
}

/// `domain`'s record of `kind` in an answer.
fn record<'a>(answer: &'a Value, name: &str, kind: &str) -> &'a Value {
    let records = domain(answer, name)["records"].as_array().unwrap();
    records
        .iter()
        .find(|record| record["type"] == kind)
        .unwrap_or_else(|| panic!("no {kind} for {name} in {answer}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_domain_goes_live_only_when_both_records_check_out() {
    let dns = StandIn::start().await;
    let Some(hub) = hub(&dns).await else { return };
    let alice = hub.first_connect("Claude").await;

    // Signed out, the page's answer says where to sign in.
    let response = get(&hub, "/api/v1/tenancy/address", None, None).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body: Value = response.json().await.unwrap();
    assert_eq!(code(&body), "sign_in_required");
    assert!(
        body["error"]["next"]
            .as_str()
            .unwrap()
            .contains("return_to=%2Faccount%2Faddress")
    );

    // On Free, a domain is a paid plan's.
    let (status, page) = address(&hub, &alice.cookie, None).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["domains"]["state"], "paid", "{page}");
    assert_eq!(page["addresses"][0]["kind"], "random", "{page}");
    let (status, refused) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    assert_eq!(
        (status, code(&refused)),
        (StatusCode::FORBIDDEN, "plan_limit"),
        "{refused}"
    );

    // On Starter, one domain: the rules first.
    starter(&hub, &alice).await;
    let (_, page) = address(&hub, &alice.cookie, None).await;
    assert_eq!(page["domains"]["state"], "open", "{page}");
    assert_eq!(page["domains"]["limit"], 1, "{page}");
    let product = hub.config.site().info.product.domain.clone();
    assert!(!product.is_empty());
    for (bad, why) in [
        ("203.0.113.9", "invalid_domain"),
        ("spare.test", "invalid_domain"),
        (&*format!("alice.{SUFFIX}"), "domain_is_an_address"),
        (&*format!("www.{product}"), "domain_is_the_service"),
    ] {
        let (_, refused) = change(&hub, &alice.cookie, "/domains", json!({"domain": bad})).await;
        assert_eq!(code(&refused), why, "{bad}: {refused}");
    }
    let (status, added) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": " Spare-Domain.com "}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    assert_eq!(added["recorded"], "spare-domain.com: added");
    let page = &added["address"];
    let token = token(page, "spare-domain.com");
    assert_eq!(token.len(), 32);
    let txt = record(page, "spare-domain.com", "TXT");
    assert_eq!(txt["name"], "_hub-verify.spare-domain.com");
    assert_eq!(txt["state"], "unchecked");
    assert_eq!(
        record(page, "spare-domain.com", "A")["value"],
        EDGE.to_string()
    );
    assert_eq!(domain(page, "spare-domain.com")["live"], false);
    assert_eq!(page["domains"]["state"], "full", "{page}");
    let (_, again) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    assert_eq!(code(&again), "domain_added", "{again}");
    let (_, second) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": "other-domain.com"}),
    )
    .await;
    assert_eq!(code(&second), "plan_limit", "{second}");

    // Nothing set yet: both missing, nothing live, nothing for the edge.
    let check = json!({"domain": "spare-domain.com"});
    let (_, checked) = change(&hub, &alice.cookie, "/domains/check", check.clone()).await;
    let page = &checked["address"];
    assert_eq!(
        record(page, "spare-domain.com", "TXT")["state"],
        "missing",
        "{page}"
    );
    assert_eq!(record(page, "spare-domain.com", "A")["state"], "missing");
    assert_eq!(domain(page, "spare-domain.com")["live"], false);
    assert_eq!(ask(&hub, "spare-domain.com").await, StatusCode::NOT_FOUND);

    // The address elsewhere and the TXT wrong: still not live, and said why.
    dns.a("spare-domain.com", &[Ipv4Addr::new(198, 51, 100, 4)]);
    dns.txt("_hub-verify.spare-domain.com", &["something-else"]);
    let (_, checked) = change(&hub, &alice.cookie, "/domains/check", check.clone()).await;
    let page = &checked["address"];
    assert_eq!(record(page, "spare-domain.com", "A")["state"], "wrong");
    assert_eq!(
        record(page, "spare-domain.com", "A")["found"],
        json!(["198.51.100.4"])
    );
    assert_eq!(record(page, "spare-domain.com", "TXT")["state"], "wrong");
    let said = domain(page, "spare-domain.com")["message"]
        .as_str()
        .unwrap();
    assert!(
        said.contains("198.51.100.4") && said.contains(&EDGE.to_string()),
        "{said}"
    );

    // An AAAA the server does not have sends people elsewhere: not live either.
    dns.a("spare-domain.com", &[EDGE]);
    dns.txt("_hub-verify.spare-domain.com", &[&token]);
    dns.aaaa("spare-domain.com", &["2001:db8::99".parse().unwrap()]);
    let (_, checked) = change(&hub, &alice.cookie, "/domains/check", check.clone()).await;
    assert_eq!(
        domain(&checked["address"], "spare-domain.com")["live"],
        false,
        "{checked}"
    );

    // Both right: live, an address of the space, and the edge may get its certificate.
    dns.aaaa("spare-domain.com", &[]);
    let (_, checked) = change(&hub, &alice.cookie, "/domains/check", check.clone()).await;
    assert_eq!(checked["recorded"], "spare-domain.com: live", "{checked}");
    let page = &checked["address"];
    assert_eq!(domain(page, "spare-domain.com")["live"], true);
    let custom = (page["addresses"].as_array().unwrap().iter())
        .find(|row| row["kind"] == "custom")
        .unwrap();
    // On the port the hub's own address names, as the edge serves every name on it.
    let port = hub.url.rsplit_once(':').unwrap().1;
    assert_eq!(custom["mcp"], format!("http://spare-domain.com:{port}/mcp"));
    assert_eq!(ask(&hub, "spare-domain.com").await, StatusCode::OK);
    assert_eq!(ask(&hub, "other-domain.com").await, StatusCode::NOT_FOUND);

    // Its MCP discovery names it, and the hub's own sign-in.
    let metadata: Value = get(
        &hub,
        "/.well-known/oauth-protected-resource/mcp",
        None,
        Some("spare-domain.com"),
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(
        metadata["resource"], "http://spare-domain.com/mcp",
        "{metadata}"
    );

    // From another site, nothing changes.
    let crossed = hub
        .http
        .post(format!("{}/api/v1/tenancy/address/domains/remove", hub.url))
        .header("origin", "https://evil.example")
        .header("cookie", &alice.cookie)
        .json(&check)
        .send()
        .await
        .unwrap();
    assert_eq!(crossed.status(), StatusCode::FORBIDDEN);

    // Removed: no longer an address, nothing for the edge, the host answers nobody.
    let (status, removed) = change(&hub, &alice.cookie, "/domains/remove", check.clone()).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    assert!(
        removed["address"]["domains"]["domains"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(ask(&hub, "spare-domain.com").await, StatusCode::NOT_FOUND);
    let gone = get(
        &hub,
        "/.well-known/oauth-protected-resource/mcp",
        None,
        Some("spare-domain.com"),
    )
    .await;
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);
    let (_, unknown) = change(&hub, &alice.cookie, "/domains/check", check).await;
    assert_eq!(code(&unknown), "domain_not_found");
}

/// Add `name` for `cookie`'s space and set its records in the stand-in DNS to its own token.
async fn proven(
    hub: &Hosted,
    dns: &StandIn,
    cookie: &str,
    name: &str,
    replaces: Option<&str>,
) -> Value {
    let (status, added) = change(
        hub,
        cookie,
        "/domains",
        json!({"domain": name, "replaces": replaces}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    dns.a(name, &[EDGE]);
    dns.txt(
        &format!("_hub-verify.{name}"),
        &[&token(&added["address"], name)],
    );
    let (_, checked) = change(hub, cookie, "/domains/check", json!({"domain": name})).await;
    checked
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_domain_moves_only_on_its_new_space_s_own_proof_and_a_new_one_replaces_the_old() {
    let dns = StandIn::start().await;
    let Some(hub) = hub(&dns).await else { return };
    let alice = hub.first_connect("Claude").await;
    let bob = hub.first_connect("Codex").await;
    starter(&hub, &alice).await;
    starter(&hub, &bob).await;
    let checked = proven(&hub, &dns, &alice.cookie, "spare-domain.com", None).await;
    assert_eq!(
        domain(&checked["address"], "spare-domain.com")["live"],
        true,
        "{checked}"
    );

    // Bob may add it, but its records still prove Alice's token: it stays hers.
    let (status, added) = change(
        &hub,
        &bob.cookie,
        "/domains",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let bobs = token(&added["address"], "spare-domain.com");
    let (_, checked) = change(
        &hub,
        &bob.cookie,
        "/domains/check",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    assert_eq!(
        domain(&checked["address"], "spare-domain.com")["live"],
        false,
        "{checked}"
    );
    let (_, page) = address(&hub, &alice.cookie, None).await;
    assert_eq!(domain(&page, "spare-domain.com")["live"], true);

    // Once the domain's DNS holds Bob's token, it is his, and gone from Alice's page.
    dns.txt("_hub-verify.spare-domain.com", &[&bobs]);
    let (_, checked) = change(
        &hub,
        &bob.cookie,
        "/domains/check",
        json!({"domain": "spare-domain.com"}),
    )
    .await;
    let page = &checked["address"];
    assert_eq!(domain(page, "spare-domain.com")["live"], true, "{checked}");
    assert!(
        domain(page, "spare-domain.com")["message"]
            .as_str()
            .unwrap()
            .contains("moved")
    );
    let (_, page) = address(&hub, &alice.cookie, None).await;
    assert!(
        page["domains"]["domains"].as_array().unwrap().is_empty(),
        "{page}"
    );
    assert_eq!(page["domains"]["state"], "open", "{page}");

    // Alice replaces nothing she does not hold; then a new domain takes the old one's place
    // once it checks out, within her one domain.
    let (_, refused) = change(
        &hub,
        &alice.cookie,
        "/domains",
        json!({"domain": "new-domain.com", "replaces": "spare-domain.com"}),
    )
    .await;
    assert_eq!(code(&refused), "invalid_request", "{refused}");
    proven(&hub, &dns, &alice.cookie, "old-domain.com", None).await;
    let checked = proven(
        &hub,
        &dns,
        &alice.cookie,
        "new-domain.com",
        Some("old-domain.com"),
    )
    .await;
    let page = &checked["address"];
    assert_eq!(domain(page, "new-domain.com")["live"], true, "{checked}");
    let names: Vec<&str> = (page["domains"]["domains"].as_array().unwrap().iter())
        .map(|domain| domain["domain"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["new-domain.com"]);
    assert_eq!(ask(&hub, "old-domain.com").await, StatusCode::NOT_FOUND);
    assert_eq!(ask(&hub, "new-domain.com").await, StatusCode::OK);
}
