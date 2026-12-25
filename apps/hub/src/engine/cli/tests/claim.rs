//! `claim-link`: its accepted forms, and the claim it hands out while nobody owns the hub.

use super::*;

#[test]
fn claim_link_takes_a_state_dir_and_a_config() {
    let claim = |args: &[&str]| parse_args(args.iter().map(OsString::from));
    assert_eq!(
        claim(&["claim-link", "--state-dir", STATE, "--config", CONFIG]).unwrap(),
        Command::ClaimLink {
            state: STATE.into(),
            config: CONFIG.into(),
            new: false,
        }
    );
    assert_eq!(
        claim(&[
            "claim-link",
            "--new",
            "--state-dir",
            STATE,
            "--config",
            CONFIG
        ])
        .unwrap(),
        Command::ClaimLink {
            state: STATE.into(),
            config: CONFIG.into(),
            new: true,
        },
        "--new replaces the live link"
    );
    assert!(
        claim(&[
            "claim-link",
            "--new",
            "--new",
            "--state-dir",
            STATE,
            "--config",
            CONFIG
        ])
        .is_err()
    );
    assert!(claim(&["claim-link", "--state-dir", STATE]).is_err());
    assert!(claim(&["claim-link", "--state-dir", "s", "--config", CONFIG]).is_err());
    assert!(
        claim(&[
            "claim-link",
            "--state-dir",
            STATE,
            "--config",
            CONFIG,
            "--name",
            "x"
        ])
        .is_err()
    );
}

/// The installer's claim: the link `claim-link` prints claims the hub; asking again gives the
/// same live link, `--new` replaces it (POA&M 86); each code made is on the audit chain without
/// the code; a config that names its owner, or a hub without its own accounts, is refused.
#[test]
fn the_claim_link_command_hands_out_the_claim_while_nobody_has() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let Some(url) = runtime.block_on(store::testing::empty_postgres()) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let config = |auth: serde_json::Value, owner: Option<&str>| {
        let mut value = serde_json::json!({
            "listen": "127.0.0.1:1",
            "public_url": "http://127.0.0.1:8787",
            "auth": auth,
            "brokers": [],
            "grants": [],
            "storage": { "url": url }
        });
        if let Some(owner) = owner {
            value["owner"] = owner.into();
        }
        crate::engine::config::HubConfig::parse(&value.to_string()).unwrap()
    };
    let tokens = dir.path().join("tokens.json");
    std::fs::write(&tokens, "{}").unwrap();
    let dev = config(
        serde_json::json!({ "mode": "dev", "tokens_file": tokens }),
        None,
    );
    assert_eq!(
        identity::cli::claim_link(&state, &dev, false)
            .unwrap_err()
            .code,
        "invalid_cli"
    );
    let named = config(
        serde_json::json!({ "mode": "hub" }),
        Some("395290028818825218"),
    );
    assert_eq!(
        identity::cli::claim_link(&state, &named, false)
            .unwrap_err()
            .code,
        "invalid_cli"
    );

    let hub = config(serde_json::json!({ "mode": "hub" }), None);
    // The live link, the same each time it is asked for (and at each start); --new replaces it.
    // This hub's names list has no proven name and no address: its loopback address is used, and
    // said to be the configured one.
    let first = identity::cli::claim_link(&state, &hub, false)
        .unwrap()
        .unwrap();
    let again = identity::cli::claim_link(&state, &hub, false)
        .unwrap()
        .unwrap();
    assert_eq!(again.link, first.link, "the live link, not a new one");
    let second = identity::cli::claim_link(&state, &hub, true)
        .unwrap()
        .unwrap();
    assert_ne!(second.link, first.link, "--new replaces it");
    assert!(
        second.link.starts_with("http://127.0.0.1:8787/claim#"),
        "{}",
        second.link
    );
    assert!(second.proven, "loopback is this machine");
    assert!(second.expires_at > crate::engine::system::now_secs());
    assert!(
        second.expires_at <= crate::engine::system::now_secs() + 3600,
        "one hour"
    );
    let words = identity::cli::claim_words(&second, "then");
    assert!(
        words.contains("paste this link to the person")
            && words.contains("one hour")
            && words.contains("not a secret")
            && words.contains("claim-link --new"),
        "{words}"
    );
    let code = |link: &str| link.split_once('#').unwrap().1.to_string();
    let (refused, claimed, chain) = runtime.block_on(async {
        let store = store::open(&url).await.unwrap();
        let accounts = identity::accounts::Accounts::open(store.clone())
            .await
            .unwrap();
        let password = "correct horse battery staple";
        let refused = accounts
            .claim_builtin(&code(&first.link), password)
            .await
            .unwrap_err();
        let claimed = accounts
            .claim_builtin(&code(&second.link), password)
            .await
            .unwrap();
        let chain = Audit::new(store).verify().await.unwrap();
        (refused, claimed, chain)
    });
    assert_eq!(refused.code, "wrong_code", "the newer link replaced it");
    assert_eq!(claimed.name, identity::accounts::builtin::NAME);
    // Two codes made, the first and --new's; asking again for the live one made none.
    assert!(chain.ok && chain.entries == 2, "{chain:?}");
}
