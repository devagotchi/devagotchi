use sqlx::Row;

use devagotchi_contracts::{BridgeError, BridgeResult};

use crate::engine::store::{testing::*, *};

#[test]
fn a_configured_url_is_postgres_and_never_carries_a_password() {
    for good in [
        "postgres://hub@db.internal:5432/devagotchi".to_string(),
        "postgresql://hub@10.40.0.30/devagotchi?sslmode=require".to_string(),
        "postgres:///devagotchi?host=/run/postgresql".to_string(),
    ] {
        assert_eq!(check_configured_url(&good), Ok(()), "{good}");
    }
    for bad in [
        "postgres://hub:hunter2@db.internal/devagotchi",
        "postgresql://hub:x@10.40.0.30/devagotchi",
        "sqlite:relative/accounts.sqlite3",
        "sqlite:/var/lib/devagotchi/accounts.sqlite3",
        "mysql://hub@db/devagotchi",
        "",
    ] {
        let refused = check_configured_url(bad).unwrap_err();
        assert!(!refused.contains("hunter2"), "{refused}");
    }
}

#[test]
fn without_a_url_there_is_no_store_and_the_configs_is_used_as_written() {
    if std::env::var(STORAGE_URL_ENV).is_ok() {
        return; // the environment names the store; nothing else is consulted
    }
    assert_eq!(url_for(None), None);
    assert_eq!(
        url_for(Some("postgres://hub@db/devagotchi")).as_deref(),
        Some("postgres://hub@db/devagotchi")
    );
}

#[tokio::test]
async fn a_store_never_prints_its_url() {
    for test in stores().await {
        let shown = format!("{:?}", test.store);
        assert!(!shown.contains("://"), "{shown}");
    }
}

#[tokio::test]
async fn writers_racing_on_one_row_each_count_once() {
    // Read, add one, write back: eight at once. Postgres runs them side by side, refuses the
    // ones that collided, and they run again: the count is eight.
    for test in stores().await {
        let store = test.store.clone();
        sqlx::raw_sql(
            "CREATE TABLE counter (id BIGINT PRIMARY KEY, n BIGINT NOT NULL);
             INSERT INTO counter (id, n) VALUES (1, 0);",
        )
        .execute(store.admin())
        .await
        .unwrap();
        let mut tasks = Vec::new();
        for _ in 0..8 {
            let store = store.clone();
            tasks.push(tokio::spawn(async move {
                transaction!(&store, |connection| {
                    let n: i64 = sqlx::query_scalar("SELECT n FROM counter WHERE id = 1")
                        .fetch_one(&mut *connection)
                        .await?;
                    tokio::task::yield_now().await;
                    sqlx::query("UPDATE counter SET n = $1 WHERE id = 1")
                        .bind(n + 1)
                        .execute(&mut *connection)
                        .await?;
                    Ok(())
                })
            }));
        }
        for task in tasks {
            task.await.unwrap().unwrap();
        }
        let n: i64 = sqlx::query_scalar("SELECT n FROM counter WHERE id = 1")
            .fetch_one(store.pool())
            .await
            .unwrap();
        assert_eq!(n, 8);
    }
}

#[tokio::test]
async fn a_refusal_rolls_back_what_the_transaction_did() {
    for test in stores().await {
        let store = test.store;
        sqlx::raw_sql("CREATE TABLE notes (body TEXT NOT NULL)")
            .execute(store.admin())
            .await
            .unwrap();
        let refused: BridgeResult<()> = transaction!(&store, |connection| {
            sqlx::query("INSERT INTO notes (body) VALUES ('written')")
                .execute(&mut *connection)
                .await?;
            Err(BridgeError::new("refused", "not this one").into())
        });
        assert_eq!(refused.unwrap_err().code, "refused");
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notes")
            .fetch_one(store.pool())
            .await
            .unwrap();
        assert_eq!(count, 0);
    }
}

#[test]
fn schema_names_need_no_quoting_and_are_never_postgress_own() {
    for good in ["devagotchi_hub", "hub", "t_0123"] {
        assert!(valid_schema(good), "{good}");
    }
    for bad in [
        "",
        "Hub",
        "pg_catalog",
        "9lives",
        "hub; drop table accounts",
        "hub\"",
        &"a".repeat(64),
    ] {
        assert!(!valid_schema(bad), "{bad:?}");
    }
}

#[tokio::test]
async fn on_postgres_the_hubs_tables_live_in_their_own_schema() {
    // A database something else also uses (a Supabase project): the hub's tables go in the
    // `devagotchi` schema under their prefixed names, its migration record in the schema
    // configured (made if missing); `public` stays as it was.
    let url = or_skip!(empty_postgres());
    let store = crate::engine::store::open_in(&url, Some("devagotchi_hub"))
        .await
        .unwrap();
    let mut placed = std::collections::BTreeMap::<String, Vec<String>>::new();
    let rows = sqlx::query(
        "SELECT table_schema::text, table_name::text FROM information_schema.tables
         WHERE table_schema IN ('public', 'devagotchi_hub', 'devagotchi') ORDER BY 1, 2",
    )
    .fetch_all(store.admin())
    .await
    .unwrap();
    for row in rows {
        placed
            .entry(row.get::<String, _>(0))
            .or_default()
            .push(row.get::<String, _>(1));
    }
    assert!(!placed.contains_key("public"), "{placed:?}");
    // The two version histories: the hub's and AgenticFF's.
    assert_eq!(
        placed["devagotchi_hub"],
        [
            "_agenthub_migrations",
            "_sqlx_migrations",
            "_store_migrations"
        ],
        "{placed:?}"
    );
    let hub = &placed["devagotchi"];
    for table in [
        "auth_accounts",
        "auth_passkeys",
        "auth_sessions",
        "auth_identities",
        "oauth_tokens",
        "tenancy_tenants",
        "tenancy_events",
        "hub_secrets",
    ] {
        assert!(hub.iter().any(|t| t == table), "{table} in {hub:?}");
    }
    // Opened again, as a second hub instance would: the schema and its tables are found.
    let again = crate::engine::store::open_in(&url, Some("devagotchi_hub"))
        .await
        .unwrap();
    let accounts = crate::identity::accounts::Accounts::open(again)
        .await
        .unwrap();
    accounts
        .create("acct_aaaaaaaaaaaaaaaaaaaaaaaaaa", "Jesse", true)
        .await
        .unwrap();
    assert!(accounts.owner().await.unwrap().is_some());
    // A name that is not a plain schema name is refused before anything runs.
    assert_eq!(
        crate::engine::store::open_in(&url, Some("hub; drop schema public"))
            .await
            .unwrap_err()
            .code,
        "account_store"
    );
}

#[tokio::test]
async fn a_store_a_newer_hub_migrated_still_opens() {
    // The rollback case: a newer image applied a migration this build does not have, and
    // was then taken back out. Migrations only add, so this build runs on that schema.
    for store in testing::stores().await {
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(9_999_i64)
        .bind("a newer hub's")
        .bind(true)
        .bind(vec![0_u8; 48])
        .bind(0_i64)
        .execute(store.store.admin())
        .await
        .unwrap();
        crate::engine::store::open(&store.url)
            .await
            .expect("an older hub opens a newer store");
    }
}

/// Each domain's table prefixes: `naming.table-prefix`'s `[check.prefixes]`
/// (`.ai/rules/naming/table-prefix/rule.toml`), the one list of them (layout rule 8).
fn domain_prefixes() -> Vec<(String, Vec<String>)> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.ai/rules/naming/table-prefix/rule.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let rule: toml::Table = text
        .parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let prefixes = rule
        .get("check")
        .and_then(|check| check.get("prefixes"))
        .and_then(toml::Value::as_table)
        .unwrap_or_else(|| panic!("{} has no [check.prefixes]", path.display()));
    prefixes
        .iter()
        .map(|(domain, list)| {
            let list = list
                .as_array()
                .unwrap_or_else(|| panic!("check.prefixes.{domain} is not a list"))
                .iter()
                .map(|p| p.as_str().expect("a prefix is a string").to_owned())
                .collect();
            (domain.clone(), list)
        })
        .collect()
}

#[tokio::test]
async fn every_table_in_the_hub_schema_carries_its_domain_prefix() {
    // The hub's tables and AgenticFF's, as a hub's database holds them.
    let test = or_skip!(postgres());
    let mut connection = test.store.read().await.unwrap();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables
         WHERE table_schema = 'devagotchi' AND table_name NOT LIKE '\\_sqlx%'
         ORDER BY 1",
    )
    .fetch_all(&mut *connection)
    .await
    .unwrap();
    assert!(!tables.is_empty(), "the migrated store has no tables");
    let domain_prefixes = domain_prefixes();
    assert!(!domain_prefixes.is_empty(), "no prefixes in the rule");
    let prefixed = |name: &str| {
        domain_prefixes
            .iter()
            .any(|(_, prefixes)| prefixes.iter().any(|p| name.starts_with(p.as_str())))
    };
    let mut broken = Vec::new();
    for table in &tables {
        if !prefixed(table) {
            broken.push(format!(
                "{table}: no domain prefix; name it after its domain ({})",
                domain_prefixes
                    .iter()
                    .map(|(domain, p)| format!("{domain}: {}", p.join(" ")))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
    }
    assert!(broken.is_empty(), "table names:\n  {}", broken.join("\n  "));
}

#[tokio::test]
async fn the_hubs_database_keeps_vectors_and_finds_the_nearest_as_the_hubs_own_role() {
    // pgvector (migration 0078, and the store at each start): a vector column, rows in it, an
    // index on it, and the nearest rows by distance (`<->`), all as the hub's working role.
    let test = or_skip!(postgres());
    assert!(
        test.store.has_extension("vector"),
        "this test Postgres has no pgvector: run pgvector/pgvector:pg<major>-bookworm, or tests/throwaway_postgres.sh ({:?})",
        test.store.extensions()
    );
    let mut connection = test.store.pool().acquire().await.unwrap();
    let who: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&mut *connection)
        .await
        .unwrap();
    assert_eq!(who, "devagotchi_hub");
    sqlx::raw_sql(
        "CREATE TEMP TABLE store_vector_probe (id INT PRIMARY KEY, embedding vector(3) NOT NULL);
         INSERT INTO store_vector_probe VALUES (1, '[1,0,0]'), (2, '[0,1,0]'), (3, '[0.9,0.1,0]');
         CREATE INDEX ON store_vector_probe USING hnsw (embedding vector_l2_ops);",
    )
    .execute(&mut *connection)
    .await
    .unwrap();
    let nearest: Vec<i32> = sqlx::query_scalar(
        "SELECT id FROM store_vector_probe ORDER BY embedding <-> $1::vector LIMIT 2",
    )
    .bind("[1,0.05,0]")
    .fetch_all(&mut *connection)
    .await
    .unwrap();
    assert_eq!(nearest, [1, 3]);
    let distance: f64 = sqlx::query_scalar(
        "SELECT (embedding <-> '[1,0,0]')::float8 FROM store_vector_probe WHERE id = 2",
    )
    .fetch_one(&mut *connection)
    .await
    .unwrap();
    assert!(
        (distance - std::f64::consts::SQRT_2).abs() < 1e-6,
        "{distance}"
    );
}

#[test]
fn every_hub_migration_is_embedded_with_the_repositorys_line_endings() {
    devagotchi_store::testing::assert_line_endings(&MIGRATIONS);
}
