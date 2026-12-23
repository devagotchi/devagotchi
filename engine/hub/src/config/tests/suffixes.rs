//! `tenancy.domains`, the suffixes a hosted hub's spaces get their own addresses under: as
//! `install.sh` sets them for a hosted hub (`DEVAGOTCHI_HUB_TENANCY_DOMAINS`, its default
//! `hub.<the install's domain>`), over the file's.

use super::*;

fn hosted(domains: &[&str]) -> String {
    serde_json::json!({
        "listen": "127.0.0.1:8787",
        "public_url": "https://app.example.com",
        "auth": { "mode": "hub" },
        "tenancy": { "mode": "multi", "domains": domains },
        "brokers": [],
        "grants": []
    })
    .to_string()
}

#[test]
fn the_spaces_suffixes_come_from_the_environment_over_the_file() {
    let file = hosted(&["from-the-file.example"]);
    // Read lowercase, without a wildcard or a trailing dot.
    let config = HubConfig::parse_with(&file, |name| {
        (name == DOMAINS_ENV).then(|| " Hub.Example.com. , *.spaces.example.net,".to_string())
    })
    .unwrap();
    assert_eq!(
        config.tenancy.domains,
        ["hub.example.com", "spaces.example.net"]
    );
    assert_eq!(
        config.tenant_suffixes(),
        ["hub.example.com", "spaces.example.net"]
    );
    // Unset, or empty as compose passes an unset one: the file's.
    for unset in [None, Some(" ")] {
        let config = HubConfig::parse_with(&file, |name| {
            (name == DOMAINS_ENV)
                .then(|| unset.map(str::to_string))
                .flatten()
        })
        .unwrap();
        assert_eq!(
            config.tenancy.domains,
            ["from-the-file.example"],
            "{unset:?}"
        );
    }
    // Held to the rule every suffix keeps.
    let bad = HubConfig::parse_with(&file, |name| {
        (name == DOMAINS_ENV).then(|| "hub_example".to_string())
    })
    .unwrap_err();
    assert!(bad.message.contains("tenancy.domains"), "{}", bad.message);
    // A hub with one owner gives its space no address of its own, whatever it lists.
    let single = serde_json::json!({
        "listen": "127.0.0.1:8787",
        "public_url": "https://hub.example.com",
        "auth": { "mode": "hub" },
        "tenancy": { "domains": ["hub.hub.example.com"] },
        "brokers": [],
        "grants": []
    });
    let config = HubConfig::parse(&single.to_string()).unwrap();
    assert!(config.tenant_suffixes().is_empty());
}
