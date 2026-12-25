//! The database's Postgres: no tables of its own yet (backups' come with POA&M 211's next part),
//! only the questions it asks the server's own catalog (`pg_extension`,
//! `pg_available_extensions`, `pg_stat_database` and the server's settings), outside a
//! transaction on the hub's working role, through SeaQuery as every new statement is (ADR 0023
//! point 3). Every one of them may be asked by a role with no privilege beyond connecting. No
//! decisions here.

use devagotchi_contracts::BridgeResult;
use sea_query::{Expr, ExprTrait, Func, Iden, Order, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::Row as _;

use crate::engine::store::{Store, store_error};

#[derive(Iden)]
enum PgExtension {
    Table,
    Extname,
    Extversion,
    Extnamespace,
}

#[derive(Iden)]
enum PgAvailableExtensions {
    Table,
    Name,
}

/// Each database's connected backends, which any role may read (`pg_stat_activity` hides other
/// sessions' details, the hub's own among them, from a role that is not the one they signed in as).
#[derive(Iden)]
enum PgStatDatabase {
    Table,
    Datname,
    Numbackends,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// What the server says of itself and of this database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub version: String,
    /// `server_version_num`: 180007 for 18.7.
    pub version_num: i32,
    pub size: i64,
    pub most: i32,
    /// For superusers (`superuser_reserved_connections`) and for roles granted the reserved
    /// connections (`reserved_connections`, Postgres 16 and on).
    pub reserved: i32,
    pub started: i64,
    pub recovery: bool,
    /// Backends connected to the server's databases, and of them this database's.
    pub in_use: i64,
    pub here: i64,
}

fn setting(name: &str) -> sea_query::FunctionCall {
    Func::cust("current_setting").arg(name)
}

/// The server's version, this database's size, the connections it takes and holds, and when it
/// started.
pub async fn facts(store: &Store) -> BridgeResult<Facts> {
    let mut connection = store.read().await?;
    let (sql, values) = Query::select()
        .expr_as(setting("server_version"), "version")
        .expr_as(
            Func::cast_as(setting("server_version_num"), "int4"),
            "version_num",
        )
        .expr_as(
            Func::cust("pg_database_size").arg(Func::cust("current_database")),
            "size",
        )
        .expr_as(Func::cast_as(setting("max_connections"), "int4"), "most")
        .expr_as(
            Func::cast_as(setting("superuser_reserved_connections"), "int4"),
            "reserved_super",
        )
        // `reserved_connections` is Postgres 16's: asked with missing_ok, NULL before.
        .expr_as(
            Func::cast_as(
                Func::cust("current_setting")
                    .arg("reserved_connections")
                    .arg(true),
                "int4",
            ),
            "reserved_roles",
        )
        .expr_as(
            Func::cast_as(
                Func::cust("date_part")
                    .arg("epoch")
                    .arg(Func::cust("pg_postmaster_start_time")),
                "int8",
            ),
            "started",
        )
        .expr_as(Func::cust("pg_is_in_recovery"), "recovery")
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(&mut *connection)
        .await
        .map_err(store_error)?;
    let (in_use_sql, in_use_values) = Query::select()
        .expr_as(Func::sum(Expr::col(PgStatDatabase::Numbackends)), "in_use")
        .expr_as(
            Func::sum(
                Expr::case(
                    Expr::col(PgStatDatabase::Datname).eq(Func::cust("current_database")),
                    Expr::col(PgStatDatabase::Numbackends),
                )
                .finally(0),
            ),
            "here",
        )
        .from(PgStatDatabase::Table)
        .build_sqlx(PostgresQueryBuilder);
    let held = sqlx::query_with(built(in_use_sql), in_use_values)
        .fetch_one(&mut *connection)
        .await
        .map_err(store_error)?;
    let read = || -> Result<Facts, sqlx::Error> {
        Ok(Facts {
            version: row.try_get("version")?,
            version_num: row.try_get("version_num")?,
            size: row.try_get("size")?,
            most: row.try_get("most")?,
            reserved: row.try_get::<i32, _>("reserved_super")?
                + row
                    .try_get::<Option<i32>, _>("reserved_roles")?
                    .unwrap_or(0),
            started: row.try_get("started")?,
            recovery: row.try_get("recovery")?,
            in_use: held.try_get::<Option<i64>, _>("in_use")?.unwrap_or(0),
            here: held.try_get::<Option<i64>, _>("here")?.unwrap_or(0),
        })
    };
    read().map_err(store_error)
}

/// Every extension the database has, by name: its name, version and schema.
pub async fn installed(store: &Store) -> BridgeResult<Vec<(String, String, String)>> {
    let mut connection = store.read().await?;
    let (sql, values) = Query::select()
        .expr_as(
            Func::cast_as(Expr::col(PgExtension::Extname), "text"),
            "name",
        )
        .column(PgExtension::Extversion)
        .expr_as(
            Func::cast_as(
                Func::cast_as(Expr::col(PgExtension::Extnamespace), "regnamespace"),
                "text",
            ),
            "schema",
        )
        .from(PgExtension::Table)
        .order_by(PgExtension::Extname, Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(&mut *connection)
        .await
        .map_err(store_error)?;
    rows.iter()
        .map(|row| {
            Ok((
                row.try_get("name")?,
                row.try_get("extversion")?,
                row.try_get("schema")?,
            ))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()
        .map_err(store_error)
}

/// Whether the server carries the extension `name`, whether or not this database has it.
pub async fn offered(store: &Store, name: &str) -> BridgeResult<bool> {
    let mut connection = store.read().await?;
    let (sql, values) = Query::select()
        .expr_as(
            Expr::exists(
                Query::select()
                    .expr(Expr::val(1))
                    .from(PgAvailableExtensions::Table)
                    .and_where(Expr::col(PgAvailableExtensions::Name).eq(name))
                    .take(),
            ),
            "offered",
        )
        .build_sqlx(PostgresQueryBuilder);
    let row = sqlx::query_with(built(sql), values)
        .fetch_one(&mut *connection)
        .await
        .map_err(store_error)?;
    row.try_get("offered").map_err(store_error)
}
