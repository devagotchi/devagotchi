//! Append-only, hash-chained audit of every routed call, in the hub's Postgres
//! (`audit_entries`, migration 0027). The chain is verified on health checks so a truncated
//! or edited log is visible, not silent. Appends take one advisory lock, so every hub
//! instance and an operator command writing at the same moment extend one chain.

use devagotchi_contracts::{BridgeError, BridgeResult};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::engine::store::{Store, transaction};

/// The advisory lock every append holds: "devagotchi audit" as a number.
const CHAIN_LOCK: i64 = 0x6476_6761_7564_6974;

mod completion;
pub mod details;
mod history;
mod read;
pub use history::HistoryFilter;

pub struct Audit {
    write_failures: completion::WriteFailures,
    store: Store,
    changed: tokio::sync::watch::Sender<u64>,
    /// The newest calls' arguments and output, by their line (`details`).
    details: details::Details,
    /// The diagnostic levels (who has dev stats on among them), and the diagnostics bundles made
    /// (`crate::ops::diagnostics`).
    pub diagnostics: crate::ops::diagnostics::Diagnostics,
    /// The calls served since telemetry's last pass, by AI client and plugin
    /// (`crate::ops::telemetry::service::Counters`).
    pub telemetry: crate::ops::telemetry::Counters,
}

#[derive(Debug, Clone)]
pub struct AuditEntry<'a> {
    pub subject: &'a str,
    pub via: &'a str,
    pub tool: &'a str,
    pub broker: &'a str,
    pub operation_id: &'a str,
    pub outcome: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChainStatus {
    pub entries: u64,
    pub ok: bool,
    pub head: String,
}

/// One recorded call, as the signal sinks read it (`notify::signals`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    pub seq: u64,
    pub at: String,
    pub subject: String,
    pub via: String,
    pub tool: String,
    pub broker: String,
    pub operation_id: String,
    pub outcome: String,
    pub hash: String,
}

/// One subject's calls of one tool to one machine with one outcome (`Audit::usage_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageRow {
    pub tool: String,
    pub broker: String,
    pub outcome: String,
    pub calls: u64,
    pub first_at: String,
    pub last_at: String,
}

fn recorded(row: &sqlx::any::AnyRow) -> Result<Recorded, sqlx::Error> {
    Ok(Recorded {
        seq: u64::try_from(row.try_get::<i64, _>("seq")?).unwrap_or(0),
        at: row.try_get("at")?,
        subject: row.try_get("subject")?,
        via: row.try_get("via")?,
        tool: row.try_get("tool")?,
        broker: row.try_get("broker")?,
        operation_id: row.try_get("operation_id")?,
        outcome: row.try_get("outcome")?,
        hash: row.try_get("hash")?,
    })
}

fn read_error(error: impl std::fmt::Display) -> BridgeError {
    BridgeError::new("audit_read", error.to_string())
}

impl Audit {
    /// The chain in the hub's store.
    pub fn new(store: Store) -> Self {
        let diagnostics = crate::ops::diagnostics::Diagnostics::default();
        diagnostics.levels.attach(store.clone());
        Self {
            store,
            write_failures: completion::WriteFailures::default(),
            changed: tokio::sync::watch::channel(0).0,
            details: details::Details::default(),
            diagnostics,
            telemetry: crate::ops::telemetry::Counters::default(),
        }
    }

    /// Latched operator alert, available even when the audit database cannot be reached.
    pub fn write_failure_alert(&self) -> Option<serde_json::Value> {
        self.write_failures.alert()
    }

    /// Keep the arguments and output of the call whose line is `seq` (`details`).
    pub fn keep_detail(&self, seq: u64, detail: details::Detail) {
        self.details.keep(seq, detail);
    }

    /// What `subject`'s calls this hub still keeps cost, by tool.
    pub fn costs_of(&self, subject: &str) -> Vec<(String, devagotchi_contracts::CallCost)> {
        self.details.costs_of(subject)
    }

    /// Every call of `subject`'s whose detail this hub keeps, oldest first, by its line.
    pub fn details_of(&self, subject: &str) -> Vec<(u64, details::Detail)> {
        self.details.of_subject(subject)
    }

    /// What the call whose line is `seq` said and answered, while this hub keeps it.
    pub fn detail(&self, seq: u64) -> Option<details::Detail> {
        self.details.of(seq)
    }

    /// The store the chain is kept in: the hub's Postgres, which the lexicon shares.
    pub fn store(&self) -> &Store {
        &self.store
    }

    pub async fn record(&self, entry: &AuditEntry<'_>) -> BridgeResult<u64> {
        let at = now_rfc3339();
        let seq = transaction!(&self.store, |connection| {
            sqlx::query("SELECT pg_advisory_xact_lock($1)")
                .bind(CHAIN_LOCK)
                .execute(&mut *connection)
                .await?;
            let prev: Option<String> =
                sqlx::query_scalar("SELECT hash FROM audit_entries ORDER BY seq DESC LIMIT 1")
                    .fetch_optional(&mut *connection)
                    .await?;
            let prev = prev.unwrap_or_else(|| "0".repeat(64));
            let hash = row_hash(&prev, &at, entry);
            let seq: i64 = sqlx::query_scalar(
                "INSERT INTO audit_entries
                   (at, subject, via, tool, broker, operation_id, outcome, prev_hash, hash)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING seq",
            )
            .bind(&at)
            .bind(entry.subject)
            .bind(entry.via)
            .bind(entry.tool)
            .bind(entry.broker)
            .bind(entry.operation_id)
            .bind(entry.outcome)
            .bind(&prev)
            .bind(&hash)
            .fetch_one(&mut *connection)
            .await?;
            Ok(u64::try_from(seq).unwrap_or(0))
        })
        .map_err(|error| BridgeError::new("audit_write", error.message))?;
        self.changed.send_modify(|head| *head = (*head).max(seq));
        details::saw(seq);
        // A refusal or failure, counted by its code where it was refused (`ops::observe`).
        crate::ops::observe::service::refused(entry.tool, entry.outcome);
        Ok(seq)
    }
}

impl crate::clients::mcp::Hub {
    /// Record one call before an effect, refusing if the append fails. Completion callers
    /// use record_completion or recorded to preserve the real result. An operation that started
    /// (`operation_start`, or `run`) is also its tenant's operation milestone
    /// (`analytics::funnel`): the first, and the latest a day at a time.
    pub(crate) async fn record(
        &self,
        subject: &crate::identity::Subject,
        tool: &str,
        broker: &str,
        operation_id: &str,
        outcome: &str,
    ) -> Result<(), rmcp::Json<BridgeError>> {
        if let (Some(analytics), Some(tenant)) = (&self.analytics, &subject.tenant)
            && matches!(
                (tool, outcome),
                ("operation_start", "ok") | ("run", "ok") | ("run", "running")
            )
        {
            analytics.tenant_event(tenant, crate::ops::analytics::funnel::OPERATION);
        }
        self.audit
            .record(&AuditEntry {
                subject: &subject.id,
                via: subject.via,
                tool,
                broker,
                operation_id,
                outcome,
            })
            .await
            .map(|_| ())
            .map_err(rmcp::Json)
    }
}

fn row_hash(prev: &str, at: &str, entry: &AuditEntry<'_>) -> String {
    let mut hasher = Sha256::new();
    for part in [
        prev,
        at,
        entry.subject,
        entry.via,
        entry.tool,
        entry.broker,
        entry.operation_id,
        entry.outcome,
    ] {
        hasher.update(part.as_bytes());
        hasher.update([0u8]);
    }
    hex::encode(hasher.finalize())
}

fn now_rfc3339() -> String {
    devagotchi_contracts::utc_rfc3339(std::time::SystemTime::now())
}

/// Record an operator command on the hub's audit chain: who ran it, on what (`device`, and
/// `target` for any detail), and its outcome (`ok` or a code).
pub(crate) async fn operator_event(
    audit: &Audit,
    tool: &str,
    device: &str,
    target: &str,
    outcome: &str,
) -> BridgeResult<()> {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".into());
    let subject = format!("operator:{user}");
    audit
        .record(&AuditEntry {
            subject: &subject,
            via: "cli",
            tool,
            broker: device,
            operation_id: target,
            outcome,
        })
        .await?;
    Ok(())
}

#[cfg(test)]
pub(crate) async fn test_audit() -> Option<std::sync::Arc<Audit>> {
    let test = crate::engine::store::testing::postgres().await?;
    Some(std::sync::Arc::new(Audit::new(test.store)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> AuditEntry<'_> {
        AuditEntry {
            subject: "jesse",
            via: "dev",
            tool: "operation_start",
            broker: "gold-ws",
            operation_id: id,
            outcome: "ok",
        }
    }

    #[tokio::test]
    async fn chain_links_rows_and_detects_tampering() {
        let audit = or_skip!(test_audit());
        for i in 0..3 {
            audit.record(&entry(&format!("op-{i}"))).await.unwrap();
        }
        let status = audit.verify().await.unwrap();
        assert_eq!(status.entries, 3);
        assert!(status.ok);
        // The hub's role may not change a row; the table's owner can, and verify sees it.
        sqlx::query("UPDATE devagotchi.audit_entries SET outcome = 'denied' WHERE seq = 2")
            .execute(audit.store.admin())
            .await
            .unwrap();
        let tampered = audit.verify().await.unwrap();
        assert_eq!(tampered.entries, 3);
        assert!(!tampered.ok);
    }

    #[tokio::test]
    async fn many_writers_at_once_keep_one_chain() {
        let audit = or_skip!(test_audit());
        let writers = (0..16).map(|i| {
            let audit = audit.clone();
            tokio::spawn(async move { audit.record(&entry(&format!("op-{i}"))).await.unwrap() })
        });
        for writer in writers {
            writer.await.unwrap();
        }
        let status = audit.verify().await.unwrap();
        assert_eq!((status.entries, status.ok), (16, true));
        assert_eq!(audit.last_seq().await.unwrap(), 16);
        assert_eq!(audit.after(14, 10).await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn a_subjects_calls_are_its_own_newest_first() {
        let audit = or_skip!(test_audit());
        for i in 0..3 {
            audit.record(&entry(&format!("op-{i}"))).await.unwrap();
        }
        let other = AuditEntry {
            subject: "someone",
            ..entry("op-9")
        };
        audit.record(&other).await.unwrap();
        let failed = AuditEntry {
            tool: "read_file",
            outcome: "path_not_found",
            ..entry("/x")
        };
        audit.record(&failed).await.unwrap();
        let (calls, matched) = audit.calls_of("jesse", None, None, None, 2).await.unwrap();
        assert_eq!(matched, 4);
        assert_eq!(
            calls
                .iter()
                .map(|c| c.operation_id.as_str())
                .collect::<Vec<_>>(),
            ["/x", "op-2"]
        );
        let (calls, matched) = audit
            .calls_of("jesse", Some("read_file"), Some("gold-ws"), None, 9)
            .await
            .unwrap();
        assert_eq!((calls.len(), matched), (1, 1));
        // `since` keeps the calls at or after it: none after the last, all from the first.
        let (_, after) = audit
            .calls_of("jesse", None, None, Some("2999-01-01T00:00:00.000Z"), 9)
            .await
            .unwrap();
        let (_, from_first) = audit
            .calls_of("jesse", None, None, Some(&calls[0].at), 9)
            .await
            .unwrap();
        assert_eq!((after, from_first >= 1), (0, true));
        let usage = audit.usage_of("jesse").await.unwrap();
        assert_eq!(usage.iter().map(|row| row.calls).sum::<u64>(), 4);
        assert!(
            usage
                .iter()
                .any(|row| row.outcome == "path_not_found" && row.calls == 1)
        );
    }

    #[test]
    fn timestamp_is_rfc3339_utc() {
        let ts = now_rfc3339();
        assert_eq!(ts.len(), 24);
        assert!(ts.ends_with('Z') && ts.chars().nth(10) == Some('T'));
    }
}
