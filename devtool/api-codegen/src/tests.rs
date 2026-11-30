use super::*;

/// The generated client on disk is the one the Rust makes now. To refresh it after changing
/// a wire type or an endpoint: `cargo run -p devagotchi-api-codegen`.
#[test]
fn the_generated_client_is_the_one_the_rust_makes() {
    let stale = stale(&root()).unwrap();
    assert!(
        stale.is_empty(),
        "stale: {stale:?}; run `cargo run -p devagotchi-api-codegen` and commit the result"
    );
}

#[test]
fn every_domain_has_one_file_with_every_endpoint_typed() {
    let files = generate().unwrap();
    let domains = devagotchi_hub::api::domains();
    assert_eq!(files.len(), domains.len());
    for ((domain, endpoints), file) in domains.iter().zip(&files) {
        assert!(file.text.starts_with(HEADER), "{domain}");
        for endpoint in *endpoints {
            assert!(
                file.text
                    .contains(&format!("export const {}: Endpoint<", camel(endpoint.name))),
                "{domain}: {}",
                endpoint.name
            );
        }
    }
}

#[test]
fn names_become_camel_case() {
    assert_eq!(camel("connectors_list"), "connectorsList");
    assert_eq!(camel("machines_inspect_now"), "machinesInspectNow");
}
