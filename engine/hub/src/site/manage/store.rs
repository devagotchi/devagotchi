//! Cloud Admin › Site as Postgres keeps it: `site_pages` and `site_verifications` (migration 0082),
//! read and written inside the caller's transaction through SeaQuery (ADR 0023 point 3). No
//! decisions here: the words cross as the service checked them.

use sea_query::{Expr, ExprTrait, Iden, OnConflict, PostgresQueryBuilder, Query};
use sea_query_sqlx::SqlxBinder;
use sqlx::{AnyConnection, Row as _};

use super::model::{PageEdit, SitePage};

#[derive(Iden)]
enum SitePages {
    Table,
    Page,
    Title,
    Description,
    Image,
    Indexed,
    ChangedBy,
    ChangedAt,
}

#[derive(Iden)]
enum SiteVerifications {
    Table,
    Engine,
    Code,
    ChangedBy,
    ChangedAt,
}

/// A statement SeaQuery wrote: its text from the builder alone, every value a bound parameter.
fn built(sql: String) -> sqlx::AssertSqlSafe<String> {
    sqlx::AssertSqlSafe(sql)
}

/// Every page staff set, in the order Cloud Admin lists them. A row naming a page this build does
/// not know (written by a later build) is left out and named in the log.
pub async fn pages_in(connection: &mut AnyConnection) -> Result<Vec<PageEdit>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([
            SitePages::Page,
            SitePages::Title,
            SitePages::Description,
            SitePages::Image,
            SitePages::Indexed,
            SitePages::ChangedBy,
            SitePages::ChangedAt,
        ])
        .from(SitePages::Table)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let name: String = row.try_get("page")?;
        let Some(page) = SitePage::parse(&name) else {
            tracing::warn!(target: "hub", "site: a page this build does not know left out: {name}");
            continue;
        };
        out.push(PageEdit {
            page,
            title: row.try_get("title")?,
            description: row.try_get("description")?,
            image: row.try_get("image")?,
            indexed: row.try_get("indexed")?,
            changed_by: row.try_get("changed_by")?,
            changed_at: row.try_get("changed_at")?,
        });
    }
    out.sort_by_key(|edit| SitePage::ALL.iter().position(|page| *page == edit.page));
    Ok(out)
}

/// Keep `edit`, over the row of its page if there is one.
pub async fn page_put_in(
    connection: &mut AnyConnection,
    edit: &PageEdit,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(SitePages::Table)
        .columns([
            SitePages::Page,
            SitePages::Title,
            SitePages::Description,
            SitePages::Image,
            SitePages::Indexed,
            SitePages::ChangedBy,
            SitePages::ChangedAt,
        ])
        .values_panic([
            edit.page.as_str().into(),
            edit.title.clone().into(),
            edit.description.clone().into(),
            edit.image.clone().into(),
            edit.indexed.into(),
            edit.changed_by.as_str().into(),
            edit.changed_at.into(),
        ])
        .on_conflict(
            OnConflict::column(SitePages::Page)
                .update_columns([
                    SitePages::Title,
                    SitePages::Description,
                    SitePages::Image,
                    SitePages::Indexed,
                    SitePages::ChangedBy,
                    SitePages::ChangedAt,
                ])
                .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// Forget the row of `page`: the site's own words again. Whether there was one.
pub async fn page_delete_in(
    connection: &mut AnyConnection,
    page: SitePage,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(SitePages::Table)
        .and_where(Expr::col(SitePages::Page).eq(page.as_str()))
        .build_sqlx(PostgresQueryBuilder);
    let done = sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(done.rows_affected() > 0)
}

/// Each search engine's code, as (engine, code).
pub async fn verifications_in(
    connection: &mut AnyConnection,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    let (sql, values) = Query::select()
        .columns([SiteVerifications::Engine, SiteVerifications::Code])
        .from(SiteVerifications::Table)
        .order_by(SiteVerifications::Engine, sea_query::Order::Asc)
        .build_sqlx(PostgresQueryBuilder);
    let rows = sqlx::query_with(built(sql), values)
        .fetch_all(connection)
        .await?;
    rows.iter()
        .map(|row| Ok((row.try_get("engine")?, row.try_get("code")?)))
        .collect()
}

/// Keep `code` for `engine` (`google` or `bing`), by `by` at `at`.
pub async fn verification_put_in(
    connection: &mut AnyConnection,
    engine: &str,
    code: &str,
    by: &str,
    at: i64,
) -> Result<(), sqlx::Error> {
    let (sql, values) = Query::insert()
        .into_table(SiteVerifications::Table)
        .columns([
            SiteVerifications::Engine,
            SiteVerifications::Code,
            SiteVerifications::ChangedBy,
            SiteVerifications::ChangedAt,
        ])
        .values_panic([engine.into(), code.into(), by.into(), at.into()])
        .on_conflict(
            OnConflict::column(SiteVerifications::Engine)
                .update_columns([
                    SiteVerifications::Code,
                    SiteVerifications::ChangedBy,
                    SiteVerifications::ChangedAt,
                ])
                .to_owned(),
        )
        .build_sqlx(PostgresQueryBuilder);
    sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(())
}

/// Forget `engine`'s code. Whether there was one.
pub async fn verification_delete_in(
    connection: &mut AnyConnection,
    engine: &str,
) -> Result<bool, sqlx::Error> {
    let (sql, values) = Query::delete()
        .from_table(SiteVerifications::Table)
        .and_where(Expr::col(SiteVerifications::Engine).eq(engine))
        .build_sqlx(PostgresQueryBuilder);
    let done = sqlx::query_with(built(sql), values)
        .execute(connection)
        .await?;
    Ok(done.rows_affected() > 0)
}
