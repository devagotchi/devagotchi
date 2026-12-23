# AgenticFF: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [AgenticFF](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record's words are never edited, only superseded by a new record, except a dated redaction of a private name noted at its foot (ADR 0034 point 9); its front matter and the targets of its links are routing, and follow the files.

- [ADR 0001: authoritative hosted boards in Postgres, analytics in ClickHouse](0001-hosted-board-postgres-and-clickhouse.md): accepted. Hosted boards are kept in Postgres, and their statistics in ClickHouse.
- [ADR 0002: bound-board offline cache and explicitly pending operations](0002-bound-board-offline-cache-and-queued-drafts.md): accepted. Offline, a bound board's reads are kept, and only discovery results, proposals, notes and drafts wait as pending until the hub accepts them; claims, leases, handoffs and completion never do.
- [ADR 0005: AgenticFF runs on Postgres everywhere, as a library, a binary or a container](0005-agenticff-postgres-everywhere.md): accepted. AgenticFF runs on Postgres everywhere, as a library, a binary or a container.

<!-- bebop:generated end -->
