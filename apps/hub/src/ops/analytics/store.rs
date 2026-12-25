//! `analytics_usage` (migration 0055): a day's row per tenant and tool, added to as the writer
//! sums each batch, and read back over a range of days for the operator (`ops::service`).

use sqlx::{AnyConnection, Row};

use super::model::Usage;
use crate::engine::store::unsecs;

/// Add `usage`'s counts to its day's row for its tenant and tool, made if missing.
pub(super) async fn add_in(
    connection: &mut AnyConnection,
    usage: &Usage,
) -> Result<(), sqlx::Error> {
    let n = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    sqlx::query(
        "INSERT INTO analytics_usage
           (day, tenant_id, tool, calls, errors, argument_bytes, answer_bytes, tokens, duration_ms)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (day, tenant_id, tool) DO UPDATE SET
           calls = analytics_usage.calls + excluded.calls,
           errors = analytics_usage.errors + excluded.errors,
           argument_bytes = analytics_usage.argument_bytes + excluded.argument_bytes,
           answer_bytes = analytics_usage.answer_bytes + excluded.answer_bytes,
           tokens = analytics_usage.tokens + excluded.tokens,
           duration_ms = analytics_usage.duration_ms + excluded.duration_ms",
    )
    .bind(usage.day)
    .bind(&usage.tenant)
    .bind(&usage.tool)
    .bind(n(usage.calls))
    .bind(n(usage.errors))
    .bind(n(usage.argument_bytes))
    .bind(n(usage.answer_bytes))
    .bind(n(usage.tokens))
    .bind(n(usage.duration_ms))
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// Every row from the day `from` (Unix seconds at midnight) on, oldest first.
pub async fn since_in(
    connection: &mut AnyConnection,
    from: i64,
) -> Result<Vec<Usage>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT day, tenant_id, tool, calls, errors, argument_bytes, answer_bytes, tokens, duration_ms
         FROM analytics_usage WHERE day >= $1 ORDER BY day, tenant_id, tool",
    )
    .bind(from)
    .fetch_all(&mut *connection)
    .await?;
    let count = |row: &sqlx::any::AnyRow, at: usize| -> Result<u64, sqlx::Error> {
        Ok(unsecs(row.try_get::<i64, _>(at)?))
    };
    rows.iter()
        .map(|row| {
            Ok(Usage {
                day: row.try_get(0)?,
                tenant: row.try_get(1)?,
                tool: row.try_get(2)?,
                calls: count(row, 3)?,
                errors: count(row, 4)?,
                argument_bytes: count(row, 5)?,
                answer_bytes: count(row, 6)?,
                tokens: count(row, 7)?,
                duration_ms: count(row, 8)?,
            })
        })
        .collect()
}
