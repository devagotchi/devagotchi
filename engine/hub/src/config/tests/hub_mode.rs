//! `auth.mode hub` (D25, §14): the hub signs people in with its own accounts and passkeys,
//! with Nomen ("Sign in with Shippin") an optional extra.

use super::*;

#[cfg(unix)]
const KEY: &str = "/var/lib/devagotchi-hub/hub-key.json";
#[cfg(windows)]
const KEY: &str = r"D:\devagotchi-hub\hub-key.json";

fn hub() -> serde_json::Value {
    serde_json::json!({
        "listen": "127.0.0.1:8787",
        "public_url": "https://app.devagotchi.com",
        "auth": { "mode": "hub" },
        "brokers": [ { "name": "wi1", "link": true } ],
        "grants": []
    })
}

fn parse(value: &serde_json::Value) -> BridgeResult<HubConfig> {
    HubConfig::parse(&value.to_string())
}

fn refused(value: &serde_json::Value) -> String {
    let error = parse(value).expect_err("refused");
    assert_eq!(error.code, "invalid_config");
    error.message
}

#[test]
fn a_hub_needs_no_identity_provider_and_no_owner_in_its_config() {
    let config = parse(&hub()).unwrap();
    assert!(config.has_accounts());
    assert!(config.auth.nomen().is_none());
    assert_eq!(config.owner_id(), None);
    assert_eq!(config.rp_id().as_deref(), Some("app.devagotchi.com"));

    // Pages are part of hub mode: no `web` section is needed, and the Nomen web app's
    // section is refused until "Sign in with Shippin" (32e) uses it.
    let mut web = hub();
    web["web"] = serde_json::json!({ "client_id": "devagotchi-web" });
    assert!(refused(&web).contains("web"));

    let mut extra = hub();
    extra["auth"]["issuer"] = serde_json::json!("https://id.shippin.cloud");
    refused(&extra);
}

#[test]
fn passkeys_need_a_secure_origin_and_belong_to_the_hub_or_a_parent_domain() {
    let mut parent = hub();
    parent["auth"]["rp_id"] = serde_json::json!("devagotchi.com");
    assert_eq!(
        parse(&parent).unwrap().rp_id().as_deref(),
        Some("devagotchi.com")
    );
    for wrong in [
        "example.com",
        "evil-devagotchi.com",
        "com",
        "DEVAGOTCHI.COM",
        "devagotchi.com.",
        "",
    ] {
        let mut config = hub();
        config["auth"]["rp_id"] = serde_json::json!(wrong);
        refused(&config);
    }

    let mut plain = hub();
    plain["public_url"] = serde_json::json!("http://hub.example");
    refused(&plain);
    plain["public_url"] = serde_json::json!("http://localhost:8787");
    assert_eq!(
        parse(&plain).unwrap().rp_id().as_deref(),
        Some("localhost"),
        "plain http only on loopback, for tests"
    );
}

#[test]
fn nomen_is_an_optional_block_checked_like_nomen_mode() {
    let mut with_nomen = hub();
    with_nomen["auth"]["nomen"] = serde_json::json!({
        "issuer": "https://id.shippin.cloud",
        "audiences": ["300000000000000500"],
        "clients": ["300000000000000600"],
        "key_file": KEY,
    });
    let config = parse(&with_nomen).unwrap();
    let nomen = config.auth.nomen().expect("the nomen block");
    assert_eq!(nomen.issuer, "https://id.shippin.cloud");
    assert_eq!(nomen.audiences, ["300000000000000500"]);
    assert_eq!(nomen.key_file, KEY);

    for (field, value) in [
        ("issuer", serde_json::json!("http://id.shippin.cloud")),
        ("audiences", serde_json::json!([])),
        ("clients", serde_json::json!([" "])),
        ("key_file", serde_json::json!("hub-key.json")),
        ("secret", serde_json::json!("x")),
    ] {
        let mut config = with_nomen.clone();
        config["auth"]["nomen"][field] = value;
        refused(&config);
    }
}

#[test]
fn a_configured_owner_keeps_its_id_and_is_the_only_owner_the_hub_learns() {
    // An existing hub's owner keeps the subject every board, machine and audit row is keyed by.
    let mut owned_hub = hub();
    owned_hub["owner"] = serde_json::json!("395290028818825218");
    let config = parse(&owned_hub).unwrap();
    assert_eq!(config.owner_id(), Some("395290028818825218"));
    assert!(config.learn_owner("395290028818825218").is_ok());
    assert!(
        config
            .learn_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa")
            .is_err()
    );
    assert!(!config.is_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa"));

    let mut email = hub();
    email["owner"] = serde_json::json!("jessay@gmail.com");
    refused(&email);
    let mut path = hub();
    path["owner"] = serde_json::json!("../etc");
    refused(&path);
}

#[test]
fn an_owner_learned_from_the_accounts_store_reaches_everything_at_once() {
    let mut config = hub();
    config["boards"] = serde_json::json!([]);
    let config = parse(&config).unwrap();
    let shared = config.clone();
    assert!(!config.is_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa"));
    config
        .learn_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa")
        .unwrap();
    // Every holder of the config sees the owner the moment it is learned.
    assert!(shared.is_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa"));
    assert!(shared.is_human("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa"));
    assert_eq!(
        shared.brokers_for("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa").len(),
        1
    );
    assert_eq!(
        shared.people_for_board("anything"),
        ["acct_aaaaaaaaaaaaaaaaaaaaaaaaaa"]
    );
    // Once learned, never another.
    assert!(
        config
            .learn_owner("acct_bbbbbbbbbbbbbbbbbbbbbbbbbb")
            .is_err()
    );
    assert!(
        config
            .learn_owner("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa")
            .is_ok()
    );
}

#[test]
fn other_modes_have_no_accounts_of_their_own() {
    let mut dev = hub();
    dev["public_url"] = serde_json::json!("http://127.0.0.1:8787");
    #[cfg(unix)]
    let tokens = "/tmp/tokens.json";
    #[cfg(windows)]
    let tokens = r"D:\tmp\tokens.json";
    dev["auth"] = serde_json::json!({ "mode": "dev", "tokens_file": tokens });
    let config = parse(&dev).unwrap();
    assert!(!config.has_accounts());
    assert_eq!(config.rp_id(), None);
}

#[test]
fn a_hub_without_nomen_takes_no_other_issuers_tokens() {
    // Their `sub` would be compared with the hub's own account ids.
    let mut trusting = hub();
    trusting["trusted_issuers"] =
        serde_json::json!([{ "issuer": "https://x.example", "audiences": ["a"] }]);
    assert!(refused(&trusting).contains("trusted_issuers"));
}

#[test]
fn the_claim_code_lives_as_long_as_the_config_says() {
    assert_eq!(parse(&hub()).unwrap().token_config().claim_secs, 24 * 3600);
    let mut config = hub();
    config["auth"]["tokens"] = serde_json::json!({ "claim_secs": 900 });
    let tokens = parse(&config).unwrap().token_config();
    assert_eq!((tokens.claim_secs, tokens.access_secs), (900, 15 * 60));
    for bad in [0, 59, 7 * 24 * 3600 + 1] {
        config["auth"]["tokens"] = serde_json::json!({ "claim_secs": bad });
        assert!(refused(&config).contains("claim_secs"), "{bad}");
    }
}

/// `auth.mode hub` and `auth.mode devagotchi` (PR #79) are two account systems side by
/// side: each parses with its own fields, and neither takes the other's.
#[test]
fn hub_mode_keeps_its_own_fields_and_refuses_others() {
    let mut config = hub();
    config["auth"] = serde_json::json!({
        "mode": "hub",
        "rp_id": "devagotchi.com",
        "tokens": { "access_secs": 600 }
    });
    let parsed = parse(&config).unwrap();
    assert!(parsed.has_accounts());
    assert_eq!(parsed.token_config().access_secs, 600);

    for (mode, field, value) in [
        ("hub", "upstream", serde_json::json!([])),
        ("hub", "provisional", serde_json::json!({ "ttl_days": 14 })),
        (
            "hub",
            "legacy",
            serde_json::json!({ "issuer": "https://id.shippin.cloud" }),
        ),
        ("hub", "local", serde_json::json!({ "magic_link": true })),
    ] {
        config["auth"] = serde_json::json!({ "mode": mode, field: value });
        let message = refused(&config);
        assert!(message.contains(field), "{mode} {field}: {message}");
    }
    config["auth"] = serde_json::json!({ "mode": "accounts" });
    refused(&config);
}

#[test]
fn a_hosted_hub_and_its_operators_come_from_the_config_or_the_environment() {
    // The default is today's one-owner hub, claimable while it names nobody.
    let single = parse(&hub()).unwrap();
    assert!(!single.multi_tenant() && single.claim_allowed());

    let mut hosted = hub();
    hosted["tenancy"] = serde_json::json!({ "mode": "multi", "unsecured": { "machines": 1 } });
    hosted["operators"] = serde_json::json!(["email:ops@example.com"]);
    let config = parse(&hosted).unwrap();
    // Operators named at deploy leave the claim open: an email operator counts only once
    // verified, which a fresh server cannot do yet.
    assert!(config.multi_tenant() && config.claim_allowed());
    // A hosted hub nobody is set to run is claimed in the browser; its owner runs it.
    let mut unrun = hub();
    unrun["tenancy"] = serde_json::json!({ "mode": "multi" });
    assert!(parse(&unrun).unwrap().claim_allowed());
    assert_eq!(config.tenancy.unsecured.machines, 1);

    // The environment sets both over the file, as a deploy does from .env and the secrets.
    let env = |name: &str| match name {
        TENANCY_ENV => Some("multi".to_string()),
        OPERATORS_ENV => Some(" github:42 , email:jesse@example.com ,".to_string()),
        _ => None,
    };
    let config = HubConfig::parse_with(&hub().to_string(), env).unwrap();
    assert!(config.multi_tenant());
    assert_eq!(config.operators, ["github:42", "email:jesse@example.com"]);
    let wrong = HubConfig::parse_with(&hub().to_string(), |name| {
        (name == TENANCY_ENV).then(|| "many".to_string())
    })
    .unwrap_err();
    assert!(
        wrong.message.contains("single or multi"),
        "{}",
        wrong.message
    );

    // A one-owner hub with operators set at deploy is still claimed with its setup code.
    let mut operated = hub();
    operated["operators"] = serde_json::json!(["nomen:395290028818825218"]);
    assert!(parse(&operated).unwrap().claim_allowed());

    // A hosted hub needs the hub's own accounts, has no configured owner, and takes only
    // operator entries it can match.
    let mut nomen = hosted.clone();
    nomen["auth"] = serde_json::json!({
        "mode": "nomen", "issuer": "https://id.shippin.cloud", "audiences": ["p"],
        "clients": ["c"], "key_file": KEY
    });
    assert!(refused(&nomen).contains("auth.mode hub"));
    let mut owned = hosted.clone();
    owned["owner"] = "395290028818825218".into();
    assert!(refused(&owned).contains("leave owner out"));
    let mut odd = hosted.clone();
    odd["operators"] = serde_json::json!(["jesse"]);
    assert!(refused(&odd).contains("provider:subject"));
    let mut proxies = hosted;
    proxies["tenancy"]["trusted_proxies"] = serde_json::json!(["not-an-address"]);
    assert!(refused(&proxies).contains("trusted_proxies"));
}

#[test]
fn sign_in_providers_take_their_secrets_from_the_environment_or_a_file() {
    let env = |name: &str| match name {
        "GOOGLE_ID" => Some("1.apps.googleusercontent.com".to_string()),
        "GOOGLE_SECRET" | "GITHUB_SECRET" | "SMTP_PASSWORD" => Some("S3CRET-VALUE".to_string()),
        "SMTP_URL" => Some("smtps://sign-in@smtp.example.com".to_string()),
        _ => None,
    };
    let with = |providers: serde_json::Value, email: Option<serde_json::Value>| {
        let mut config = hub();
        config["auth"]["providers"] = providers;
        if let Some(email) = email {
            config["auth"]["email"] = email;
        }
        HubConfig::parse_with(&config.to_string(), env)
    };
    let good = with(
        serde_json::json!([
            { "kind": "google", "client_id_env": "GOOGLE_ID", "client_secret_env": "GOOGLE_SECRET" },
            { "kind": "github", "client_id": "Iv1.abc", "client_secret_env": "GITHUB_SECRET" },
            { "kind": "oidc", "name": "nomen", "label": "Shippin", "issuer": "https://id.shippin.cloud", "client_id": "n" }
        ]),
        Some(serde_json::json!({ "smtp_url_env": "SMTP_URL", "password_env": "SMTP_PASSWORD", "from": "Devagotchi <sign-in@devagotchi.com>" })),
    )
    .unwrap();
    let (providers, email) = good.sign_ins();
    assert_eq!(
        providers.iter().map(|p| p.name()).collect::<Vec<_>>(),
        ["google", "github", "nomen"]
    );
    assert_eq!(providers[2].label(), "Shippin");
    assert!(email.is_some());
    for (providers, email, why) in [
        (
            serde_json::json!([{ "kind": "google", "client_id_env": "MISSING", "client_secret_env": "GOOGLE_SECRET" }]),
            None,
            "MISSING is not set",
        ),
        (
            serde_json::json!([{ "kind": "github", "client_id": "x" }]),
            None,
            "client_secret_env",
        ),
        (
            serde_json::json!([{ "kind": "oidc", "issuer": "https://id.example.com", "client_id": "x" }]),
            None,
            "needs a name",
        ),
        (
            serde_json::json!([{ "kind": "oidc", "name": "x", "issuer": "http://id.example.com", "client_id": "x" }]),
            None,
            "https",
        ),
        (
            serde_json::json!([{ "kind": "github", "client_id": "a", "client_secret_env": "GITHUB_SECRET" }, { "kind": "github", "client_id": "b", "client_secret_env": "GITHUB_SECRET" }]),
            None,
            "twice",
        ),
        (
            serde_json::json!([]),
            Some(
                serde_json::json!({ "smtp_url": "smtp://mail.example.com?tls=none", "from": "a@b.co" }),
            ),
            "loopback",
        ),
        (
            serde_json::json!([]),
            Some(
                serde_json::json!({ "smtp_url": "smtps://u:pw@mail.example.com", "from": "a@b.co" }),
            ),
            "password",
        ),
    ] {
        let refused = with(providers, email).unwrap_err();
        assert!(refused.message.contains(why), "{why}: {}", refused.message);
        assert!(!refused.message.contains("S3CRET-VALUE"));
    }
}

fn with_hosts() -> serde_json::Value {
    let mut config = hub();
    config["hosts"] = serde_json::json!({
        "site": "devagotchi.com",
        "auth": "auth.devagotchi.com",
        "mcp": "mcp.devagotchi.com",
        "api": "api.devagotchi.com"
    });
    config
}

#[test]
fn the_product_on_hosts_of_its_own_has_one_passkey_domain_and_an_address_for_each_part() {
    let config = parse(&with_hosts()).unwrap();
    // One relying party for every host, so a passkey made on sign-in works on the app.
    assert_eq!(config.rp_id().as_deref(), Some("devagotchi.com"));
    assert_eq!(config.site_url(), "https://devagotchi.com");
    assert_eq!(config.auth_url(), "https://auth.devagotchi.com");
    assert_eq!(config.mcp_endpoint(), "https://mcp.devagotchi.com/mcp");
    // What Google's and GitHub's consoles are given: on sign-in's host.
    assert_eq!(
        config.provider_callback("github"),
        "https://auth.devagotchi.com/auth/provider/github/callback"
    );
    assert_eq!(config.api_url(), "https://api.devagotchi.com");
    // Without hosts, every part is at the hub's address.
    let single = parse(&hub()).unwrap();
    assert_eq!(single.auth_url(), "https://app.devagotchi.com");
    assert_eq!(single.mcp_endpoint(), "https://app.devagotchi.com/mcp");
    assert_eq!(
        single.provider_callback("google"),
        "https://app.devagotchi.com/auth/provider/google/callback"
    );
    assert_eq!(single.site_url(), "https://app.devagotchi.com");

    // The development loop: names under .localhost over plain http, its port on every host.
    let mut local = with_hosts();
    local["public_url"] = serde_json::json!("http://app.devagotchi.localhost:5173");
    local["hosts"] = serde_json::json!({
        "site": "devagotchi.localhost",
        "auth": "auth.devagotchi.localhost",
        "mcp": "mcp.devagotchi.localhost",
        "api": "api.devagotchi.localhost"
    });
    let local = parse(&local).unwrap();
    assert_eq!(local.auth_url(), "http://auth.devagotchi.localhost:5173");
    assert_eq!(local.rp_id().as_deref(), Some("devagotchi.localhost"));
}

#[test]
fn hosts_are_plain_names_of_any_ending_named_once_with_the_hubs_own_accounts() {
    for (field, value, why) in [
        ("mcp", "app.devagotchi.com", "named twice"),
        ("api", "auth.devagotchi.com", "named twice"),
        ("auth", "https://auth.devagotchi.com", "lowercase host name"),
        ("mcp", "mcp.devagotchi.com:8443", "lowercase host name"),
        ("api", "API.devagotchi.com", "lowercase host name"),
        ("site", "localhost", "lowercase host name"),
    ] {
        let mut config = with_hosts();
        config["hosts"][field] = serde_json::json!(value);
        let message = refused(&config);
        assert!(message.contains(why), "{field}={value}: {message}");
    }
    // Any name, any ending (ADR 0011): a part on another domain, and the app outside the site's.
    let mut elsewhere = with_hosts();
    elsewhere["hosts"]["auth"] = serde_json::json!("auth.whatever-it-becomes.sh");
    assert_eq!(
        parse(&elsewhere).unwrap().hosts.unwrap().auth,
        "auth.whatever-it-becomes.sh"
    );
    let mut outside = with_hosts();
    outside["public_url"] = serde_json::json!("https://hub.example.com");
    parse(&outside).unwrap();
    // A passkey domain other than the site's would bind passkeys to one host.
    let mut rp = with_hosts();
    rp["auth"]["rp_id"] = serde_json::json!("app.devagotchi.com");
    assert!(refused(&rp).contains("leave rp_id out"));
    let mut unknown = with_hosts();
    unknown["hosts"]["status"] = serde_json::json!("status.devagotchi.com");
    refused(&unknown);
}

#[test]
fn a_deploy_sets_the_hosts_from_its_environment() {
    let hosts = r#"{"site":"devagotchi.com","auth":"auth.devagotchi.com","mcp":"mcp.devagotchi.com","api":"api.devagotchi.com"}"#;
    let config = HubConfig::parse_with(&hub().to_string(), |name| {
        (name == "DEVAGOTCHI_HUB_HOSTS").then(|| hosts.to_string())
    })
    .unwrap();
    assert_eq!(config.auth_url(), "https://auth.devagotchi.com");
    // `null` clears what the file names.
    let config = HubConfig::parse_with(&with_hosts().to_string(), |name| {
        (name == "DEVAGOTCHI_HUB_HOSTS").then(|| "null".to_string())
    })
    .unwrap();
    assert!(config.hosts.is_none());
    let bad = HubConfig::parse_with(&hub().to_string(), |name| {
        (name == "DEVAGOTCHI_HUB_HOSTS").then(|| "{".to_string())
    })
    .expect_err("refused");
    assert!(
        bad.message.contains("DEVAGOTCHI_HUB_HOSTS"),
        "{}",
        bad.message
    );
}
