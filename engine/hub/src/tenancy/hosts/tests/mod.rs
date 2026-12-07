//! Tenant addresses: the rules a host is read by (here), and a hosted hub routing by host,
//! end to end over HTTP on the test Postgres (`routing`).

mod routing;

use super::model::{normalize, resource_host, resources_at, under};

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
fn a_host_is_under_a_suffix_by_exactly_one_label() {
    let domains = vec![
        "hub.devagotchi.com".to_string(),
        "hub.shippin.app".to_string(),
    ];
    assert_eq!(
        under("quiet-falcon-17.hub.shippin.app", &domains),
        Some(("quiet-falcon-17", "hub.shippin.app"))
    );
    for not in [
        "hub.shippin.app",
        "a.b.hub.shippin.app",
        "x.shippin.app",
        "xhub.shippin.app",
    ] {
        assert_eq!(under(not, &domains), None, "{not}");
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
