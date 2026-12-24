//! The local store, through the seam every consumer uses ([`SecretSource`]): saved and listed by
//! reference only, opened by reference only, its key in the keychain or (with none) a file only its
//! owner reads, and a value bound to where it is.

use std::path::Path;
use std::sync::Arc;

use super::{KeyAt, LocalStore, SecretSource, named, resolve, when};
use crate::key::{Keychain, Memory, NoKeychain};
use crate::reference::Reference;
use crate::seal::DataKey;

const VALUE: &str = "hunter2-correct-horse";
const VM140: &str = "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD";

fn reference(text: &str) -> Reference {
    Reference::parse(text).unwrap()
}

fn dir(state: &Path) -> std::path::PathBuf {
    state.join(".userdata").join("secrets")
}

/// Every byte of every file under `dir`, searched for `needle`.
fn anywhere(dir: &Path, needle: &str) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                anywhere(&path, needle)
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
            }
        })
}

fn store(state: &Path) -> (LocalStore, Arc<Memory>) {
    let keychain = Arc::new(Memory::default());
    (LocalStore::new(state, keychain.clone()), keychain)
}

fn meta_id(state: &Path) -> String {
    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir(state).join("vault.json")).unwrap()).unwrap();
    meta["id"].as_str().unwrap().to_string()
}

#[test]
fn a_value_is_saved_and_listed_by_reference_only_and_opened_by_it() {
    let state = tempfile::tempdir().unwrap();
    let (source, _keychain) = store(state.path());
    assert!(source.list().unwrap().is_empty());
    assert_eq!(
        source.place().unwrap().key,
        None,
        "no store until the first save"
    );

    let saved = source.save(&reference(VM140), VALUE).unwrap();
    assert_eq!(saved.reference, VM140);
    assert_eq!(
        (saved.name.as_str(), saved.folder.as_str()),
        ("VM140_SSH_PASSWORD", "servers/vm140")
    );
    let file = dir(state.path())
        .join("local")
        .join("setup")
        .join("servers")
        .join("vm140")
        .join("VM140_SSH_PASSWORD.sealed");
    assert!(file.is_file(), "kept at the reference's own words");
    let listed = source.list().unwrap();
    assert_eq!(listed, vec![saved.clone()]);
    assert!(!serde_json::to_string(&listed).unwrap().contains(VALUE));
    assert!(!anywhere(state.path(), VALUE), "the value is in no file");
    assert_eq!(resolve(&source, VM140).unwrap().as_str(), VALUE);
    assert_eq!(named(&source, "VM140_SSH_PASSWORD").unwrap(), vec![saved]);
    let place = source.place().unwrap();
    assert_eq!(place.key, Some(KeyAt::Keychain));
    assert!(
        place.key_words().contains("a keychain in memory"),
        "{}",
        place.key_words()
    );
    assert!(
        !dir(state.path()).join("vault.key").exists(),
        "no key file beside a keychain"
    );
}

#[test]
fn a_name_may_be_kept_in_two_places_and_each_reference_opens_its_own() {
    let state = tempfile::tempdir().unwrap();
    let (source, _keychain) = store(state.path());
    let setup = reference("vaultix://local/setup#GITHUB_TOKEN");
    let other = reference("vaultix://local/ci/github#GITHUB_TOKEN");
    source.save(&setup, "first-value").unwrap();
    source.save(&setup, "second-value").unwrap();
    source.save(&other, "other-value").unwrap();
    assert_eq!(
        source.list().unwrap().len(),
        2,
        "saved again at its reference: replaced"
    );
    assert_eq!(source.open(&setup).unwrap().as_str(), "second-value");
    assert_eq!(source.open(&other).unwrap().as_str(), "other-value");
    assert_eq!(named(&source, "GITHUB_TOKEN").unwrap().len(), 2);
    for bad in ["", "a\0b"] {
        assert_eq!(
            source.save(&setup, bad).unwrap_err().code,
            "vault_value_invalid"
        );
    }
    let missing = source
        .open(&reference("vaultix://local/setup#NOT_KEPT"))
        .unwrap_err();
    assert_eq!(missing.code, "vault_not_found");
    assert!(
        missing
            .message
            .contains("devagotchi secret set vaultix://local/setup#NOT_KEPT"),
        "{missing}"
    );
    assert_eq!(
        resolve(&source, "NOT_A_REFERENCE").unwrap_err().code,
        "vault_reference_invalid"
    );
}

#[test]
fn the_last_remove_forgets_the_key_and_the_store() {
    let state = tempfile::tempdir().unwrap();
    let (source, keychain) = store(state.path());
    let one = reference("vaultix://local/setup/servers/a#ONE");
    let two = reference("vaultix://local/setup/servers/b#TWO");
    source.save(&one, "value-one").unwrap();
    source.save(&two, "value-two").unwrap();
    let id = meta_id(state.path());
    assert!(keychain.holds(&id));
    source.remove(&one).unwrap();
    assert!(
        !dir(state.path())
            .join("local")
            .join("setup")
            .join("servers")
            .join("a")
            .exists(),
        "its empty folder goes too"
    );
    assert!(keychain.holds(&id), "a secret is still kept");
    source.remove(&two).unwrap();
    assert!(!keychain.holds(&id), "the key went with the last secret");
    assert!(!dir(state.path()).join("vault.json").exists());
    assert_eq!(source.remove(&two).unwrap_err().code, "vault_not_found");
}

#[test]
fn where_there_is_no_keychain_the_key_is_a_file_only_its_owner_reads_and_that_is_said() {
    let state = tempfile::tempdir().unwrap();
    let source = LocalStore::new(
        state.path(),
        Arc::new(NoKeychain("no Secret Service on this server".to_string())),
    );
    let db = reference("vaultix://local/setup#DB_PASSWORD");
    source.save(&db, VALUE).unwrap();
    let place = source.place().unwrap();
    assert_eq!(place.key, Some(KeyAt::File));
    assert_eq!(
        place.why_file.as_deref(),
        Some("no Secret Service on this server")
    );
    assert!(
        place
            .key_words()
            .contains("no keychain (no Secret Service on this server)"),
        "{}",
        place.key_words()
    );
    let key_file = dir(state.path()).join("vault.key");
    assert_eq!(
        place.key_file.as_deref(),
        Some(key_file.display().to_string().as_str())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&key_file), 0o600);
        assert_eq!(mode(&dir(state.path())), 0o700);
        assert_eq!(
            mode(
                &dir(state.path())
                    .join("local")
                    .join("setup")
                    .join("DB_PASSWORD.sealed")
            ),
            0o600
        );
        // A key file others may read is not used.
        std::fs::set_permissions(&key_file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(source.open(&db).unwrap_err().code, "vault_key_exposed");
        std::fs::set_permissions(&key_file, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    assert_eq!(source.open(&db).unwrap().as_str(), VALUE);
    assert!(!anywhere(state.path(), VALUE));
    source.remove(&db).unwrap();
    assert!(!key_file.exists(), "the key file goes with the last secret");
}

#[test]
fn a_keychain_that_refuses_is_never_passed_over_for_a_file() {
    let state = tempfile::tempdir().unwrap();
    let source = LocalStore::new(
        state.path(),
        Arc::new(Memory::refusing("the login keychain is locked")),
    );
    let error = source
        .save(&reference("vaultix://local/setup#TOKEN"), VALUE)
        .unwrap_err();
    assert_eq!(error.code, "vault_key_unavailable");
    assert!(error.message.contains("locked"), "{error}");
    assert!(!dir(state.path()).join("vault.key").exists());
    assert!(!dir(state.path()).join("vault.json").exists());
}

#[test]
fn a_value_opens_only_under_its_own_reference_and_key() {
    let state = tempfile::tempdir().unwrap();
    let (source, keychain) = store(state.path());
    let vm141 = reference("vaultix://local/setup/servers/vm141#VM141_SSH_PASSWORD");
    source.save(&reference(VM140), VALUE).unwrap();
    source.save(&vm141, "other-value").unwrap();
    let servers = dir(state.path())
        .join("local")
        .join("setup")
        .join("servers");
    let file = |f: &str, n: &str| servers.join(f).join(format!("{n}.sealed"));

    // Copied under another name: listed as moved, and it does not open there.
    std::fs::copy(
        file("vm140", "VM140_SSH_PASSWORD"),
        file("vm140", "STOLEN_PASSWORD"),
    )
    .unwrap();
    let stolen = reference("vaultix://local/setup/servers/vm140#STOLEN_PASSWORD");
    let moved = source
        .list()
        .unwrap()
        .into_iter()
        .find(|s| s.name == "STOLEN_PASSWORD")
        .unwrap();
    assert!(
        moved.damaged.as_deref().unwrap().contains("moved"),
        "{moved:?}"
    );
    assert_eq!(source.open(&stolen).unwrap_err().code, "vault_damaged");
    std::fs::remove_file(file("vm140", "STOLEN_PASSWORD")).unwrap();

    // Another secret's file put in its place, its own words changed to match: the seal refuses.
    let other = std::fs::read_to_string(file("vm141", "VM141_SSH_PASSWORD")).unwrap();
    std::fs::write(
        file("vm140", "VM140_SSH_PASSWORD"),
        other.replace("vm141", "vm140").replace("VM141", "VM140"),
    )
    .unwrap();
    assert_eq!(
        source.open(&reference(VM140)).unwrap_err().code,
        "vault_sealed_refused"
    );

    // Another key in the keychain: nothing opens; no key: said so.
    let id = meta_id(state.path());
    keychain
        .set(&id, &DataKey::random().unwrap().encoded())
        .unwrap();
    assert_eq!(
        source.open(&vm141).unwrap_err().code,
        "vault_sealed_refused"
    );
    keychain.delete(&id).unwrap();
    assert_eq!(source.open(&vm141).unwrap_err().code, "vault_key_missing");
}

#[test]
fn a_time_reads_as_a_utc_date() {
    assert_eq!(when(0), "1970-01-01 00:00 UTC");
    assert_eq!(when(1_798_146_840_000), "2026-12-24 21:14 UTC");
    assert_eq!(when(951_782_400_000), "2000-02-29 00:00 UTC");
}
