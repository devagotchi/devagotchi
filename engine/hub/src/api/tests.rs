use std::collections::BTreeSet;

use super::*;

fn snake_case(name: &str) -> bool {
    !name.is_empty()
        && name.split('_').count() >= 2
        && name.split('_').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

#[test]
fn every_endpoint_follows_the_pattern() {
    let mut names = BTreeSet::new();
    let mut routes = BTreeSet::new();
    for endpoint in endpoints() {
        assert!(
            snake_case(endpoint.name),
            "{}: <domain>_<verb> in snake_case",
            endpoint.name
        );
        assert!(
            names.insert(endpoint.name),
            "{} is declared twice",
            endpoint.name
        );
        assert!(
            endpoint.path.starts_with("/api/v1/"),
            "{}: {}",
            endpoint.name,
            endpoint.path
        );
        assert!(
            routes.insert((endpoint.method.as_str(), endpoint.path)),
            "{} {} is declared twice",
            endpoint.method.as_str(),
            endpoint.path
        );
        assert!(
            !endpoint.output.is_empty(),
            "{}: names its answer type",
            endpoint.name
        );
    }
    assert!(!names.is_empty());
}

#[test]
fn every_domain_is_named_once_in_snake_case() {
    let mut seen = BTreeSet::new();
    for (domain, endpoints) in domains() {
        assert!(
            domain.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
            "{domain}"
        );
        assert!(seen.insert(domain), "{domain} is listed twice");
        assert!(!endpoints.is_empty(), "{domain} lists no endpoint");
    }
}
