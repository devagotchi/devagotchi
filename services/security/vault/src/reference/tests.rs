use super::Reference;
use crate::name::{Folder, Name};

#[test]
fn a_reference_is_vaultix_shaped_and_reads_back_as_written() {
    let text = "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD";
    let reference = Reference::parse(text).unwrap();
    assert_eq!(reference.to_string(), text);
    assert_eq!(reference.project(), "local");
    assert_eq!(reference.environment(), "setup");
    assert_eq!(reference.path(), "servers/vm140");
    assert_eq!(reference.name().as_str(), "VM140_SSH_PASSWORD");
    assert_eq!(reference.folder().as_str(), "local/setup/servers/vm140");
    // A Vaultix project id and environment, as X5 writes them.
    let theirs =
        Reference::parse("vaultix://4f1c9a2e-77b0-4c1d-9e1e-2b3c4d5e6f70/prod/stripe#STRIPE_KEY")
            .unwrap();
    assert_eq!(theirs.project(), "4f1c9a2e-77b0-4c1d-9e1e-2b3c4d5e6f70");
    assert_eq!(theirs.path(), "stripe");
    let top = Reference::parse("vaultix://local/setup#GITHUB_TOKEN").unwrap();
    assert_eq!(top.path(), "");
}

#[test]
fn the_setups_own_place_is_local_setup() {
    let path = Folder::parse("servers/vm140").unwrap();
    let name = Name::parse("VM140_SSH_PASSWORD").unwrap();
    assert_eq!(
        Reference::setup(Some(&path), name.clone()).to_string(),
        "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD"
    );
    assert_eq!(
        Reference::setup(None, name).to_string(),
        "vaultix://local/setup#VM140_SSH_PASSWORD"
    );
}

#[test]
fn what_is_not_a_reference_is_refused_with_its_shape() {
    for bad in [
        "VM140_SSH_PASSWORD",
        "vaultix://local#NAME",
        "vaultix://local/setup",
        "vaultix://local/setup#lower",
        "vaultix://Local/setup#NAME",
        "vaultix://local/setup/../x#NAME",
        "https://local/setup#NAME",
    ] {
        let error = Reference::parse(bad).unwrap_err();
        assert!(error.code.starts_with("vault_"), "{bad}: {error}");
        assert!(
            error.code == "vault_name_invalid"
                || error
                    .message
                    .contains("vaultix://<project>/<environment>/<path>#<NAME>"),
            "{bad}: {error}"
        );
    }
}
