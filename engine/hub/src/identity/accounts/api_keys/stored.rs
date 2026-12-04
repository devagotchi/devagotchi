//! Stored restrictions must never turn malformed data into an unrestricted key.

use serde::de::DeserializeOwned;
use sqlx::{Row, any::AnyRow};

use super::{MAX_NAMED, Scope};

fn invalid(column: &str) -> sqlx::Error {
    sqlx::Error::ColumnDecode {
        index: column.to_owned(),
        // Do not include stored content in errors or logs.
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "invalid stored API key restrictions",
        )
        .into(),
    }
}

fn decode<T: DeserializeOwned>(row: &AnyRow, column: &str) -> Result<T, sqlx::Error> {
    let raw: String = row.try_get(column)?;
    serde_json::from_str(&raw).map_err(|_| invalid(column))
}

/// What the key may do over MCP and which connections it may call over HTTP. A key holds at
/// least one of the two: one that holds neither was never made, so it is refused as damaged.
pub(super) fn scopes_and_connections(
    row: &AnyRow,
) -> Result<(Vec<Scope>, Vec<String>), sqlx::Error> {
    let scopes: Vec<Scope> = decode(row, "scopes")?;
    let connections: Vec<String> = decode(row, "connections")?;
    if connections.len() > MAX_NAMED
        || connections
            .iter()
            .any(|name| !crate::agenticff::valid_name(name))
    {
        return Err(invalid("connections"));
    }
    if scopes.is_empty() && connections.is_empty() {
        return Err(invalid("scopes"));
    }
    Ok((scopes, connections))
}

pub(super) fn names(row: &AnyRow, column: &str) -> Result<Vec<String>, sqlx::Error> {
    let names: Vec<String> = decode(row, column)?;
    if names.len() > MAX_NAMED
        || names
            .iter()
            .any(|name| name.is_empty() || name.len() > 128 || name.chars().any(char::is_control))
    {
        return Err(invalid(column));
    }
    Ok(names)
}
