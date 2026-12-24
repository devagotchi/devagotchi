use super::{DataKey, bound_to, open, seal};

#[test]
fn a_value_opens_under_its_own_key_and_name_only() {
    let key = DataKey::random().unwrap();
    let bound = bound_to("v1", "servers/vm140", "VM140_SSH_PASSWORD");
    let sealed = seal(&key, &bound, "correct horse battery staple").unwrap();
    assert!(!sealed.contains("correct horse"));
    assert_eq!(
        open(&key, &bound, &sealed).unwrap().as_str(),
        "correct horse battery staple"
    );
    // Another name, another folder, another vault: refused.
    for other in [
        bound_to("v1", "servers/vm140", "VM141_SSH_PASSWORD"),
        bound_to("v1", "servers/vm141", "VM140_SSH_PASSWORD"),
        bound_to("v2", "servers/vm140", "VM140_SSH_PASSWORD"),
    ] {
        let error = open(&key, &other, &sealed).unwrap_err();
        assert_eq!(error.code, "vault_sealed_refused");
    }
    // Another key: refused.
    let wrong = DataKey::random().unwrap();
    assert_eq!(
        open(&wrong, &bound, &sealed).unwrap_err().code,
        "vault_sealed_refused"
    );
}

#[test]
fn a_changed_byte_does_not_open_and_each_seal_is_new() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let key = DataKey::random().unwrap();
    let bound = bound_to("v1", "general", "TOKEN");
    let sealed = seal(&key, &bound, "s3cret-value").unwrap();
    assert_ne!(seal(&key, &bound, "s3cret-value").unwrap(), sealed);
    let mut bytes = STANDARD.decode(&sealed).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    let changed = STANDARD.encode(bytes);
    assert!(open(&key, &bound, &changed).is_err());
    assert!(open(&key, &bound, "not base64 at all!").is_err());
    assert!(open(&key, &bound, "AAAA").is_err());
}

#[test]
fn the_key_is_written_and_read_back_and_a_damaged_one_refused() {
    let key = DataKey::random().unwrap();
    let text = key.encoded();
    let again = DataKey::decode(&text).unwrap();
    let bound = bound_to("v1", "general", "TOKEN");
    let sealed = seal(&key, &bound, "value-123").unwrap();
    assert_eq!(open(&again, &bound, &sealed).unwrap().as_str(), "value-123");
    assert_eq!(
        DataKey::decode("dG9vIHNob3J0").unwrap_err().code,
        "vault_key_damaged"
    );
    assert_eq!(
        DataKey::decode("***").unwrap_err().code,
        "vault_key_damaged"
    );
    assert_eq!(format!("{key:?}"), "DataKey", "the key never prints");
}
