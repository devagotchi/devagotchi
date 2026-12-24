use std::collections::BTreeMap;

use super::{is_reference, names_in, resolve};

fn inputs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn a_plans_reference_is_filled_from_the_answers_into_a_vaultix_reference() {
    let template = "vaultix://local/setup/servers/{server}#{server}_SSH_PASSWORD";
    assert!(is_reference(template));
    assert_eq!(names_in(template), vec!["server", "server"]);
    for (server, text) in [
        (
            "vm140",
            "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD",
        ),
        (
            "203.0.113.5",
            "vaultix://local/setup/servers/203.0.113.5#SERVER_203_0_113_5_SSH_PASSWORD",
        ),
        (
            "Host.Example.com",
            "vaultix://local/setup/servers/host.example.com#HOST_EXAMPLE_COM_SSH_PASSWORD",
        ),
    ] {
        let found = resolve(template, &inputs(&[("server", server)])).unwrap();
        assert_eq!(found.to_string(), text);
        // Kept as text among the run's inputs, it reads back the same.
        assert_eq!(
            resolve(&found.to_string(), &BTreeMap::new()).unwrap(),
            found
        );
    }
}

#[test]
fn a_reference_that_cannot_be_filled_or_named_is_refused() {
    let none = BTreeMap::new();
    for (template, says) in [
        (
            "vaultix://local/setup/servers/{server}#{server}_PW",
            "needs server",
        ),
        ("vaultix://local/setup#lower_case", "not a secret's name"),
        ("vaultix://Local/setup#NAME", "not a secret's reference"),
        ("{secret:VM140_SSH_PASSWORD}", "no vaultix://"),
        ("VM140_SSH_PASSWORD", "no vaultix://"),
    ] {
        let error = resolve(template, &none).unwrap_err();
        assert!(error.0.contains(says), "{template}: {}", error.0);
    }
}
