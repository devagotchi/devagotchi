//! The catalog is checked as code: every file on disk is compiled in, reads against the schema,
//! sits in its kind's folder, names only credentials it asks for, and says where its facts come
//! from.

use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

use super::*;

fn catalog_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog")
}

fn on_disk() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for kind in fs::read_dir(catalog_dir()).unwrap() {
        let kind = kind.unwrap();
        assert!(kind.path().is_dir(), "only kinds' folders live in catalog/");
        let folder = kind.file_name().into_string().unwrap();
        assert!(Kind::parse(&folder).is_some(), "{folder}: not a kind");
        for file in fs::read_dir(kind.path()).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            assert!(name.ends_with(".json"), "{name}: only providers live here");
            found.insert(format!("{folder}/{name}"));
        }
    }
    found
}

#[test]
fn every_file_on_disk_is_compiled_in_and_nothing_else() {
    let listed: BTreeSet<String> = catalog::FILES.iter().map(|(p, _)| p.to_string()).collect();
    assert_eq!(
        listed,
        on_disk(),
        "catalog.rs lists exactly what is in catalog/"
    );
}

#[test]
fn every_file_reads_and_sits_where_its_kind_and_id_say() {
    for (path, text) in catalog::FILES {
        let provider: Provider =
            serde_json::from_str(text).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(provider.schema, SCHEMA, "{path}");
        assert_eq!(
            *path,
            format!("{}/{}.json", provider.kind.as_str(), provider.id)
        );
        for name in [&provider.id, &provider.vendor] {
            assert!(
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{path}: {name:?}"
            );
        }
    }
}

#[test]
fn ids_are_unique_in_their_kind_and_one_provider_is_recommended_in_each() {
    let mut seen: BTreeSet<(Kind, &str)> = BTreeSet::new();
    let mut recommended: BTreeMap<Kind, Vec<&str>> = BTreeMap::new();
    for provider in all() {
        assert!(
            seen.insert((provider.kind, provider.id.as_str())),
            "{}",
            provider.id
        );
        if provider.recommended {
            recommended
                .entry(provider.kind)
                .or_default()
                .push(&provider.id);
        }
    }
    let kinds: BTreeSet<Kind> = all().iter().map(|provider| provider.kind).collect();
    for kind in kinds {
        let chosen = recommended.get(&kind).cloned().unwrap_or_default();
        assert_eq!(chosen.len(), 1, "{}: recommends {chosen:?}", kind.as_str());
        assert_eq!(
            of_kind(kind).next().map(|provider| provider.id.as_str()),
            chosen.first().copied(),
            "{}: the recommended one comes first",
            kind.as_str()
        );
    }
}

#[test]
fn every_entry_says_how_it_is_known() {
    for provider in all() {
        let v = &provider.verification;
        let id = &provider.id;
        assert!(
            v.on.len() == 10 && v.on.as_bytes()[4] == b'-' && v.on.as_bytes()[7] == b'-',
            "{id}: {}",
            v.on
        );
        assert!(!v.docs.is_empty(), "{id}: names no source");
        for url in &v.docs {
            assert!(url.starts_with("https://"), "{id}: {url}");
        }
        assert_eq!(
            v.level == Proof::Ci,
            v.test.is_some(),
            "{id}: ci names its test"
        );
    }
}

#[test]
fn every_entry_tells_the_operator_what_to_give_and_where_to_get_it() {
    for provider in all() {
        let id = &provider.id;
        assert!(
            !provider.summary.is_empty() && !provider.name.is_empty(),
            "{id}"
        );
        assert!(provider.website.starts_with("https://"), "{id}");
        assert!(provider.get_credentials.url.starts_with("https://"), "{id}");
        assert!(!provider.get_credentials.steps.is_empty(), "{id}: no steps");
        let mut credentials = BTreeSet::new();
        for credential in &provider.credentials {
            assert!(
                !credential.id.is_empty()
                    && credential
                        .id
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                "{id}: {:?}",
                credential.id
            );
            assert!(
                credentials.insert(credential.id.as_str()),
                "{id}: {} twice",
                credential.id
            );
            assert!(!credential.label.is_empty(), "{id}: {}", credential.id);
        }
        assert!(
            provider
                .credentials
                .iter()
                .any(|credential| credential.secret)
                || matches!(provider.connect, Connect::Otlp { .. }),
            "{id}: asks for nothing secret"
        );
    }
}

#[test]
fn every_template_names_only_credentials_its_entry_asks_for() {
    for provider in all() {
        let asked: BTreeSet<&str> = provider.credentials.iter().map(|c| c.id.as_str()).collect();
        for template in provider.templates() {
            for name in placeholders(template) {
                assert!(
                    asked.contains(name),
                    "{}: {template} names {name}",
                    provider.id
                );
            }
        }
    }
}

#[test]
fn the_hub_reaches_each_provider_over_https_only() {
    for provider in all() {
        let id = &provider.id;
        match &provider.connect {
            Connect::Api { base, check, auth } => {
                assert!(
                    base.starts_with("https://") && !base.ends_with('/'),
                    "{id}: {base}"
                );
                if let Auth::Oauth2Token {
                    token_base,
                    token_path,
                    ..
                } = auth
                {
                    assert!(
                        token_base.starts_with("https://")
                            && !token_base.trim_start_matches("https://").contains('/'),
                        "{id}: a token endpoint's origin, nothing after it: {token_base}"
                    );
                    assert!(token_path.starts_with('/'), "{id}: {token_path}");
                }
                assert!(["GET", "POST"].contains(&check.method.as_str()), "{id}");
                assert!(check.path.starts_with('/'), "{id}: {}", check.path);
                if let Some(body) = &check.body {
                    serde_json::from_str::<serde_json::Value>(body)
                        .unwrap_or_else(|error| panic!("{id}: check body: {error}"));
                }
                assert!(
                    !(check.body.is_some() && check.form.is_some()),
                    "{id}: one body"
                );
            }
            Connect::Smtp {
                host, port, tls, ..
            } => {
                assert!(!host.is_empty() && !host.contains('/'), "{id}: {host}");
                // A preset's port and security are its vendor's; a custom server's are the
                // operator's, from a credential with a default (and its choices).
                let from_credential = |template: &str| {
                    let names = placeholders(template);
                    assert_eq!(names.len(), 1, "{id}: {template} names one credential");
                    let credential = provider
                        .credentials
                        .iter()
                        .find(|credential| credential.id == names[0])
                        .unwrap_or_else(|| panic!("{id}: {template}"));
                    assert!(
                        credential.default.is_some(),
                        "{id}: {} has a default",
                        credential.id
                    );
                    credential
                };
                match port {
                    Port::Fixed(port) => {
                        assert!([465, 587, 2465, 2587].contains(port), "{id}: {port}")
                    }
                    Port::From(template) => {
                        let port = from_credential(template).default.clone().unwrap();
                        assert!(
                            port.parse::<u16>().is_ok_and(|port| port > 0),
                            "{id}: {port}"
                        );
                    }
                }
                match tls {
                    Security::Fixed(tls) => assert_ne!(*tls, Tls::None, "{id}: a preset has TLS"),
                    Security::From(template) => {
                        let credential = from_credential(template);
                        assert!(!credential.choices.is_empty(), "{id}: security is chosen");
                        for choice in &credential.choices {
                            assert!(Tls::parse(choice).is_some(), "{id}: {choice}");
                        }
                    }
                }
            }
            Connect::Oidc { issuer, scopes } => {
                assert!(issuer.starts_with("https://"), "{id}: {issuer}");
                assert!(scopes.iter().any(|scope| scope == "openid"), "{id}");
            }
            Connect::Oauth2 {
                authorize_url,
                token_url,
                userinfo_url,
                ..
            } => {
                for url in [authorize_url, token_url, userinfo_url] {
                    assert!(url.starts_with("https://"), "{id}: {url}");
                }
            }
            Connect::Otlp { endpoint, .. } => {
                assert!(endpoint.starts_with("https://"), "{id}: {endpoint}");
            }
        }
    }
}

#[test]
fn only_dns_providers_say_whose_nameservers_they_are() {
    for provider in all() {
        assert_eq!(
            provider.kind == Kind::Dns,
            !provider.nameservers.is_empty(),
            "{}",
            provider.id
        );
        for pattern in &provider.nameservers {
            assert!(
                pattern == &pattern.to_ascii_lowercase() && !pattern.ends_with('.'),
                "{}: {pattern}",
                provider.id
            );
        }
    }
}

#[test]
fn a_domain_s_nameservers_name_its_dns_provider() {
    // devagotchi.com's, as a lookup answered on 2026-12-17.
    let found = dns_for_nameservers(&[
        "javon.ns.cloudflare.com.".to_string(),
        "ariella.ns.cloudflare.com".to_string(),
    ]);
    assert_eq!(
        found.map(|provider| provider.id.as_str()),
        Some("cloudflare")
    );
    assert!(dns_for_nameservers(&["ns.cloudflare.com.evil.test".to_string()]).is_none());
    // A wildcard inside a label: Route 53's numbered servers.
    let found = dns_for_nameservers(&["ns-1536.awsdns-00.co.uk.".to_string()]);
    assert_eq!(found.map(|provider| provider.id.as_str()), Some("route53"));
    assert!(dns_for_nameservers(&["ns-.awsdns-.com".to_string()]).is_none());
    assert!(dns_for_nameservers(&["x.ns-1.awsdns-2.com".to_string()]).is_none());
    assert!(dns_for_nameservers(&[]).is_none());
}

#[test]
fn templates_fill_from_credentials_and_name_what_is_missing() {
    let values: BTreeMap<String, String> = [
        ("prefix".to_string(), "abc".to_string()),
        ("secret".to_string(), "xyz".to_string()),
    ]
    .into();
    assert_eq!(placeholders("{prefix}.{secret}"), ["prefix", "secret"]);
    assert_eq!(fill("{prefix}.{secret}", &values).unwrap(), "abc.xyz");
    assert_eq!(fill("Bearer {token}", &values).unwrap_err(), "token");
    assert_eq!(fill("no placeholder", &values).unwrap(), "no placeholder");
}

#[test]
fn the_answer_lists_every_kind_in_order_and_shows_no_template() {
    let answer = answer();
    assert_eq!(answer.schema, ANSWER_SCHEMA);
    let kinds: Vec<Kind> = answer.kinds.iter().map(|catalog| catalog.kind).collect();
    assert_eq!(kinds, Kind::ALL);
    let text = serde_json::to_string(&answer).unwrap();
    assert!(!text.contains("{api_token}"), "templates stay in the hub");
    assert!(
        !text.contains("api.cloudflare.com"),
        "endpoints stay in the hub"
    );
}

/// The published schema is the one the types make. To refresh it after changing the types:
/// `DEVAGOTCHI_WRITE_SCHEMA=1 cargo test -p devagotchi-providers`.
#[test]
fn the_published_schema_is_the_one_the_types_make() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/provider.v1.schema.json");
    let made = format!("{}\n", serde_json::to_string_pretty(&schema()).unwrap());
    if std::env::var_os("DEVAGOTCHI_WRITE_SCHEMA").is_some() {
        fs::write(&path, &made).unwrap();
    }
    let published = fs::read_to_string(&path)
        .expect("schemas/provider.v1.schema.json")
        .replace("\r\n", "\n");
    assert_eq!(published, made);
}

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

#[test]
fn every_email_entry_says_where_to_sign_up_make_its_key_read_its_guide_and_what_its_domain_needs() {
    let emails: Vec<&Provider> = of_kind(Kind::Email).collect();
    assert!(
        emails.len() >= 18,
        "the mailbox presets, custom SMTP and the senders"
    );
    for provider in emails {
        let id = &provider.id;
        let hosts = provider.hosts();
        // `create`: where the key, app password or SMTP login is made (the runbook's
        // `catalog:email/<id>#create`); `docs`: the vendor's own guide; `sign-up`, unless there
        // is no vendor.
        for needed in ["create", "docs"] {
            assert!(provider.links.contains_key(needed), "{id}: a {needed} link");
        }
        if provider.vendor != "smtp" {
            assert!(
                provider.links.contains_key("sign-up"),
                "{id}: a sign-up link"
            );
        }
        for (link_id, link) in &provider.links {
            let problems = link_problems(link_id, link, &hosts);
            assert!(problems.is_empty(), "{id}: {problems:?}");
        }
        // The records its sending domain publishes: DMARC always, each name with the domain in
        // it, each value naming only the domain or the entry's own credentials.
        assert!(
            provider
                .domain_records
                .iter()
                .any(|record| record.purpose == RecordPurpose::Dmarc),
            "{id}: a DMARC record"
        );
        let mut asked: BTreeSet<&str> =
            provider.credentials.iter().map(|c| c.id.as_str()).collect();
        asked.insert("domain");
        for record in &provider.domain_records {
            assert!(record.name.ends_with("{domain}"), "{id}: {}", record.name);
            for template in [Some(record.name.as_str()), record.value.as_deref()]
                .into_iter()
                .flatten()
            {
                for name in placeholders(template) {
                    assert!(asked.contains(name), "{id}: {template} names {name}");
                }
            }
            if record.purpose == RecordPurpose::Spf {
                let mechanism = record.value.as_deref().unwrap_or_default();
                assert!(
                    mechanism.starts_with("include:"),
                    "{id}: SPF is a mechanism: {mechanism}"
                );
                assert_eq!(record.record_type, RecordType::Txt, "{id}");
            }
            assert_eq!(
                record.priority.is_some(),
                record.record_type == RecordType::Mx,
                "{id}: only an MX record has a priority"
            );
            assert!(
                !record.per_account() || record.note.is_some(),
                "{id}: a record the vendor makes says where to copy it"
            );
        }
        // An API entry and an SMTP preset alike say which is which.
        assert!(matches!(provider.via(), Via::Api | Via::Smtp), "{id}");
        assert_eq!(
            provider.preset(),
            matches!(&provider.connect, Connect::Smtp { host, .. } if placeholders(host).is_empty()),
            "{id}"
        );
    }
    // The mailbox providers' presets, and the senders, each by its id.
    for id in [
        "smtp",
        "gmail",
        "microsoft-365",
        "zoho",
        "fastmail",
        "icloud",
        "proton",
        "proton-bridge",
        "postmark",
        "resend",
        "sendgrid",
        "mailgun",
        "mailgun-eu",
        "amazon-ses",
        "brevo",
        "mailjet",
        "sparkpost",
        "sparkpost-eu",
    ] {
        assert!(find(Kind::Email, id).is_some(), "{id}");
    }
}

#[test]
fn only_email_entries_list_domain_records_and_a_secret_is_never_a_choice() {
    for provider in all() {
        assert_eq!(
            provider.kind == Kind::Email,
            !provider.domain_records.is_empty(),
            "{}",
            provider.id
        );
        for credential in &provider.credentials {
            assert!(
                !(credential.secret
                    && (!credential.choices.is_empty() || credential.default.is_some())),
                "{}: {} is secret, so it is typed",
                provider.id,
                credential.id
            );
            if let Some(default) = &credential.default
                && !credential.choices.is_empty()
            {
                assert!(
                    credential.choices.contains(default),
                    "{}: {}",
                    provider.id,
                    credential.id
                );
            }
        }
    }
}
