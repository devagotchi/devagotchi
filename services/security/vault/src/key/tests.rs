use super::{Keychain, KeychainError, Memory, NoKeychain, os};

/// A secret kept, read back, replaced and forgotten in `keychain`, under an account of its own.
fn round_trip(keychain: &dyn Keychain) {
    let mut id = [0u8; 8];
    getrandom::fill(&mut id).unwrap();
    let account = format!(
        "test-{}",
        id.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    assert_eq!(keychain.get(&account).unwrap(), None, "nothing kept yet");
    keychain.set(&account, "first-value").unwrap();
    assert_eq!(
        keychain
            .get(&account)
            .unwrap()
            .as_deref()
            .map(String::as_str),
        Some("first-value")
    );
    keychain.set(&account, "second-value").unwrap();
    assert_eq!(
        keychain
            .get(&account)
            .unwrap()
            .as_deref()
            .map(String::as_str),
        Some("second-value"),
        "set replaces"
    );
    keychain.delete(&account).unwrap();
    assert_eq!(keychain.get(&account).unwrap(), None, "forgotten");
    keychain.delete(&account).unwrap();
}

#[test]
fn a_memory_keychain_does_what_a_keychain_does_and_can_refuse() {
    round_trip(&Memory::default());
    let locked = Memory::refusing("locked");
    assert_eq!(
        locked.set("a", "b"),
        Err(KeychainError::Refused("locked".to_string()))
    );
}

#[test]
fn no_keychain_says_why_on_every_call() {
    let none = NoKeychain("no session bus".to_string());
    for answer in [
        none.get("a").map(|_| ()),
        none.set("a", "b"),
        none.delete("a"),
    ] {
        assert_eq!(
            answer,
            Err(KeychainError::Absent("no session bus".to_string()))
        );
    }
}

/// Windows Credential Manager and the macOS login keychain, for real: a generic credential of
/// this test's own, made and removed.
#[cfg(any(windows, target_os = "macos"))]
#[test]
fn the_systems_own_keychain_keeps_reads_replaces_and_forgets_a_secret() {
    let keychain = os();
    assert_ne!(keychain.label(), "none", "this system has a keychain");
    round_trip(keychain.as_ref());
}

/// Linux: the Secret Service when this session has one (CI's Docker proof runs it under
/// gnome-keyring with DEVAGOTCHI_TEST_SECRET_SERVICE=1, and then it must be there); otherwise the
/// system has none, says why, and the vault's key file is what it gets.
#[cfg(target_os = "linux")]
#[test]
fn on_linux_the_secret_service_keeps_a_secret_or_its_absence_is_said() {
    let wanted = std::env::var("DEVAGOTCHI_TEST_SECRET_SERVICE").is_ok_and(|v| v == "1");
    let keychain = os();
    if keychain.label() == "none" {
        assert!(
            !wanted,
            "DEVAGOTCHI_TEST_SECRET_SERVICE=1 but no Secret Service answers: {:?}",
            keychain.get("probe")
        );
        let Err(KeychainError::Absent(why)) = keychain.get("probe") else {
            panic!("no keychain answers Absent");
        };
        assert!(why.contains("Secret Service"), "{why}");
        println!("no Secret Service here ({why}): the vault keeps its key in its key file");
        return;
    }
    round_trip(keychain.as_ref());
}
