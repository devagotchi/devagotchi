//! The database's types (DataMaestro, POA&M 211 and 319) and the wire types its endpoints carry
//! (`.ai/engine/patterns/api.md`): the database as the operator reads it in Cloud Admin › Settings
//! › Database (its server, size, connections, health, extensions and how far its migrations have
//! taken it), and the vault's inventory (every secret the hub keeps sealed, by its name, never its
//! value). No IO here.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where Cloud Admin shows the database.
pub const DATABASE_PATH: &str = "/cloud/settings/database";

/// What is turned off while the database has no pgvector, each by the key the UI's words name it
/// by: search by meaning over tickets, notes and lessons (ADR 0005). Nothing built yet needs it;
/// each feature that does asks the store first (`Store::needs`) and is refused `turned_off`, with
/// the reason, while it is missing.
pub const NEEDS_VECTOR: &[&str] = &["search_by_meaning"];

/// `database_get`: the database as the operator reads it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct DatabaseAnswer {
    pub server: Server,
    pub connections: Connections,
    pub health: Health,
    /// Every extension the database has, by name.
    pub extensions: Vec<Installed>,
    /// The extensions the hub keeps in it (pgvector), each there or why not, and what is turned
    /// off without it.
    pub wanted: Vec<Wanted>,
    /// How far each set of migrations has taken it, as the hub found it when it started.
    pub histories: Vec<History>,
}

/// The Postgres server and this database on it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Server {
    /// PostgreSQL's version as it gives it (`18.7 (Debian 18.7-1.pgdg12+5)`).
    pub version: String,
    /// Its major version (18).
    pub major: u32,
    /// Where it is: host, port and database, never a user name or password.
    pub place: String,
    /// The database's size on disk, in bytes.
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub size_bytes: u64,
    /// When the server last started (Unix seconds).
    #[cfg_attr(feature = "typescript", specta(type = specta_typescript::Number))]
    pub started_at: u64,
}

/// The connections the server holds now, and how many it takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Connections {
    /// Open to the server now, every database's.
    pub in_use: u32,
    /// Of them, this database's.
    pub here: u32,
    /// The most it takes at once (`max_connections`).
    pub limit: u32,
    /// Of those, the ones it keeps back for its administrators.
    pub reserved: u32,
}

/// Whether the database answers, and how it is held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Health {
    /// How long the server took to answer just now, in milliseconds.
    pub answered_ms: u32,
    /// Whether it is a standby that only reads (recovering, or a replica).
    pub read_only: bool,
    /// Whether the hub's queries are held to one space's rows at a time (row-level security,
    /// under a role that cannot get round it).
    pub tenant_rls: bool,
}

/// An extension the database has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Installed {
    pub name: String,
    pub version: String,
    /// The schema it was made in.
    pub schema: String,
}

/// An extension the hub keeps in its database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Wanted {
    /// Its name as Postgres knows it (`vector` is pgvector).
    pub name: String,
    /// Its version, when the database has it.
    pub version: Option<String>,
    /// Why it is missing, `None` when it is there: `not_offered` (this server does not carry it),
    /// `not_permitted` (the role the hub migrates as may not add it), `not_loadable` (the
    /// database holds it, and this server cannot load it), `refused` (the server's own reason,
    /// in `message`).
    pub missing: Option<String>,
    /// What the server said when it would not add it.
    pub message: Option<String>,
    /// What is turned off without it, by key ([`NEEDS_VECTOR`]).
    pub needed_by: Vec<String>,
}

/// How far one set of migrations has taken the database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct History {
    /// Whose changes they are: `hub` (the hub's own tables), `boards` (AgenticFF's), `store`
    /// (the store's receipts), or `edition` (an edition's own tables).
    pub kind: String,
    /// The table that records them.
    pub table: String,
    /// How many the database holds.
    pub applied: u32,
    /// The newest it holds, and what that one did.
    pub newest: Option<u32>,
    pub description: Option<String>,
    /// The newest this build of the hub carries: a database ahead of it was changed by a newer
    /// build.
    pub known: Option<u32>,
}

/// `database_vault_get`: every secret the hub keeps sealed in its database, by name, never its
/// value (ADR 0022 point 7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct VaultAnswer {
    /// The service's own secrets, by the domain that keeps them, then by what they belong to.
    pub secrets: Vec<Sealed>,
}

/// One secret the hub keeps sealed: what it is and where, never its value. It is listed from its
/// record as its domain reads it, and never opened for this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "typescript", derive(specta::Type))]
pub struct Sealed {
    /// The name it is sealed under (`provider:<account>:<credential>`): what binds it to its
    /// place, so a copy of it opens nowhere else.
    pub name: String,
    /// The domain that keeps it: `identity`, `ops`, `notify`, `connections` or `providers`.
    pub domain: String,
    /// What it is, by key: `sign_in_secret`, `clickhouse_password`, `signal_token`,
    /// `signal_secret`, `vaultix_secret`, `connection_key` or `provider_credential`.
    pub what: String,
    /// What it belongs to, as its domain names it: a sign-in provider, a sink, a connection, a
    /// provider's account and the credential's name.
    pub of: String,
    /// The table it is kept in.
    pub table: String,
    /// When its record was last saved (Unix seconds), where its domain records it.
    #[cfg_attr(feature = "typescript", specta(type = Option<specta_typescript::Number>))]
    pub sealed_at: Option<u64>,
    /// The characters it ends with, where its domain keeps them.
    pub hint: Option<String>,
}
