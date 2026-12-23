# Process: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Process](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record's words are never edited, only superseded by a new record, except a dated redaction of a private name noted at its foot (ADR 0034 point 9); its front matter and the targets of its links are routing, and follow the files.

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, with the categories, kinds and code units written once as data in `.ai/taxonomy.toml`, which bebop reads.

<!-- bebop:generated end -->
