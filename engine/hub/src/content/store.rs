//! The content's Postgres: `content_items` (migration 0069), read and written inside the caller's
//! transaction (`.ai/engine/patterns/persistence.md`). No decisions here: the item's fields cross as the
//! JSON text the service checked.

use sqlx::{AnyConnection, Row as _};

/// One row as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub section: String,
    pub slug: String,
    pub kind: String,
    /// The item's fields (`schema::model::Item`) as JSON.
    pub fields: String,
    pub status: String,
    pub publish_at: Option<i64>,
    /// The site's file of this section and slug is hidden; the row's own fields are not served.
    pub removed: bool,
    pub created_by: String,
    pub created_at: i64,
    pub updated_by: String,
    pub updated_at: i64,
}

const COLUMNS: &str = "section, slug, kind, fields, status, publish_at, removed, created_by, \
created_at, updated_by, updated_at";

fn row(row: &sqlx::any::AnyRow) -> Result<Row, sqlx::Error> {
    Ok(Row {
        section: row.try_get("section")?,
        slug: row.try_get("slug")?,
        kind: row.try_get("kind")?,
        fields: row.try_get("fields")?,
        status: row.try_get("status")?,
        publish_at: row.try_get("publish_at")?,
        removed: row.try_get::<i32, _>("removed")? == 1,
        created_by: row.try_get("created_by")?,
        created_at: row.try_get("created_at")?,
        updated_by: row.try_get("updated_by")?,
        updated_at: row.try_get("updated_at")?,
    })
}

/// Every row, by section then slug.
pub async fn all(connection: &mut AnyConnection) -> Result<Vec<Row>, sqlx::Error> {
    let sql = sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM content_items ORDER BY section, slug"
    ));
    let rows = sqlx::query(sql).fetch_all(&mut *connection).await?;
    rows.iter().map(row).collect()
}

/// Keep `new`, over the row of its section and slug if there is one (its `created_*` stay).
pub async fn put(connection: &mut AnyConnection, new: &Row) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO content_items (section, slug, kind, fields, status, publish_at, removed,
           created_by, created_at, updated_by, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (section, slug) DO UPDATE SET kind = excluded.kind, fields = excluded.fields,
           status = excluded.status, publish_at = excluded.publish_at, removed = excluded.removed,
           updated_by = excluded.updated_by, updated_at = excluded.updated_at",
    )
    .bind(&new.section)
    .bind(&new.slug)
    .bind(&new.kind)
    .bind(&new.fields)
    .bind(&new.status)
    .bind(new.publish_at)
    .bind(i32::from(new.removed))
    .bind(&new.created_by)
    .bind(new.created_at)
    .bind(&new.updated_by)
    .bind(new.updated_at)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Forget the row of `section` and `slug`. Whether there was one.
pub async fn delete(
    connection: &mut AnyConnection,
    section: &str,
    slug: &str,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query("DELETE FROM content_items WHERE section = $1 AND slug = $2")
        .bind(section)
        .bind(slug)
        .execute(&mut *connection)
        .await?;
    Ok(done.rows_affected() > 0)
}
