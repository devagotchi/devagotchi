# Ops: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Ops](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record changes by a new record that supersedes or amends it, by an amendment written into it under its own dated heading (as ADRs 0001, 0003, 0011 and 0020 were), or by a dated redaction of a private name; nothing else in it changes, and its front matter and the targets of its links are routing, and follow the files (ADR 0034 point 9, proposed, enforced pending the operator's word).

- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
- [ADR 0039: A provider is data, permissions live in Postgres, and telemetry is OpenTelemetry](0039-a-provider-is-data-permissions-live-in-postgres-and-telemetry-is-opentelemetry.md): proposed. A provider is one file of data and a connected one is a row; permissions are `domain:action`, checked in Rust and in Postgres; and telemetry is OpenTelemetry, off until an endpoint is set.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.

<!-- bebop:generated end -->
