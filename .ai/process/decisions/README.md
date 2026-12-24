# Process: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Process](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record changes by a new record that supersedes or amends it, by an amendment written into it under its own dated heading (as ADRs 0001, 0003, 0011 and 0020 were), or by a dated redaction of a private name; nothing else in it changes, and its front matter and the targets of its links are routing, and follow the files (ADR 0034 point 9, proposed, enforced pending the operator's word).

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.

<!-- bebop:generated end -->
