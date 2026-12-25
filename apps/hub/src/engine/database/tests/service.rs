//! The database's answers from what was read: pgvector there or why not, and what that turns off;
//! each migration history named for whose changes it records; and each sealed secret listed by
//! the name its domain seals it under, never by its value.

use std::collections::BTreeMap;

use crate::engine::database::model::{Installed, NEEDS_VECTOR};
use crate::engine::database::service::{
    NEXT_START, histories, sealed_clickhouse, sealed_connection, sealed_provider, sealed_sign_in,
    sealed_sink, sealed_vaultix, wanted,
};
use crate::engine::store::extensions::{Applied, Extension, Missing, VECTOR};

fn found(missing: Option<Missing>, message: Option<&str>) -> Extension {
    Extension {
        name: VECTOR,
        version: missing.is_none().then(|| "1.0.0".to_string()),
        schema: Some("public".into()),
        missing,
        message: message.map(str::to_string),
    }
}

fn installed(version: &str) -> Vec<Installed> {
    vec![
        Installed {
            name: "plpgsql".into(),
            version: "1.0".into(),
            schema: "pg_catalog".into(),
        },
        Installed {
            name: VECTOR.into(),
            version: version.into(),
            schema: "public".into(),
        },
    ]
}

#[test]
fn pgvector_there_is_named_with_its_version_and_says_what_needs_it() {
    let there = wanted(&found(None, None), &installed("1.0.0"), true);
    assert_eq!(there.name, "vector");
    assert_eq!(there.version.as_deref(), Some("1.0.0"));
    assert_eq!(there.missing, None);
    assert_eq!(there.needed_by, NEEDS_VECTOR);
}

#[test]
fn pgvector_missing_says_why_from_the_catalog_now_and_the_servers_words_at_start() {
    // The server does not carry it, whatever the store found at start.
    let none = wanted(&found(Some(Missing::NotOffered), None), &[], false);
    assert_eq!(none.missing.as_deref(), Some("not_offered"));
    assert_eq!(none.version, None);
    assert_eq!(none.needed_by, NEEDS_VECTOR);
    // Carried, and the role the hub migrates as could not add it: the server's own words.
    let refused = wanted(
        &found(
            Some(Missing::NotPermitted),
            Some("permission denied to create extension \"vector\""),
        ),
        &[],
        true,
    );
    assert_eq!(refused.missing.as_deref(), Some("not_permitted"));
    assert_eq!(
        refused.message.as_deref(),
        Some("permission denied to create extension \"vector\"")
    );
    // Carried now and not when the hub started: added at its next start.
    let later = wanted(&found(Some(Missing::NotOffered), None), &[], true);
    assert_eq!(later.missing.as_deref(), Some(NEXT_START));
    // Held by the database, and this server cannot load it.
    let lost = wanted(&found(None, None), &installed("1.0.0"), false);
    assert_eq!(lost.missing.as_deref(), Some("not_loadable"));
    assert_eq!(lost.version, None);
}

#[test]
fn each_history_is_named_for_whose_changes_it_records() {
    let applied = |history: &str| Applied {
        history: history.to_string(),
        applied: 3,
        newest: Some(3),
        description: Some("three".into()),
        known: Some(3),
    };
    let named = histories(&[
        applied(crate::engine::store::MIGRATIONS.table_name.as_ref()),
        applied(
            devagotchi_agenticff::migrations::MIGRATIONS
                .table_name
                .as_ref(),
        ),
        applied("_cloud_migrations"),
        applied(crate::engine::store::receipts::HISTORY),
    ]);
    let kinds: Vec<&str> = named.iter().map(|history| history.kind.as_str()).collect();
    assert_eq!(kinds, ["hub", "boards", "edition", "store"]);
    assert_eq!(named[0].table, "_sqlx_migrations");
    assert_eq!(
        (named[0].applied, named[0].newest, named[0].known),
        (3, Some(3), Some(3))
    );
}

#[test]
fn a_sealed_secret_is_listed_by_the_name_it_is_sealed_under_and_never_by_its_value() {
    let sealer = crate::identity::sealed::Sealer::ephemeral();
    let secret = "s3cret-never-shown";
    let sign_in = crate::identity::accounts::sign_in_settings::StoredSignIn {
        name: "google".into(),
        kind: "google".into(),
        label: String::new(),
        issuer: String::new(),
        client_id: "client".into(),
        sealed_secret: sealer.seal("google", secret),
        enabled: true,
        updated_at: 1_700_000_000,
        updated_by: "github:42".into(),
    };
    let clickhouse = crate::ops::analytics_settings::StoredClickHouse {
        url: "https://clickhouse.example.com:8443".into(),
        database: "devagotchi".into(),
        user: "devagotchi".into(),
        sealed_password: sealer.seal(crate::ops::warehouse::SEALED_AS, secret),
        enabled: true,
        updated_at: 1_700_000_100,
        updated_by: "github:42".into(),
    };
    let sink = crate::clients::notify::signal_sinks::StoredSink {
        name: "ops".into(),
        url: "https://signals.example.com".into(),
        sealed_token: sealer.seal("signals.ops.token", secret),
        sealed_secret: String::new(),
        fields: "metadata".into(),
        sources: Vec::new(),
        enabled: true,
    };
    let vaultix = crate::ops::settings::store::StoredVaultix {
        url: "https://vaultix.example.com".into(),
        client_id: "machine".into(),
        sealed_secret: sealer.seal(crate::connections::vaultix::model::SEALED_AS, secret),
        enabled: true,
    };
    let connection = crate::connections::store::StoredConnection {
        name: "resend".into(),
        service: "resend".into(),
        sealed_key: sealer.seal("connection:t-home:resend", secret),
        hint: "4f2a".into(),
        secret_ref: None,
        created_by: "github:42".into(),
        created_at: 1_700_000_200,
        updated_at: 1_700_000_300,
        last_used_at: None,
    };
    let from_vaultix = crate::connections::store::StoredConnection {
        name: "stripe".into(),
        sealed_key: String::new(),
        hint: String::new(),
        secret_ref: Some("vaultix://p/prod/stripe#key".into()),
        ..connection.clone()
    };
    let account = crate::ops::providers::model::ProviderAccountView {
        id: "prv-0123".into(),
        kind: devagotchi_providers::Kind::Email,
        provider: "postmark".into(),
        provider_name: "Postmark".into(),
        label: String::new(),
        settings: BTreeMap::new(),
        secrets: vec![crate::ops::providers::model::SecretHint {
            credential: "server_token".into(),
            hint: "…9a1c".into(),
        }],
        in_use: true,
        check: None,
        created_at: 1_700_000_400,
    };

    let mut all = Vec::new();
    all.extend(sealed_sign_in(&sign_in));
    all.extend(sealed_clickhouse(&clickhouse));
    all.extend(sealed_sink(&sink));
    all.extend(sealed_vaultix(&vaultix));
    all.extend(sealed_connection("t-home", &connection));
    all.extend(sealed_connection("t-home", &from_vaultix));
    all.extend(sealed_provider(&account));
    let names: Vec<&str> = all.iter().map(|sealed| sealed.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "google",
            "clickhouse",
            "signals.ops.token",
            "vaultix.client_secret",
            "connection:t-home:resend",
            "provider:prv-0123:server_token",
        ],
        "a sink with no secret and a connection Vaultix holds keep nothing here"
    );
    let shown = serde_json::to_string(&all).unwrap();
    assert!(!shown.contains(secret));
    for sealed_value in [
        &sign_in.sealed_secret,
        &clickhouse.sealed_password,
        &sink.sealed_token,
        &vaultix.sealed_secret,
        &connection.sealed_key,
    ] {
        assert!(!shown.contains(sealed_value.as_str()), "{shown}");
    }
    let resend = &all[4];
    assert_eq!(
        (
            resend.domain.as_str(),
            resend.what.as_str(),
            resend.table.as_str()
        ),
        ("connections", "connection_key", "connector_keys")
    );
    assert_eq!(resend.sealed_at, Some(1_700_000_300));
    assert_eq!(resend.hint.as_deref(), Some("4f2a"));
    let postmark = &all[5];
    assert_eq!(postmark.of, "Postmark (server_token)");
    assert_eq!(postmark.hint.as_deref(), Some("…9a1c"));
    assert_eq!(all[2].sealed_at, None, "a sink keeps no time");
}
