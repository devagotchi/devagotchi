//! A guest's boards, copied into the account's tenant: every row of every board table, read
//! as JSON in the guest's tenant and written back, re-keyed, in the account's. A board's
//! history is append-only (its events, notes, imports, deliveries and receipts refuse an
//! update or a delete), so nothing is moved: the guest's board is retired where it was, its
//! undelivered outbox counted as handed over, and the copy is the board from now on. A
//! board's chain hashes neither its tenant nor its id, so the copy verifies as the original.
//!
//! - The copy keeps the board's id unless the account's tenant has one by it already; then it
//!   takes a new `b-` id. Its owner is the account, its name the one the plan gave.
//! - The shared workflows a moving board published (`board_workflows`, by `source_board`) go
//!   with it, in the guest's owner namespace as they were, and every moving board's binding
//!   with them. A binding to a workflow that does not go is refused: nothing is written.
//!
//! The same JSON copy carries the guest's AI connections and offers (`super`): a row read
//! with `row_to_json` comes back whole with `json_populate_recordset`, whatever its columns.

use serde_json::{Map, Value};

use super::super::*;

pub(super) type Row = Map<String, Value>;

/// Every table holding a board's rows, parents first, and the column naming the board. A
/// board table this list lacks would be left behind: `every_board_table_is_copied` holds it.
pub(crate) const BOARD_TABLES: [(&str, &str); 14] = [
    ("board_projects", "id"),
    ("board_metadata", "board_id"),
    ("board_settings", "board_id"),
    ("board_fence", "board_id"),
    ("board_tickets", "board_id"),
    ("board_deps", "board_id"),
    ("board_notes", "board_id"),
    ("board_events", "board_id"),
    ("board_imports", "board_id"),
    ("board_outbox", "board_id"),
    ("board_issues", "board_id"),
    ("board_issue_deliveries", "board_id"),
    ("board_context_receipts", "board_id"),
    ("board_sources", "board_id"),
];

/// The board tables copied after the boards, by their own rule: the workflows a moving board
/// published, and the moving boards' bindings.
pub(crate) const WORKFLOW_TABLES: [&str; 2] = ["board_workflows", "board_workflow_bindings"];

/// The rows of `table` whose `column` is `key` in `tenant` (the scoped one), each whole.
pub(super) async fn rows_in(
    connection: &mut AnyConnection,
    table: &'static str,
    column: &'static str,
    tenant: &str,
    key: &str,
) -> Result<Vec<Row>, Failed> {
    let texts: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT row_to_json(t)::text FROM {table} t WHERE t.tenant_id = $1 AND t.{column} = $2"
    )))
    .bind(tenant)
    .bind(key)
    .fetch_all(&mut *connection)
    .await?;
    texts
        .iter()
        .map(|text| match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(row)) => Ok(row),
            _ => {
                Err(BridgeError::new("account_store", format!("a {table} row did not read")).into())
            }
        })
        .collect()
}

pub(super) fn set(row: &mut Row, key: &str, value: &str) {
    row.insert(key.to_string(), Value::String(value.to_string()));
}

fn text<'a>(row: &'a Row, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

/// Write `rows` into `table` (in the scoped tenant), in one statement, so a row may point at
/// another of the same rows (a ticket's parent).
pub(super) async fn insert_rows(
    connection: &mut AnyConnection,
    table: &'static str,
    rows: &[Row],
) -> Result<(), Failed> {
    if rows.is_empty() {
        return Ok(());
    }
    let json = serde_json::to_string(rows)
        .map_err(|error| BridgeError::new("account_store", error.to_string()))?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {table} SELECT * FROM json_populate_recordset(NULL::{table}, $1::json)"
    )))
    .bind(json)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

/// One board's rows on their way: its id, its name after, and each table's rows.
pub(super) struct Board {
    id: String,
    name: String,
    tables: Vec<(&'static str, &'static str, Vec<Row>)>,
    bindings: Vec<Row>,
}

/// The boards on their way, and the workflows they published.
pub(super) struct Copied {
    boards: Vec<Board>,
    workflows: Vec<Row>,
}

/// Read every moving board (`id`, the name it takes) in `from` (scoped), then retire it there.
pub(super) async fn read_in(
    connection: &mut AnyConnection,
    from: &str,
    moving: &[(&str, &str)],
) -> Result<Copied, Failed> {
    let mut copied = Copied {
        boards: Vec::new(),
        workflows: Vec::new(),
    };
    for (id, name) in moving {
        let mut tables = Vec::new();
        for (table, column) in BOARD_TABLES {
            tables.push((
                table,
                column,
                rows_in(connection, table, column, from, id).await?,
            ));
        }
        let [workflows, bindings] = WORKFLOW_TABLES;
        let published = rows_in(connection, workflows, "source_board", from, id).await?;
        copied.workflows.extend(published);
        copied.boards.push(Board {
            id: id.to_string(),
            name: name.to_string(),
            tables,
            bindings: rows_in(connection, bindings, "board_id", from, id).await?,
        });
    }
    let goes = |owner: Option<&str>, workflow: Option<&str>| {
        copied
            .workflows
            .iter()
            .any(|w| text(w, "owner_id") == owner && text(w, "id") == workflow)
    };
    for board in &copied.boards {
        for binding in &board.bindings {
            if !goes(text(binding, "owner_id"), text(binding, "workflow_id")) {
                return Err(BridgeError::new(
                    "board_workflow_kept",
                    format!(
                        "the board {} follows a shared workflow that a board you chose to keep publishes; keep both boards, or move that one too",
                        board.name
                    ),
                )
                .into());
            }
        }
    }
    let now: i64 =
        sqlx::query_scalar("SELECT floor(extract(epoch FROM clock_timestamp()) * 1000)::bigint")
            .fetch_one(&mut *connection)
            .await?;
    for board in &copied.boards {
        for sql in [
            "UPDATE board_projects SET retired_at = $3
             WHERE tenant_id = $1 AND id = $2 AND retired_at IS NULL",
            "UPDATE board_outbox SET delivered_at = $3
             WHERE tenant_id = $1 AND board_id = $2 AND delivered_at IS NULL",
        ] {
            sqlx::query(sql)
                .bind(from)
                .bind(&board.id)
                .bind(now)
                .execute(&mut *connection)
                .await?;
        }
    }
    Ok(copied)
}

/// Write the boards `copied` into `to` (scoped), owned by `owner`; `fresh` are new ids for a
/// board whose id `to` already has.
pub(super) async fn write_in(
    connection: &mut AnyConnection,
    to: &str,
    owner: &str,
    copied: Copied,
    fresh: &[String],
) -> Result<(), Failed> {
    let mut renamed: Vec<(String, String)> = Vec::new();
    let mut bindings: Vec<Row> = Vec::new();
    for (n, mut board) in copied.boards.into_iter().enumerate() {
        let taken = sqlx::query("SELECT 1 FROM board_projects WHERE tenant_id = $1 AND id = $2")
            .bind(to)
            .bind(&board.id)
            .fetch_optional(&mut *connection)
            .await?
            .is_some();
        let id = match (taken, fresh.get(n)) {
            (false, _) => board.id.clone(),
            (true, Some(id)) => id.clone(),
            (true, None) => {
                return Err(
                    BridgeError::new("too_many_boards", "too many boards to move at once").into(),
                );
            }
        };
        for (table, column, rows) in board.tables.iter_mut() {
            for row in rows.iter_mut() {
                set(row, "tenant_id", to);
                set(row, column, &id);
                if *table == "board_projects" {
                    let was = text(row, "project_name").map(str::to_string);
                    if text(row, "display_name") == was.as_deref() {
                        set(row, "display_name", &board.name);
                    }
                    set(row, "owner_id", owner);
                    set(row, "project_name", &board.name);
                }
            }
            insert_rows(connection, table, rows).await?;
        }
        for mut row in board.bindings {
            set(&mut row, "tenant_id", to);
            set(&mut row, "board_id", &id);
            bindings.push(row);
        }
        renamed.push((board.id, id));
    }
    let mut workflows = copied.workflows;
    for row in workflows.iter_mut() {
        set(row, "tenant_id", to);
        let source = text(row, "source_board").map(str::to_string);
        if let Some((_, id)) = renamed.iter().find(|(was, _)| Some(was) == source.as_ref()) {
            set(row, "source_board", id);
        }
    }
    let [published, bound] = WORKFLOW_TABLES;
    insert_rows(connection, published, &workflows).await?;
    insert_rows(connection, bound, &bindings).await
}
