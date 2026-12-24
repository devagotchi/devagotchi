//! The operator's links: each on its vendor's host, setting only the parameters its page documents,
//! and the runbook's `catalog:<kind>/<id>#<link>` falling back to the page every entry names.

use super::*;

/// The kinds whose entries carry the operator's links (`links`): every kind, the email entries'
/// since they carry theirs (`every_email_entry_says_where_to_sign_up_…`).
const LINKED: [Kind; 6] = Kind::ALL;

#[test]
fn every_entry_of_a_linked_kind_links_where_its_credential_is_made() {
    for provider in all().iter().filter(|p| LINKED.contains(&p.kind)) {
        let path = format!("{}/{}", provider.kind.as_str(), provider.id);
        // `read`: an entry with no vendor of its own (any OpenID Connect issuer, any collector).
        assert!(
            provider.links.contains_key("create") || provider.links.contains_key("read"),
            "{path}: a create link (or read, for an entry with no vendor)"
        );
    }
}

#[test]
fn every_link_is_on_the_vendors_host_and_sets_only_parameters_it_names() {
    for provider in all() {
        let path = format!("{}/{}", provider.kind.as_str(), provider.id);
        let hosts = provider.hosts();
        for (id, link) in &provider.links {
            let problems = link_problems(id, link, &hosts);
            assert!(problems.is_empty(), "{path}: {problems:?}");
        }
    }
}

#[test]
fn the_link_check_refuses_what_a_link_must_never_be() {
    let hosts = vec!["cloudflare.com".to_string()];
    let link = |url: &str, params: &[&str]| Link {
        url: url.into(),
        label: "Create a token".into(),
        docs: "https://developers.cloudflare.com/x/".into(),
        read: "2026-12-23".into(),
        params: params.iter().map(|p| p.to_string()).collect(),
    };
    let fine = link("https://dash.cloudflare.com/t?name={domain}", &["name"]);
    assert!(link_problems("create", &fine, &hosts).is_empty());
    for (bad, params) in [
        ("http://dash.cloudflare.com/t", &[][..]),
        ("https://dash.cloudflare.example/t", &[]),
        ("https://dash.cloudflare.com/t?invented=1", &[]),
        ("https://dash.cloudflare.com/t", &["name"][..]),
        ("https://dash.cloudflare.com/t?name={api_token}", &["name"]),
    ] {
        assert!(
            !link_problems("create", &link(bad, params), &hosts).is_empty(),
            "{bad} {params:?}"
        );
    }
    assert_eq!(
        query_params("https://a.b/c?x=1&y=%5B%5D#/d?z=2"),
        vec!["x", "y"]
    );
}

#[test]
fn create_falls_back_to_the_page_every_entry_names() {
    for provider in all() {
        assert_eq!(
            provider.link_url("create"),
            Some(
                provider
                    .links
                    .get("create")
                    .map_or(provider.get_credentials.url.as_str(), |link| link
                        .url
                        .as_str())
            ),
            "{}",
            provider.id
        );
    }
    let cloudflare = find(Kind::Dns, "cloudflare").unwrap();
    assert!(
        cloudflare
            .link_url("create")
            .unwrap()
            .contains("permissionGroupKeys=")
    );
    assert_eq!(cloudflare.link_url("nothing"), None);
}
