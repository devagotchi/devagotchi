//! Transfer: a copy's id is stable for its retry key and a plain name, so a retried copy finds
//! its part file again. The copy itself runs on real machines in the hub probe (every OS) and on
//! the broker in `files::chunks::tests`.

use super::service::transfer_id;

#[test]
fn a_copys_id_is_its_retry_keys_and_a_name_a_part_file_takes() {
    let keyed = transfer_id(Some("deploy-42"));
    assert_eq!(
        keyed,
        transfer_id(Some("deploy-42")),
        "the same key, the same part file"
    );
    assert_ne!(keyed, transfer_id(Some("deploy-43")));
    assert_ne!(
        transfer_id(None),
        transfer_id(None),
        "no key, a new one each time"
    );
    for id in [keyed, transfer_id(None)] {
        assert!(devagotchi_contracts::valid_transfer(&id), "{id}");
    }
}
