//! Where the hosts point and which hosts there are: the server's address as it is deployed, and
//! the service's names from the hub's hosts.

use std::collections::HashMap;

use serde_json::json;

use crate::deployment::dns::model::{Address, IPV4_ENV, IPV6_ENV};
use crate::deployment::dns::service::hosts_of;
use crate::engine::config::HubConfig;

fn address(pairs: &[(&str, &str)]) -> Result<Address, String> {
    let env: HashMap<String, String> = pairs
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    Address::from_env(|name| env.get(name).cloned())
}

#[test]
fn the_server_s_address_is_an_ipv4_and_maybe_an_ipv6_it_is_reached_at() {
    assert_eq!(address(&[]).unwrap(), Address::default());
    assert_eq!(
        address(&[(IPV4_ENV, " "), (IPV6_ENV, "")]).unwrap(),
        Address::default(),
        "empty is unset"
    );
    let both = address(&[(IPV4_ENV, " 203.0.113.7 "), (IPV6_ENV, "2001:db8::7")]).unwrap();
    assert_eq!(both.ipv4, Some("203.0.113.7".parse().unwrap()));
    assert_eq!(both.ipv6, Some("2001:db8::7".parse().unwrap()));
    for (name, value) in [
        (IPV4_ENV, "app.example.com"),
        (IPV4_ENV, "2001:db8::7"),
        (IPV4_ENV, "127.0.0.1"),
        (IPV4_ENV, "0.0.0.0"),
        (IPV4_ENV, "169.254.1.1"),
        (IPV4_ENV, "255.255.255.255"),
        (IPV6_ENV, "203.0.113.7"),
        (IPV6_ENV, "::1"),
        (IPV6_ENV, "fe80::1"),
        (IPV6_ENV, "ff02::1"),
    ] {
        let refused = address(&[(name, value)]).expect_err(value);
        assert!(refused.starts_with(name), "{refused}");
    }
}

fn config(extra: serde_json::Value) -> HubConfig {
    let mut value = json!({
        "listen": "127.0.0.1:1",
        "public_url": "https://app.example.com",
        "auth": { "mode": "hub" },
        "brokers": [],
        "grants": []
    });
    for (key, more) in extra.as_object().unwrap() {
        value[key] = more.clone();
    }
    HubConfig::parse(&value.to_string()).unwrap()
}

#[test]
fn the_service_s_hosts_are_the_host_split_s_names_and_never_an_ip_address() {
    let split = config(
        json!({ "hosts": { "site": "example.com", "auth": "auth.example.com",
        "mcp": "mcp.example.com", "api": "api.example.com", "ops": "ops.example.com" } }),
    );
    assert_eq!(
        hosts_of(&split),
        [
            ("site", "example.com".to_string()),
            ("www", "www.example.com".to_string()),
            ("app", "app.example.com".to_string()),
            ("auth", "auth.example.com".to_string()),
            ("mcp", "mcp.example.com".to_string()),
            ("api", "api.example.com".to_string()),
            ("ops", "ops.example.com".to_string()),
        ]
    );
    let alone = config(json!({}));
    assert_eq!(hosts_of(&alone), [("app", "app.example.com".to_string())]);
    let ip = config(json!({ "public_url": "http://127.0.0.1:8787" }));
    assert!(hosts_of(&ip).is_empty(), "an address is no name to keep");
}
