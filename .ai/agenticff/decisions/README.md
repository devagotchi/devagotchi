# AgenticFF: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [AgenticFF](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category; never edited once accepted, only superseded.

- [ADR 0001: authoritative hosted boards in Postgres, analytics in ClickHouse](0001-hosted-board-postgres-and-clickhouse.md): accepted. Hosted boards are kept in Postgres, and their statistics in ClickHouse.
- [ADR 0002: bound-board offline cache and explicitly pending operations](0002-bound-board-offline-cache-and-queued-drafts.md): accepted. Offline, reads are kept and writes wait in a queue with the hub's receipts; claims, approvals and completion never wait in it.
- [ADR 0005: AgenticFF runs on Postgres everywhere, as a library, a binary or a container](0005-agenticff-postgres-everywhere.md): accepted. AgenticFF runs on Postgres everywhere, as a library, a binary or a container.

<!-- bebop:generated end -->
