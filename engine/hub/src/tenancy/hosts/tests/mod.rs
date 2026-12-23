//! Tenant addresses: the rules a host is read by (here), a hosted hub routing by host, end to
//! end over HTTP on the test Postgres (`routing`), usernames (`usernames`, C13), and every space's
//! automatic address with its certificate (`addresses`).

mod addresses;
mod routing;
mod usernames;

use super::model::{normalize, resource_host, resources_at};

#[test]
fn a_host_is_read_lowercase_without_its_port_or_trailing_dot() {
    assert_eq!(
        normalize("Quiet-Falcon-17.Hub.Example:443").as_deref(),
        Some("quiet-falcon-17.hub.example")
    );
    assert_eq!(normalize("hub.example.").as_deref(), Some("hub.example"));
    assert_eq!(normalize("[::1]:8787").as_deref(), Some("::1"));
    assert_eq!(normalize("127.0.0.1:8787").as_deref(), Some("127.0.0.1"));
    for bad in ["", "a b", "evil/host", "a@b"] {
        assert_eq!(normalize(bad), None, "{bad:?}");
    }
}

#[test]
fn a_resource_names_its_host_and_a_host_has_two_resources() {
    assert_eq!(
        resource_host("https://a.hub.example/mcp").as_deref(),
        Some("a.hub.example")
    );
    assert_eq!(
        resource_host("https://a.hub.example").as_deref(),
        Some("a.hub.example")
    );
    assert_eq!(resource_host("https://a.hub.example/other"), None);
    assert_eq!(resource_host("ftp://a.hub.example"), None);
    assert_eq!(
        resources_at("https://a.hub.example/"),
        [
            "https://a.hub.example".to_string(),
            "https://a.hub.example/mcp".to_string()
        ]
    );
}

#[test]
fn a_credential_is_good_at_its_own_address_and_loopback_names_are_one() {
    use super::model::resource_at;
    assert!(resource_at(
        "https://a.hub.example",
        "https://a.hub.example/mcp"
    ));
    assert!(resource_at(
        "https://a.hub.example",
        "https://a.hub.example/"
    ));
    assert!(!resource_at(
        "https://a.hub.example",
        "https://b.hub.example/mcp"
    ));
    // This machine's loopback names, the same scheme and port.
    assert!(resource_at(
        "http://127.0.0.1:8787",
        "http://localhost:8787/mcp"
    ));
    assert!(resource_at("http://localhost:8787", "http://[::1]:8787"));
    assert!(!resource_at(
        "http://127.0.0.1:8787",
        "http://localhost:9999/mcp"
    ));
    assert!(!resource_at(
        "http://127.0.0.1:8787",
        "https://localhost:8787/mcp"
    ));
    assert!(!resource_at(
        "http://127.0.0.1:8787",
        "http://localhost:8787/other"
    ));
    // A name under `.localhost` is a name of its own, as every other.
    assert!(!resource_at(
        "http://127.0.0.1:8787",
        "http://app.hub.localhost:8787/mcp"
    ));
}
