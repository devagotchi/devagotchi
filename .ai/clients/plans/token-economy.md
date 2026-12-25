---
status: implemented
category: clients
type: plan
updated: 2026-12-25
---

# Token economy: every answer worth its tokens (ROTI)

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-01: `read_file` reads documents with built-in
  optimizations ("convert pdf to png and then send to AI"), devtools whose components show the
  token processing, so tools are tuned for the user's return on token investment (ROTI), and an
  MCP that "automatically filters fluff" with "clear concise instructions and information".
- PR: not_created
- Objective: measure what every tool call and the tool list cost in tokens, cut that cost
  without losing what the model needs, and show it in a devtools page.
- Non-goals: calling a provider's API to count tokens (the broker and `mcp` make no network
  requests); per-client tuning beyond what clients document; billing.
- Related: [documents.md](../../machines/plans/documents-plan.md) (DOC7 is `read_file` on documents), the MCP tool
  pattern ([mcp-tools.md](../patterns/mcp-tools.md)), the typed UI API ([api.md](../../engine/patterns/api.md)).

## What was found (2026-12-01)

Sources are cited; the claims marked "summary" came from a summary of a very long page and are
re-checked when the milestone that relies on them is built.

**In this code** (main at 8c79ef9):
- **Every answer is sent twice.** rmcp's `CallToolResult::structured` (`rmcp-3.9.0/src/model.rs:4322`)
  puts the compact JSON in a text block *and* in `structuredContent`, for every `Json<T>` tool
  and every refusal. The repo's pattern requires it (`mcp-tools.md` O1).
- **Process output is sent up to three times.** Each `OutputFrame` carries the bytes as
  `bytes_base64` and as `text` (`platform/contracts/src/lib.rs:259`), every page also embeds a
  full `OperationView`, and the whole answer is then doubled as above.
- **The tool list is large.** Local `devagotchi mcp`: 32 tools, 11,935 characters of
  descriptions plus 1,827 of instructions; the hub: 82 tools, 27,565 plus about 4,250. Input and
  output schemas carry every field's doc comment and their own `$defs` copies: about 69,100
  characters for the 27 broker tools, half of it descriptions. Several schema docs are notes
  for developers (`engine/hub/src/mcp/schema.rs`), not for a model.
- **Pages are generous:** `read_file` 24 KiB, `run` keeps 32 KiB, `read_multiple_files` has no
  total cap (20 × 24 KiB), `read_image` returns the original image with no downscaling.
- **Nothing measures size.** Usage stats count calls and failures; no bytes, no durations, no
  token estimates, no tool-list size.

**In the clients:**
- Claude Code passes only the serialized `structuredContent` to the model when it is present;
  the text block is dropped (anthropics/claude-code#79944, open, reproduced through 2.1.304).
  Codex serializes `structured_content` to text and uses it instead of `content`
  (openai/codex `codex-rs/protocol/src/models.rs`). A Cursor forum report says results with
  only `structuredContent` are dropped. So the duplicate costs wire bytes everywhere, and the
  two copies are not reliably the same thing to every client.
- Claude Code (summary of code.claude.com/docs/en/mcp): a warning past 10,000 tokens, a
  25,000-token default limit, text results past 50,000 characters saved to a file and replaced
  by its path, descriptions and server instructions cut at 4,096 characters, tool search on by
  default so only names and server instructions load at session start.
- Images: Claude charges ⌈w/28⌉ × ⌈h/28⌉ visual tokens, capped at 1,568 tokens (1,568 px long
  edge) on the standard tier and 4,784 (2,576 px) on the high-resolution tier of Claude 4.7 and
  later (platform.claude.com/docs/en/build-with-claude/vision, read verbatim). A PDF page sent
  to Claude costs its text (typically 1,500 to 3,000 tokens) plus an image (pdf-support page).
  Embedded PDF blobs reach the model in Claude Code only as a saved path (claude-code#72271).
- Anthropic's guidance (anthropic.com/engineering/writing-tools-for-agents): concise or
  detailed responses chosen by the agent, sensible defaults, truncation that steers to narrower
  calls, readable names over opaque ids. Tool definitions are part of the prompt cache prefix:
  changing them mid-session invalidates it (prompt-caching docs), so the list stays stable
  and in a fixed order.
- No public Claude tokenizer exists offline; text tokens are estimated (about 4 characters per
  token for English, more tokens per character on Claude 4.7's tokenizer and for non-Latin
  scripts). Image tokens are exact from the formula.

## Decisions

1. **Measure before cutting** (TOK1). Every change below is judged by the numbers TOK1 records,
   and each cut lands with its before and after.
2. **One payload per answer** (TOK2). Recommended: the model-facing answer is one compact JSON
   text block, and `structuredContent` and `outputSchema` are dropped. Every client then sees
   the data exactly once, the wire halves, and the tool list loses its output schemas. Rust
   keeps its typed answers; only the MCP wrapping changes. This changes `mcp-tools.md` O1 and
   G4's "`structuredContent.code`" (refusals become `isError: true` with the same JSON in text),
   so it waits for the operator's yes.
3. **Concise by default, detail on request** (TOK4): heavy tools take `detail: concise | full`;
   concise drops what the model rarely needs (base64 beside valid UTF-8 text, the embedded
   `OperationView`, repeated paths); pages default smaller and say how to get more.
4. **Images sized to their cost** (TOK5): the server downscales to a target token budget
   (default: the standard tier's 1,568 px) and reports the exact visual tokens.
5. **Estimates are labelled estimates**: text is `ceil(chars / 4)` scaled by a per-script
   factor, images use the exact formula; nothing calls a provider.
6. **The tool list has a budget** held by a shrink-only ratchet test (G12), per surface.

## Milestones

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| TOK1 | **Measure.** Each call records answer bytes, argument bytes, duration and estimated tokens (text and images separately) on both surfaces (`interfaces/mcp/src/recent.rs`, `ToolCall`, the hub's `ops/audit/details`, `UsageTally` sums); `get_usage_stats` and `get_recent_tool_calls` report them; the tools/list and instructions size per surface is measured and reported; a shrink-only budget test per surface (beside `pattern.rs::check_tools` and `engine/hub/src/mcp/output_schema.rs`) | none | the budget test fails when a description grows; a recorded baseline of every number in this plan | done (B4) |
| TOK2 | **One payload per answer** (decision 2, after the operator's yes): an answer wrapper replacing rmcp's `Json<T>` on both surfaces, refusals as `isError` with the same JSON text, `outputSchema` dropped; `mcp-tools.md` O1 and README G4 rewritten; `tests/mcp_protocol.py` updated | TOK1 | each tool's answer is one text block; bytes per answer halved in TOK1's numbers; Claude Code and Codex probes read the data | done (B4) |
| TOK3 | **Lean list:** schema field docs only where a field is not self-explaining, developer notes out of schemas, `$schema` keys and repeated `$defs` removed, each description at most 400 characters with its search words first, server instructions at most 2,000 characters and never repeating a description, tools in a fixed order | TOK1 | the budget test's baseline lowered with the before and after; no description over 400 characters | done (B4) |
| TOK4 | **Concise by default:** `detail` on `operation_read`, `operation_get`, `list_directory`, `search_*`, `read_multiple_files`; `OutputFrame` drops `bytes_base64` when the text is valid UTF-8 (concise); pages: `read_file` 8 KiB default (24 KiB max), `run` 16 KiB, `read_multiple_files` a total cap; every truncation says how much more and how to narrow | TOK1, TOK2 | per-tool before and after in TOK1's numbers; probes pass | done (B4) |
| TOK5 | **Images by budget:** `read_image` (and document page images) downscale to `max_tokens` (default 1,568) or `fidelity: high` (4,784), never upscale, report `width`, `height` and `visual_tokens` | TOK1 | a 4000×3000 image comes back at most 1,568 visual tokens; the reported count matches the formula | done (B4) |
| TOK6 | **Devtools:** an `ops` domain on the typed API (`ops/{model,http}.rs`: calls, tokens by tool and by session, tool-list cost) and a UI route `ui/src/routes/(app)/ops/tokens/` on ColdLight: a token meter, a cost table by tool, the tool-list cost, and a call's detail (arguments and output previews, bytes, estimated text tokens, visual tokens), every state in a story | TOK1 | the page renders the hub's real numbers; stories for loading, empty, full and refused | done (B5) |

## Risks

- **Client behaviour changes without notice** (claude-code#79944 has no maintainer answer). TOK2's
  single text block is the shape every client reads today; the MCP probes catch a regression.
- **Estimates drift** from real counts (tokenizer changes, non-Latin text). They are labelled
  estimates; images are exact.
- **Concise defaults can hide something a model needed.** `detail: full` stays one call away,
  and every truncation names it.

## Verification receipts

**TOK1 baseline** (B4, measured by the budget tests, `cargo test`; tools/list as JSON, the
instructions as sent, tokens estimated at four characters):

| Surface | Tools | tools/list bytes | Instructions bytes | Estimated tokens |
|---|---|---|---|---|
| `devagotchi mcp` (`the_tool_list_stays_within_its_budget`, `interfaces/mcp/src/adapter/tests.rs`) | 41 | 142,702 | 2,454 | 36,290 |
| hub, every tool, offers shown (`engine/hub/src/mcp/tests/tools.rs`) | 91 | 311,197 | 5,118 | 79,077 |

Bytes per answer as sent (`representative_answers_weigh_what_the_plan_records`,
`interfaces/mcp/src/cost.rs`): `operation_read` of four 1 KiB frames 21,010; `read_file`'s
first page of a long text file (24 KiB default) 50,674; `list_directory` of 50 entries 8,610.

**TOK2, one payload per answer** (B4, approved 2026-12-02): no `structuredContent`, no
`outputSchema`. tools/list: `devagotchi mcp` 142,702 to 66,551 bytes, the hub 311,197 to
141,667. Bytes per answer: `operation_read` 21,010 to 10,621; `read_file` 50,674 to 25,557;
`list_directory` 8,610 to 4,638. Held by `check_tools` O1, both surfaces' schema tests, the hub
harness (`assert_result`), `tests/mcp_protocol.py` (no tool declares an output schema; a refusal
is one text block) and the adapter and hub probes (an answer with `structuredContent` fails).

**TOK3, a lean list** (B4): input schemas without `$schema`, with `$defs` used once inlined
and no integer `format` or `"default": null` (`interfaces/mcp/src/inputs.rs`); every
description at most 400 characters (35 rewritten, search words first); the instructions at
most 2,000 characters, repeating no description (`pattern::check_instructions`); field docs
repeated on many tools shortened and the one developer note in a schema taken out; tools in
one order, by name (D7). Before and after, the budget tests' baselines lowered:

| Surface | tools/list bytes | Instructions bytes | Estimated tokens |
|---|---|---|---|
| `devagotchi mcp` | 66,551 to 56,856 | 2,454 to 887 | 17,252 to 14,436 |
| hub, offers shown | 141,667 to 123,125 | 5,118 to 1,958 | 36,695 to 31,270 |

**TOK4, concise by default** (B4): `detail: concise | full` on `operation_read`,
`operation_get`, `list_directory`, `search_files`, `search_start`, `search_read` and
`read_multiple_files` (`devagotchi_mcp::concise`; the broker still answers in full and never
sees `detail`); `read_file` 8 KiB by default, `run` the last 16 KiB, `read_multiple_files`
64 KiB in all; every cut answer says in `next` how much is left and how to read on or narrow.
Bytes per answer, TOK2 to TOK4: `operation_read` 10,621 to 4,653 (no job record, no base64
beside the same text); `read_file`'s first page 25,557 to 8,799; `list_directory` 4,638 to
3,138. The seven new `detail` fields were paid for by shorter field docs, so the lists still
shrank: `devagotchi mcp` 56,856 to 56,738 bytes, the hub 123,125 to 123,007.

**TOK5, images by budget** (B4): `read_image` takes `max_tokens` (1 to 4,784, default 1,568)
and `fidelity: high` (4,784 tokens, 2,576 px on a side); an image over the budget is decoded,
scaled down in its proportions and encoded again (PNG, or JPEG for a JPEG), never scaled up
(`interfaces/mcp/src/image/scale.rs`, on the blocking pool, decode bounded to 8000 px a side and
300 MiB). Its first block is JSON: width, height, bytes, `visual_tokens` and `scaled_from`.
`a_large_image_fits_its_budget_and_a_small_one_is_never_scaled_up`: 4000×3000 comes back at
most 1,568 visual tokens; `a_scaled_image_reports_the_size_and_tokens_it_now_has`: the reported
count is the formula's for the bytes' own size. Document page images are already drawn to
1,568 tokens (DOC7) and are not scaled again. Lists after TOK5: `devagotchi mcp` 56,703 bytes,
the hub 122,972 (the two new fields paid for by shorter document field docs).

**Overall, TOK1 to TOK5:** `devagotchi mcp` tools/list 142,702 to 56,703 bytes and
instructions 2,454 to 887 (36,290 to 14,398 estimated tokens); the hub 311,197 to 122,972 and
5,118 to 1,958 (79,077 to 31,231). Bytes per answer: `operation_read` 21,010 to 4,653,
`read_file`'s first page 50,674 to 8,799, `list_directory` 8,610 to 3,138. What only CI proves:
the hub tests that need Postgres (the harness's `assert_result` on every call, the refusal
codes read from the text block), the probes (`tests/mcp_protocol.py`, `adapter_probe.py`,
`hub_probe.py` and the browser journeys) and the Linux and macOS builds.

**TOK6, the token devtools** (B5): the `ops` domain on the typed API (`engine/hub/src/ops/`
`model.rs`, `service.rs`, `http.rs`; generated `ui/src/api/generated/ops.ts`):
`ops_tokens_get` (`GET /api/v1/ops/tokens?hours=`: the signed-in person's kept calls over the
last hour, day or week, summed in all, by tool, costliest first, and by MCP session, latest
first, with the newest 50 calls), `ops_tool_lists_get` (`GET /api/v1/ops/tool-lists`: the hub's
list for an app let do everything, and `devagotchi mcp`'s) and `ops_call_get`
(`GET /api/v1/ops/calls/{seq}`: one call's arguments and answer as kept, redacted and cut, its
bytes, time, estimated text tokens and exact visual tokens). The person comes from the browser's
session (G8); another person's call answers `call_not_kept`; every refusal carries `next`. Each
kept call now also records when it was answered, its session (a 12-hex label of the
`mcp-session-id`'s SHA-256, never the id), its AI client's name and whether it failed
(`ops::audit::details`). The page is `ui/src/routes/(app)/ops/tokens/` (the `(app)` group's first
domain, `ops/meta.ts`), served private under `/ops/` (noindex, kept out of robots.txt), on
ColdLight with one new primitive, `Meter` (`role=meter`, tones accent, neutral, warning); stories
for loading, empty, full, refused, an error, measuring again, a call opening, its detail and a
call no longer kept. Proven locally: `ops::tests::tokens` (the window, the sums by tool and by
session, the bounded list), `details` (oldest first, the session label), `TokensView.test.ts`
and `Meter.test.ts`, the codegen drift check. Only CI proves `ops::tests::tokens_http` (the
endpoints over HTTP on Postgres: a person's own numbers from a real call, another's call
refused, each refusal's `next`), so "the page renders the hub's real numbers" is CI's claim.
The website's reference MCP (`apps/website/lib/reference-mcp.ts`) now answers with one compact
JSON text block too, without `structuredContent`.

## Delivery

Planned 2026-12-01. TOK1 can start at once; TOK2 waits for the operator's yes on decision 2.
