//! A software authenticator (`soft.rs`) stands in for a phone. Every check the verifier
//! makes is broken one at a time.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

use super::{soft::*, *};

mod rsa;

static ORIGINS: std::sync::LazyLock<[String; 2]> = std::sync::LazyLock::new(|| {
    [
        "https://app.devagotchi.com".to_string(),
        "https://auth.devagotchi.com".to_string(),
    ]
});

/// The hosted hub: passkeys for devagotchi.com, run on the app's pages or sign-in's.
fn rp() -> Relying<'static> {
    Relying {
        rp_id: "devagotchi.com",
        origins: &ORIGINS[..],
    }
}

fn stored(credential: &NewCredential) -> Stored<'_> {
    Stored {
        id: &credential.id,
        public_key: &credential.public_key,
        alg: credential.alg,
        backup_eligible: credential.backup_eligible,
    }
}

#[test]
fn every_algorithm_registers_and_signs_in() {
    for alg in [Alg::Es256, Alg::EdDsa, Alg::Rs256] {
        let mut phone = Authenticator::new(alg);
        let challenge = crate::engine::system::random::<32>();
        let credential =
            verify_registration(rp(), &challenge, phone.register(&challenge).registration())
                .unwrap_or_else(|refusal| panic!("{alg:?} registration: {refusal}"));
        assert_eq!(credential.id, phone.id);
        assert_eq!(credential.alg, alg);
        assert_eq!(credential.public_key, phone.spki());
        let challenge = crate::engine::system::random::<32>();
        let sent = phone.assert(&challenge);
        let count = check_assertion(rp(), &challenge, stored(&credential), sent.assertion())
            .unwrap_or_else(|refusal| panic!("{alg:?} assertion: {refusal}"));
        assert_eq!(count, 1);
    }
}

#[test]
fn registration_refusals() {
    let phone = Authenticator::new(Alg::Es256);
    let challenge = [7u8; 32];
    let good = phone.register(&challenge);
    let refused = |sent: &Sent, challenge: &[u8]| {
        verify_registration(rp(), challenge, sent.registration()).unwrap_err()
    };

    assert!(verify_registration(rp(), &challenge, good.registration()).is_ok());
    assert_eq!(refused(&good, &[8u8; 32]).0, "challenge");

    let mut sent = good.clone();
    sent.client_data_json = client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None);
    assert_eq!(refused(&sent, &challenge).0, "client data type");

    let mut sent = good.clone();
    sent.client_data_json = client_data(
        "webauthn.create",
        &challenge,
        "https://devagotchi.com.evil.example",
        None,
    );
    assert_eq!(refused(&sent, &challenge).0, "origin");

    let mut sent = good.clone();
    sent.client_data_json = client_data(
        "webauthn.create",
        &challenge,
        rp().origins[0].as_str(),
        Some(true),
    );
    assert_eq!(refused(&sent, &challenge).0, "cross-origin");

    let mut sent = good.clone();
    sent.authenticator_data = phone.auth_data("evil.example", FLAG_UP | FLAG_UV | FLAG_AT, true);
    assert_eq!(refused(&sent, &challenge).0, "rp id");

    let mut sent = good.clone();
    sent.authenticator_data = phone.auth_data(rp().rp_id, FLAG_UV | FLAG_AT, true);
    assert_eq!(refused(&sent, &challenge).0, "user not present");

    let mut sent = good.clone();
    sent.authenticator_data = phone.auth_data(rp().rp_id, FLAG_UP | FLAG_AT, true);
    assert_eq!(refused(&sent, &challenge).0, "user not verified");

    let mut sent = good.clone();
    sent.authenticator_data = phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false);
    assert_eq!(refused(&sent, &challenge).0, "no attested credential");

    let mut sent = good.clone();
    sent.credential_id = vec![1, 2, 3];
    assert_eq!(refused(&sent, &challenge).0, "credential id");

    let mut sent = good.clone();
    sent.alg = -35; // ES384: not accepted
    assert_eq!(refused(&sent, &challenge).0, "algorithm");

    let mut sent = good.clone();
    sent.public_key = vec![0x30, 0x03, 0x02, 0x01, 0x00];
    assert_eq!(refused(&sent, &challenge).0, "public key");

    let mut sent = good.clone();
    sent.public_key = Authenticator::new(Alg::EdDsa).spki(); // an Ed25519 key declared ES256
    assert_eq!(refused(&sent, &challenge).0, "public key");

    let mut sent = good.clone();
    sent.authenticator_data.truncate(AUTH_DATA_HEADER + 10);
    assert_eq!(refused(&sent, &challenge).0, "authenticator data");

    let mut sent = good.clone();
    sent.client_data_json = b"{not json".to_vec();
    assert_eq!(refused(&sent, &challenge).0, "client data");
}

#[test]
fn assertion_refusals() {
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [9u8; 32];
    let credential =
        verify_registration(rp(), &challenge, phone.register(&challenge).registration()).unwrap();
    let good = phone.assert(&challenge);
    let refused = |sent: &Sent, challenge: &[u8]| {
        check_assertion(rp(), challenge, stored(&credential), sent.assertion()).unwrap_err()
    };

    assert_eq!(refused(&good, &[1u8; 32]).0, "challenge");

    let mut sent = good.clone();
    sent.signature[10] ^= 0x01;
    assert_eq!(refused(&sent, &challenge).0, "signature");

    // Valid signatures over the wrong things.
    let wrong_type = phone.signed(
        client_data(
            "webauthn.create",
            &challenge,
            rp().origins[0].as_str(),
            None,
        ),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&wrong_type, &challenge).0, "client data type");
    let wrong_origin = phone.signed(
        client_data("webauthn.get", &challenge, "https://evil.example", None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&wrong_origin, &challenge).0, "origin");
    // A page on sign-in's own host (the product's `hosts.auth`) runs the same ceremony for the
    // same passkey.
    let on_sign_in_host = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[1].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert!(
        check_assertion(
            rp(),
            &challenge,
            stored(&credential),
            on_sign_in_host.assertion()
        )
        .is_ok()
    );
    let wrong_rp = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data("evil.example", FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&wrong_rp, &challenge).0, "rp id");
    let unverified = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP, false),
    );
    assert_eq!(refused(&unverified, &challenge).0, "user not verified");

    // Another credential's assertion is not this one's.
    let mut sent = good.clone();
    sent.credential_id = vec![4, 5, 6];
    assert_eq!(refused(&sent, &challenge).0, "credential id");

    // The counter it reports, for the store to compare with what it holds
    // (`accounts::tests::signing_in_moves_the_counter_forward…`).
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&credential), good.assertion()),
        Ok(1)
    );
}

#[test]
fn authenticators_that_keep_no_counter_still_sign_in() {
    // Synced passkeys report 0 every time; 0 after 0 is not a clone.
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [3u8; 32];
    let mut registered = phone.register(&challenge);
    registered.authenticator_data =
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_AT | FLAG_BE, true);
    let credential = verify_registration(rp(), &challenge, registered.registration()).unwrap();
    phone.count = 0;
    let client = client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None);
    let data = phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_BE, false);
    let sent = phone.signed(client, data);
    // 0 is reported as it is; the store takes 0 after 0 and refuses 0 after anything else.
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&credential), sent.assertion()),
        Ok(0)
    );
}

#[test]
fn backup_eligibility_is_recorded() {
    let phone = Authenticator::new(Alg::Es256);
    let challenge = [5u8; 32];
    let mut sent = phone.register(&challenge);
    sent.authenticator_data =
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_AT | FLAG_BE, true);
    assert!(
        verify_registration(rp(), &challenge, sent.registration())
            .unwrap()
            .backup_eligible
    );
    let sent = phone.register(&challenge);
    assert!(
        !verify_registration(rp(), &challenge, sent.registration())
            .unwrap()
            .backup_eligible
    );
}

#[test]
fn a_checked_sign_in_carries_what_was_verified_and_needs_the_user_handle() {
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [8u8; 32];
    let credential =
        verify_registration(rp(), &challenge, phone.register(&challenge).registration()).unwrap();
    assert_eq!(
        credential.challenge, challenge,
        "registered against this challenge"
    );
    let row = crate::identity::accounts::Passkey {
        id: credential.id.clone(),
        account: "acct_aaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        label: "phone".into(),
        public_key: credential.public_key.clone(),
        alg: credential.alg,
        sign_count: 0,
        backup_eligible: credential.backup_eligible,
    };
    let sent = phone.assert(&challenge);
    let handle = b"acct_aaaaaaaaaaaaaaaaaaaaaaaaaa";
    let checked = check_sign_in(rp(), &challenge, &row, sent.assertion(), Some(handle)).unwrap();
    assert_eq!(checked.id, row.id);
    assert_eq!(
        checked.public_key, row.public_key,
        "the key that verified it"
    );
    assert_eq!(checked.sign_count, 1);
    assert_eq!(checked.user_handle, handle);
    assert_eq!(checked.challenge, challenge);
    // Every sign-in here is with a discoverable passkey, which always returns its handle.
    assert_eq!(
        check_sign_in(rp(), &challenge, &row, sent.assertion(), None).unwrap_err(),
        Refusal("user handle")
    );
    // Another passkey's assertion is refused before anything is returned.
    let other = Authenticator::new(Alg::Es256);
    let mut theirs = row.clone();
    theirs.public_key = other.spki();
    assert_eq!(
        check_sign_in(rp(), &challenge, &theirs, sent.assertion(), Some(handle)).unwrap_err(),
        Refusal("signature")
    );
}

#[test]
fn malformed_authenticator_data_is_refused_without_reading_past_it() {
    let phone = Authenticator::new(Alg::Es256);
    let challenge = [2u8; 32];
    let good = phone.register(&challenge);
    let refused = |data: Vec<u8>| {
        let mut sent = good.clone();
        sent.authenticator_data = data;
        verify_registration(rp(), &challenge, sent.registration()).unwrap_err()
    };
    let header = |length: u16| {
        let mut data = phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_AT, false);
        data.extend_from_slice(&[0u8; 16]);
        data.extend_from_slice(&length.to_be_bytes());
        data
    };
    assert_eq!(
        refused(good.authenticator_data[..36].to_vec()).0,
        "authenticator data"
    );
    assert_eq!(refused(Vec::new()).0, "authenticator data");
    // A credential id of length 0, over 1023, or running one byte past the data.
    assert_eq!(refused(header(0)).0, "authenticator data");
    let mut long = header(1024);
    long.extend_from_slice(&[1u8; 1024]);
    assert_eq!(refused(long).0, "authenticator data");
    let mut short = header(phone.id.len() as u16 + 1);
    short.extend_from_slice(&phone.id);
    assert_eq!(refused(short).0, "authenticator data");
}

#[test]
fn backup_state_needs_eligibility_and_eligibility_never_changes() {
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [4u8; 32];
    // Backed up (BS) but not eligible (BE) is a contradiction the spec says to refuse.
    let mut sent = phone.register(&challenge);
    sent.authenticator_data =
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_AT | FLAG_BS, true);
    assert_eq!(
        verify_registration(rp(), &challenge, sent.registration()),
        Err(Refusal("backup state"))
    );

    let single =
        verify_registration(rp(), &challenge, phone.register(&challenge).registration()).unwrap();
    assert!(!single.backup_eligible);
    let bs_only = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_BS, false),
    );
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&single), bs_only.assertion()),
        Err(Refusal("backup state"))
    );
    // Eligibility is fixed when a credential is made: a change means another credential.
    phone.count = 1;
    let now_eligible = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV | FLAG_BE | FLAG_BS, false),
    );
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&single), now_eligible.assertion()),
        Err(Refusal("backup eligibility"))
    );
    let mut synced = single.clone();
    synced.backup_eligible = true;
    let not_eligible = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&synced), not_eligible.assertion()),
        Err(Refusal("backup eligibility"))
    );
    assert_eq!(
        check_assertion(rp(), &challenge, stored(&synced), now_eligible.assertion()),
        Ok(1)
    );
}

#[test]
fn embedded_and_padded_client_data_is_refused() {
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [1u8; 32];
    let credential =
        verify_registration(rp(), &challenge, phone.register(&challenge).registration()).unwrap();
    // A page framed in another site carries topOrigin; the hub's pages are never framed.
    let mut framed: serde_json::Value = serde_json::from_slice(&client_data(
        "webauthn.create",
        &challenge,
        rp().origins[0].as_str(),
        None,
    ))
    .unwrap();
    framed["topOrigin"] = "https://evil.example".into();
    let mut sent = phone.register(&challenge);
    sent.client_data_json = serde_json::to_vec(&framed).unwrap();
    assert_eq!(
        verify_registration(rp(), &challenge, sent.registration()),
        Err(Refusal("cross-origin"))
    );
    // The challenge is compared exactly: base64url without padding, as browsers send it.
    let mut padded: serde_json::Value = serde_json::from_slice(&client_data(
        "webauthn.create",
        &challenge,
        rp().origins[0].as_str(),
        None,
    ))
    .unwrap();
    padded["challenge"] = format!("{}=", URL_SAFE_NO_PAD.encode(challenge)).into();
    let mut sent = phone.register(&challenge);
    sent.client_data_json = serde_json::to_vec(&padded).unwrap();
    assert_eq!(
        verify_registration(rp(), &challenge, sent.registration()),
        Err(Refusal("challenge"))
    );

    // The same checks on the sign-in side, each under a valid signature.
    let refused = |sent: &Sent| {
        check_assertion(rp(), &challenge, stored(&credential), sent.assertion()).unwrap_err()
    };
    phone.count = 1;
    framed["type"] = "webauthn.get".into();
    let framed = phone.signed(
        serde_json::to_vec(&framed).unwrap(),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&framed).0, "cross-origin");
    let cross = phone.signed(
        client_data(
            "webauthn.get",
            &challenge,
            rp().origins[0].as_str(),
            Some(true),
        ),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&cross).0, "cross-origin");
    let absent = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UV, false),
    );
    assert_eq!(refused(&absent).0, "user not present");
    let short = phone.signed(
        client_data("webauthn.get", &challenge, rp().origins[0].as_str(), None),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false)[..36].to_vec(),
    );
    assert_eq!(refused(&short).0, "authenticator data");
    let garbled = phone.signed(
        b"{\"type\":".to_vec(),
        phone.auth_data(rp().rp_id, FLAG_UP | FLAG_UV, false),
    );
    assert_eq!(refused(&garbled).0, "client data");
}

#[test]
fn a_checked_sign_in_leaves_the_counter_to_the_store() {
    // The store compares the counter with what it holds now, inside the transaction that
    // spends the challenge; a sign-in whose counter went back reaches it, so the copy is
    // dealt with only for a live challenge of this hub's.
    let mut phone = Authenticator::new(Alg::Es256);
    let challenge = [9u8; 32];
    let credential =
        verify_registration(rp(), &challenge, phone.register(&challenge).registration()).unwrap();
    let row = crate::identity::accounts::Passkey {
        id: credential.id.clone(),
        account: "acct_aaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        label: "key".into(),
        public_key: credential.public_key.clone(),
        alg: credential.alg,
        sign_count: 7,
        backup_eligible: credential.backup_eligible,
    };
    let sent = phone.assert(&challenge);
    let checked = check_sign_in(rp(), &challenge, &row, sent.assertion(), Some(b"acct_x")).unwrap();
    assert_eq!(
        checked.sign_count, 1,
        "behind the stored 7, for the store to refuse"
    );
}
