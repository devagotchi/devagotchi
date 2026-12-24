//! The extensions the store's database keeps, and the database's own record of its schema, as
//! the store found them when it opened (POA&M 319, 211).
//!
//! - **pgvector** (`vector`): vectors, their distances and their indexes, for search by meaning
//!   over tickets, notes and lessons (ADR 0005). The hub's migration adds it where it can (hub
//!   migration 0078); [`ensure`] adds it at each start once the server offers it, so a database
//!   whose server gained pgvector after that migration ran (a stack moved to the pgvector image)
//!   has it too. Where it cannot be added (a server without it, a role that may not add it), the
//!   store opens all the same and says why: `/healthz` (`store.extensions`) and Cloud Admin ›
//!   Settings › Database show it, and what needs it is turned off with that reason.
//! - **The migrations' histories**: how far each history (the hub's, AgenticFF's, the store's,
//!   an edition's) has taken this database, read once after the store ran them.
//!
//! Both are asked on the login role's own connection, the one that migrates, before the pool
//! opens: adding an extension is that role's to do, never the hub's working role's.

use devagotchi_contracts::{BridgeError, BridgeResult, GateRefusal};
use serde::Serialize;
use sqlx::{AnyConnection, Executor, Row};

use crate::Migrator;

/// pgvector's name as Postgres knows it.
pub const VECTOR: &str = "vector";

/// The extensions the store's database keeps.
pub const WANTED: [&str; 1] = [VECTOR];

/// Why a wanted extension is not in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    /// This Postgres server does not carry it: an image or a managed service without it.
    NotOffered,
    /// The server carries it, and the role the hub migrates as may not add it (a superuser's
    /// step: pgvector is not a trusted extension).
    NotPermitted,
    /// The database holds it, and the server cannot load it: the server it runs on now does not
    /// carry it (an image without it).
    NotLoadable,
    /// The server refused to add it for another reason, in its own words (`message`).
    Refused,
}

impl Missing {
    /// Its stable code, as `/healthz` and the database screen name it.
    pub const fn code(self) -> &'static str {
        match self {
            Missing::NotOffered => "not_offered",
            Missing::NotPermitted => "not_permitted",
            Missing::NotLoadable => "not_loadable",
            Missing::Refused => "refused",
        }
    }
}

/// A wanted extension, as the store found it when it opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Extension {
    pub name: &'static str,
    /// Its version in this database, when it is there and the server can load it.
    pub version: Option<String>,
    /// The schema it was made in.
    pub schema: Option<String>,
    /// Why it is not there; `None` when it is.
    pub missing: Option<Missing>,
    /// What the server said when it refused to add it.
    pub message: Option<String>,
}

impl Extension {
    /// Whether it is there and can be used.
    pub fn present(&self) -> bool {
        self.missing.is_none()
    }
}

/// How far one migration history has taken the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Applied {
    /// The history's table (`_sqlx_migrations` is the hub's own).
    pub history: String,
    /// How many of its migrations the database holds.
    pub applied: i64,
    /// The newest one it holds, and its description.
    pub newest: Option<i64>,
    pub description: Option<String>,
    /// The newest this build carries: a database ahead of it was migrated by a newer build.
    pub known: Option<i64>,
}

impl crate::Store {
    /// For a feature that needs the extension `name`: nothing while the database has it; else
    /// refused `turned_off` (ADR 0027's refusal for what the service has turned off), saying
    /// what is missing and why, so the person is told what to do rather than shown a failure.
    pub fn needs(&self, name: &str) -> BridgeResult<()> {
        match self
            .extensions
            .iter()
            .find(|extension| extension.name == name)
        {
            Some(extension) => refusal(extension).map_or(Ok(()), Err),
            None => Err(BridgeError::new(
                GateRefusal::TurnedOff.code(),
                format!("This needs the database extension {name}, which this hub does not keep."),
            )),
        }
    }
}

/// What a feature that needs `extension` is told while it is missing, in the store's words.
fn refusal(extension: &Extension) -> Option<BridgeError> {
    let name = extension.name;
    let why = match extension.missing? {
        Missing::NotOffered => format!(
            "this database's Postgres server does not carry {name}; the server's operator moves it to an image that does (pgvector's)"
        ),
        Missing::NotPermitted => format!(
            "the role the hub signs in as may not add {name}; someone with the database's superuser can, with CREATE EXTENSION {name}, and the hub sees it at its next start"
        ),
        Missing::NotLoadable => format!(
            "the database holds {name}, and the Postgres server it runs on now cannot load it"
        ),
        Missing::Refused => format!(
            "the server would not add {name}: {}",
            extension.message.as_deref().unwrap_or("it gave no reason")
        ),
    };
    Some(BridgeError::new(
        GateRefusal::TurnedOff.code(),
        format!("This is turned off: {why}."),
    ))
}

/// Each wanted extension, added where the server offers it and it is missing.
pub(crate) async fn ensure(
    admin: &mut AnyConnection,
    wanted: &[&'static str],
) -> Result<Vec<Extension>, sqlx::Error> {
    let mut found = Vec::with_capacity(wanted.len());
    for &name in wanted {
        let mut extension = read(admin, name).await?;
        if extension.missing == Some(Missing::NotOffered) || extension.present() {
            found.push(extension);
            continue;
        }
        if extension.missing == Some(Missing::NotLoadable) {
            tracing::warn!(target: "store", extension = name, "the database holds {name}, and this Postgres server cannot load it");
            found.push(extension);
            continue;
        }
        // Offered and not made yet. A name the code wants (WANTED), a constant: nothing to inject.
        match admin
            .execute(sqlx::AssertSqlSafe(format!(
                "CREATE EXTENSION IF NOT EXISTS {name}"
            )))
            .await
        {
            Ok(_) => extension = read(admin, name).await?,
            Err(sqlx::Error::Database(refused)) => {
                extension.missing = Some(if refused.code().as_deref() == Some("42501") {
                    Missing::NotPermitted
                } else {
                    Missing::Refused
                });
                extension.message = Some(refused.message().to_string());
                tracing::warn!(target: "store", extension = name, "{name} could not be added: {}", refused.message());
            }
            Err(other) => return Err(other),
        }
        found.push(extension);
    }
    Ok(found)
}

/// `name` as the database holds it, or why it does not: offered by the server but not made yet
/// reads as [`Missing::Refused`] with no message, until [`ensure`] tries.
async fn read(admin: &mut AnyConnection, name: &'static str) -> Result<Extension, sqlx::Error> {
    let row = sqlx::query(
        "SELECT e.extversion, n.nspname::text AS schema,
                EXISTS (SELECT 1 FROM pg_available_extensions a WHERE a.name = $1) AS offered
         FROM (SELECT $1::text AS wanted) w
         LEFT JOIN pg_extension e ON e.extname = w.wanted
         LEFT JOIN pg_namespace n ON n.oid = e.extnamespace",
    )
    .bind(name)
    .fetch_one(&mut *admin)
    .await?;
    let version: Option<String> = row.try_get("extversion")?;
    let schema: Option<String> = row.try_get("schema")?;
    let offered: bool = row.try_get("offered")?;
    let missing = match (&version, offered) {
        (Some(_), true) => None,
        (Some(_), false) => Some(Missing::NotLoadable),
        (None, false) => Some(Missing::NotOffered),
        (None, true) => Some(Missing::Refused),
    };
    Ok(Extension {
        name,
        version: version.filter(|_| missing.is_none()),
        schema,
        missing,
        message: None,
    })
}

/// How far `migrator`'s history has taken the database, after the store ran it.
pub(crate) async fn applied(
    admin: &mut AnyConnection,
    migrator: &Migrator,
) -> Result<Applied, sqlx::Error> {
    let history = migrator.table_name.to_string();
    // A history table's name comes from the code (`migrate!`'s default or a crate's own): checked
    // all the same, as a schema's name is.
    if !history
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(sqlx::Error::Protocol(format!(
            "{history:?} is not a history table's name"
        )));
    }
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) AS applied, max(version) AS newest,
                (SELECT description FROM {history} WHERE success ORDER BY version DESC LIMIT 1) AS description
         FROM {history} WHERE success"
    )))
    .fetch_one(&mut *admin)
    .await?;
    Ok(Applied {
        history,
        applied: row.try_get("applied")?,
        newest: row.try_get("newest")?,
        description: row.try_get("description")?,
        known: migrator.iter().map(|migration| migration.version).max(),
    })
}

#[cfg(test)]
mod tests {
    use sqlx::Connection;

    use super::*;
    use crate::{Store, testing};

    /// Whether the test server carries pgvector: CI's (tests/throwaway_postgres.sh) and the local
    /// test container (pgvector/pgvector) do; a test that needs it says so, never skips.
    async fn carried(admin: &mut AnyConnection) {
        let offered: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_available_extensions WHERE name = 'vector')",
        )
        .fetch_one(&mut *admin)
        .await
        .unwrap();
        assert!(
            offered,
            "this test Postgres has no pgvector: run pgvector/pgvector:pg<major>-bookworm, or tests/throwaway_postgres.sh"
        );
    }

    #[test]
    fn a_feature_that_needs_a_missing_extension_is_turned_off_with_the_reason() {
        let missing = |why, message: Option<&str>| Extension {
            name: VECTOR,
            version: None,
            schema: None,
            missing: Some(why),
            message: message.map(str::to_string),
        };
        for (why, said) in [
            (Missing::NotOffered, "does not carry vector"),
            (Missing::NotPermitted, "CREATE EXTENSION vector"),
            (Missing::NotLoadable, "cannot load it"),
        ] {
            let refused = refusal(&missing(why, None)).unwrap();
            assert_eq!(refused.code, "turned_off");
            assert!(refused.message.contains(said), "{}", refused.message);
        }
        let refused = refusal(&missing(Missing::Refused, Some("out of shared memory"))).unwrap();
        assert!(
            refused.message.ends_with("out of shared memory."),
            "{}",
            refused.message
        );
        let there = Extension {
            version: Some("1.0.0".into()),
            missing: None,
            ..missing(Missing::Refused, None)
        };
        assert!(refusal(&there).is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_extension_the_server_does_not_carry_is_named_missing_and_nothing_fails() {
        let url = crate::or_skip!(testing::empty_postgres());
        let mut admin = AnyConnection::connect(&url).await.unwrap();
        let found = ensure(&mut admin, &["dvg_no_such_extension"])
            .await
            .unwrap();
        assert_eq!(found[0].missing, Some(Missing::NotOffered));
        assert_eq!(
            (found[0].version.as_deref(), found[0].message.as_deref()),
            (None, None)
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_role_that_may_not_add_pgvector_is_told_so_in_the_servers_words() {
        let url = crate::or_skip!(testing::empty_postgres());
        let mut admin = AnyConnection::connect(&url).await.unwrap();
        carried(&mut admin).await;
        let role = format!("dvg_plain_{}", hex::encode(crate::random::<6>()));
        admin
            .execute(sqlx::AssertSqlSafe(format!(
                "CREATE ROLE {role} LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE"
            )))
            .await
            .unwrap();
        let (scheme, rest) = url.split_once("://").unwrap();
        let (_, place) = rest.split_once('@').unwrap();
        let mut plain = AnyConnection::connect(&format!("{scheme}://{role}@{place}"))
            .await
            .unwrap();
        let found = ensure(&mut plain, &[VECTOR]).await.unwrap();
        let _ = plain.close().await;
        admin
            .execute(sqlx::AssertSqlSafe(format!("DROP ROLE {role}")))
            .await
            .unwrap();
        assert_eq!(found[0].missing, Some(Missing::NotPermitted), "{found:?}");
        assert!(
            found[0].message.as_deref().unwrap().contains("vector"),
            "{found:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn pgvector_dropped_after_the_store_opened_is_added_again_when_it_next_opens() {
        let url = crate::or_skip!(testing::empty_postgres());
        let mut admin = AnyConnection::connect(&url).await.unwrap();
        carried(&mut admin).await;
        let first = Store::open(&url, &[]).await.unwrap();
        assert!(first.has_extension(VECTOR), "{:?}", first.extensions());
        assert!(first.needs(VECTOR).is_ok());
        admin.execute("DROP EXTENSION vector").await.unwrap();
        let again = Store::open(&url, &[]).await.unwrap();
        let vector = &again.extensions()[0];
        assert_eq!((vector.name, vector.missing), (VECTOR, None));
        assert!(
            vector.version.is_some() && vector.schema.is_some(),
            "{vector:?}"
        );
        // The store's own history, all of it applied: as many as this build carries.
        let history = again.histories().last().unwrap();
        assert_eq!(history.history, crate::receipts::HISTORY);
        assert_eq!(history.newest, history.known);
        assert_eq!(
            history.applied,
            i64::try_from(crate::receipts::MIGRATIONS.iter().count()).unwrap()
        );
    }
}
