use super::*;

pub(crate) fn config(key: &ed25519_dalek::SigningKey) -> HelperConfig {
    HelperConfig {
        hub_url: "https://hub.example".into(),
        hub_key: BASE64.encode(key.verifying_key().as_bytes()),
        machine: "web-1".into(),
        peer_uid: 1000,
        peer_gid: 1000,
        socket: default_socket(),
        state: default_state(),
    }
}

#[test]
fn the_facts_are_the_hub_the_machine_and_the_key() {
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let facts = config(&key).facts().unwrap();
    assert_eq!(
        facts.hub,
        hex::encode(Sha256::digest(b"https://hub.example"))
    );
    assert_eq!(facts.machine, "web-1");
    assert_eq!(
        facts.key_sha256,
        hex::encode(Sha256::digest(key.verifying_key().as_bytes()))
    );
}

#[test]
fn a_file_is_read_and_checked() {
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("root-helper.json");
    let mut text = serde_json::to_value(config(&key)).unwrap();
    text.as_object_mut().unwrap().remove("socket");
    std::fs::write(&path, text.to_string()).unwrap();
    let owner = owner_of(&path);
    let loaded = HelperConfig::load(&path, owner).unwrap();
    assert_eq!(loaded.socket, default_socket());
    for broken in [
        serde_json::json!({"hub_key": "short"}),
        serde_json::json!({"machine": ""}),
        serde_json::json!({"hub_url": "hub.example"}),
        serde_json::json!({"state": "relative"}),
        serde_json::json!({"extra": 1}),
    ] {
        let mut text = serde_json::to_value(config(&key)).unwrap();
        for (name, value) in broken.as_object().unwrap() {
            text[name] = value.clone();
        }
        std::fs::write(&path, text.to_string()).unwrap();
        let refused = HelperConfig::load(&path, owner).unwrap_err();
        assert_eq!(refused.code, "invalid_config", "{broken}");
    }
}

#[cfg(unix)]
fn owner_of(path: &Path) -> u32 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).unwrap().uid()
}

#[cfg(not(unix))]
fn owner_of(_: &Path) -> u32 {
    0
}

/// Only root's file is believed: another account's, or one others may write, is refused.
#[cfg(unix)]
#[test]
fn another_accounts_file_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("root-helper.json");
    std::fs::write(&path, serde_json::to_string(&config(&key)).unwrap()).unwrap();
    let owner = owner_of(&path);
    assert_eq!(
        HelperConfig::load(&path, owner + 1).unwrap_err().code,
        "invalid_config"
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert_eq!(
        HelperConfig::load(&path, owner).unwrap_err().code,
        "invalid_config"
    );
}

/// The installer pins what the hub's key page says, only when the page names the URL it was
/// fetched from and agrees with itself; the file it writes loads back.
#[test]
fn the_key_page_is_pinned_only_when_it_names_its_own_url() {
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let ours = config(&key);
    let facts = ours.facts().unwrap();
    let page = serde_json::json!({
        "url": ours.hub_url,
        "hub": facts.hub,
        "key": ours.hub_key,
        "key_sha256": facts.key_sha256,
    });
    let pinned =
        HelperConfig::from_key_page(&ours.hub_url, "web-1", &page.to_string(), 1000, 1000).unwrap();
    assert_eq!(pinned, ours);
    let elsewhere =
        HelperConfig::from_key_page("https://other.example", "web-1", &page.to_string(), 1, 1);
    assert_eq!(elsewhere.unwrap_err().code, "invalid_config");
    let mut lying = page.clone();
    lying["key_sha256"] = serde_json::json!("0".repeat(64));
    let refused = HelperConfig::from_key_page(&ours.hub_url, "web-1", &lying.to_string(), 1, 1);
    assert_eq!(refused.unwrap_err().code, "invalid_config");

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("etc").join("root-helper.json");
    pinned.write(&path).unwrap();
    assert_eq!(HelperConfig::load(&path, owner_of(&path)).unwrap(), pinned);
}
