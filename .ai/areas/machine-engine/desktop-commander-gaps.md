---
status: active
area: machine-engine
kind: research
updated: 2026-12-05
---

# Desktop Commander parity

What a person can do through [Desktop Commander](https://github.com/wonderwhy-er/DesktopCommanderMCP)
and what Devagotchi does instead. This is a gap list. It does not add the missing tools.

The Desktop Commander side is the snapshot under `reference/DesktopCommanderMCP`
(`src/server.ts` advertises the tools below). That tree is a partial snapshot
([audit/README.md](../../../audit/README.md)); a tool that is not in it is not claimed to be absent
from upstream. Devagotchi's side is the tools `devagotchi mcp` registers
(`interfaces/mcp/src/adapter/`) and the same calls through a hub
(`engine/hub/src/machines/`, `engine/hub/src/mcp/`). The earlier working notes are
[the parity plan](../../archive/machine-engine/desktop-commander-parity-plan.md). `write_pdf` (P10) is built for
`devagotchi mcp` (with `read_pdf` and `edit_pdf`, DOC2 of [the documents plan](../../archive/machine-engine/documents.md))
and through a hub (DOC5). A hub with its own accounts admits the three through account access
(DOC6), as it admits search sessions (P13): every path a call names is checked against the
caller's grant first. Excel (`read_xlsx`, `write_xlsx`, `edit_xlsx`, DOC3) and Word
(`read_docx`, `write_docx`, `edit_docx`, DOC4) are built the same way on every one of those
surfaces.

Devagotchi names a job by `operation_id`. Desktop Commander names a terminal session by pid.
That is a different shape, not a missing stop or read.

Every shared machine tool has one description and the same arguments on both surfaces; the hub adds `machine`
(B1, [the pattern](../../patterns/machine-capability.md)). Since B1 the hub's `operation_*` tools take
`machine` beside their arguments, not `{broker, input}`, and a known tool given bad arguments
answers `invalid_arguments` as a tool error. `engine/hub/src/machines/tests/parity.rs` holds both.

`operation_heartbeat(machine, operation_id)` is a hosted authority operation, so it is
available only on an account-backed hub. It renews the original interactive admission
with current credentials and `proc.heartbeat` policy; it creates no process, spends no
additional grant use and does not renew a task lease or revive expired authority.
Its receipt contains only the acknowledged operation ID and deadline. The existing
local adapter has no hosted grant to renew. This is the preserved source's explicit
process heartbeat mapped to the existing admission/Refresh protocol.

Account-backed file mutations additionally take `idempotency_key`; local IPC does not.
`get_file_info(sha256=true)` obtains a whole-file guard; partial `read_file` pages omit
SHA-256. Account writes require a checksum or `mode=create`, move/delete require the
source checksum, and edit keeps its exact text/count guard. `delete_file` removes one
regular file, never a directory or link. Batch/image reads use one admission, and access
failure aborts disclosure of the composite result. Search uses only in-root ignore files.
External editors do not join the broker mutation gate; these guards are not filesystem-wide CAS.

The PDF tools and search sessions go through the same admission (remote file access 2, the
documents plan's DOC6 and the parity plan's P13). Every path a call names is declared and
checked against the caller's grant before it is admitted: `path`, `output_path`, every
`source_path`, every PDF inserted or merged, a `page_image`'s file, and every image a markdown
shows (the broker reads a markdown file to name them; a file changed between admission and the
job refuses `authority_mismatch`). `write_pdf` replaces an existing file only with its
`expected_sha256`, `edit_pdf` in place needs one, and into `output_path` it never overwrites;
both, and `read_pdf` with a `page_image`, take `idempotency_key`, and the broker's receipt
answers a retry without a second render (a `read_pdf` receipt keeps no page text). A job still
runs in the render child, and also ends when the grant's authority does (`authority_ttl_ms`,
10 s by default). The Excel tools are admitted the same way: `read_xlsx` names its workbook,
`write_xlsx` its workbook and a CSV `source_path`, `edit_xlsx` its workbook and `output_path`;
`write_xlsx` replaces a file only with its `expected_sha256`, `edit_xlsx` in place needs one,
and both take `idempotency_key`; they are remote file access 3. The Word tools are too:
`read_docx` names its document, `write_docx` its document and a markdown `source_path` (and
the images that markdown shows, which the broker reads to name), `edit_docx` its document and
`output_path`, with the same guards and keys; they are remote file access 4. A search session is its account's; `search_start` is admitted on its root,
and every `search_read`, `search_stop` and `search_list` again on the root the broker names, so
a grant revoked while a search runs refuses the next read (the held search runs on in the
broker until it ends or idles out, and shows nothing more). A machine whose Devagotchi predates
remote file access 2 (or 3 for the Excel tools, 4 for the Word tools) is never sent these: the hub refuses
`machine_update_required`, naming `machine_update`.

## Tool by tool

| Desktop Commander | What it does | Devagotchi | Gap |
|---|---|---|---|
| `get_config` | Server config: shell, blocked commands, allowed directories, limits, telemetry | `get_config` | Different keys: workspace, exec policy, grants, output and operation limits. `shells` lists the shells a command can run in on this machine, and `default_shell` names the one a command with no `shell` uses. Desktop Commander's keys are answered by `set_config_value` (next row) |
| `set_config_value` | Change one config key, including clearing allowed directories | `set_config_value` | Every Desktop Commander key has an answer (camelCase or snake_case, table `SETTING_KEYS` in `platform/contracts/src/system.rs`): `max_concurrent`, `max_operations`, `output_limit_bytes` change live; `default_shell` (`defaultShell`) changes live too, to a shell from `get_config`'s `shells`, and `""` returns to the OS's default; each is saved to broker.json. `value` is a whole number for a limit and a name for `default_shell`; the other kind is refused `invalid_request`. `telemetry_enabled` takes only 0 (the broker sends nothing on its own); `allowed_directories`/`workspace`, `blocked_commands`/`exec_policy`/`allowed_executables` are the operator's and refuse `setting_not_changeable` with `next` naming broker.json; `file_read_line_limit`, `file_write_line_limit` refuse `setting_not_supported` with what to do instead. The refusal is `{code, message, next}` on both surfaces (`ConfigRefusal`). No line limits as settings: reads and writes are bounded per call |
| `read_file` | A local path or a URL, line pages, and PDF, Excel, DOCX and images | `read_file`, plus `read_url`, `read_image` and `read_pdf` | Text, bytes and images. No URL inside `read_file`. On a `.pdf`, `.xlsx` or `.docx` `read_file` reads the document itself, in the render child, choosing the cheapest representation that keeps what the model needs (DOC7): with `as: auto` (the default) a PDF page is its text when the text layer is usable and a page image when it is scanned, mostly images, mostly drawing (a chart, a form's boxes), has form fields, or its text is empty or garbled; `as: text` and `as: images` force one. A page image is drawn to cost at most 1,568 visual tokens (⌈w/28⌉ × ⌈h/28⌉, no side past 1,568 pixels) and handed over inline as image content, never written to a file; one answer holds at most 192 KiB of text and images and pages on with `next_offset`. Running headers and footers repeated on every page are kept on the first page only, with a note. A workbook is its rows as CSV (`range`: a sheet or cells), a Word document its outline (or its text with `as: text`). `offset` and `line_count` count pages, rows or blocks, and every part names what it is shown as and its estimated tokens (text ⌈chars/4⌉, an image the exact formula). The same on `devagotchi mcp`, through a hub, and on a hub with its own accounts as the read of that one path (remote file access 5). `read_multiple_files` refuses a document and points to `read_file`. `read_pdf` reads a PDF's text by page (offset from the start or, negative, the end; `length` pages), title, author, encryption and `sha256`, and draws a page into a PNG for `read_image` (`page_image`), on `devagotchi mcp` and through a hub, a hub with its own accounts included (through the caller's grant), and an API key needs `files.write` as well to ask for `page_image`. `read_xlsx` reads one sheet's cells as a CSV table, a window of rows at a time, by range (`Sheet!A1:C10`, or a sheet's name), with formulas as cached values, text or both, dates as ISO or serial numbers, every sheet's size, merged ranges and `sha256`, on the same surfaces. `read_docx` reads a Word document's body, a header or a footer as an outline (each block's true index, kind, style and text, without field codes or tracked deletions), as text, or as the XML view `edit_docx` matches, with `sha256`, on the same surfaces |
| `read_multiple_files` | Many paths; one failure does not fail the batch | `read_multiple_files` | Present. Images come back from `read_image`, not inline in this call |
| `write_file` | Write or append text, including a DOCX from markdown headings | `write_file`, `write_docx` | Text or base64, with a SHA-256 guard. A DOCX from markdown is `write_docx`: Word's heading styles, real numbered and bulleted lists, tables, code, quotes, links, page breaks and embedded PNG, JPEG or GIF images |
| `write_pdf` | Create or change a PDF | `write_pdf`, `edit_pdf` | `write_pdf` makes a new PDF from markdown (inline or `source_path`; images from the machine's files; Latin, Greek and Cyrillic in the font pack), refusing an existing file without `overwrite`. Desktop Commander's page operations in `write_pdf` are `edit_pdf` here: delete, insert (markdown or another PDF), rotate and merge, in order, guarded by `expected_sha256`, in place or into `output_path`. Every job runs in the render child under the machine's `documents` deadline and memory cap. On `devagotchi mcp` and through a hub, a hub with its own accounts included: every path checked against the caller's grant, a write guarded and keyed (`idempotency_key`) |
| `create_directory` | Create a directory tree inside allowed directories | `create_directory` | Present. Bounds are the workspace and exec policy, not an allowed-directory list |
| `list_directory` | A listing, depth 2 by default, 100 entries under each directory | `list_directory` | Depth 1–3 and a cursor. Not Desktop Commander's text listing |
| `move_file` | Move or rename inside allowed directories | `move_file` | Present. Replacing an existing file needs `overwrite` |
| `start_search` | Start a background search; returns a session id | `search_start` (and stateless `search_files`) | A `search_id` and the first matches within 2 s; the broker runs `search_files`' own search page after page in the background (`engine/machine-engine/src/broker/searches.rs`). At most 8 held, 4 running, 10000 matches each; dropped after 5 minutes nobody read it. Owned by the caller's account. On a hub with its own accounts each step is admitted through the caller's grant, the root checked again on every read (P13) |
| `get_more_search_results` | The next page of a search session | `search_read` | From an `offset` (`next_offset`), with `running`, `complete` and `stopped_by` |
| `stop_search` | Cancel a search session | `search_stop` | Present. What was found stays readable until idle expiry |
| `list_searches` | Active search sessions | `search_list` | The caller's account's searches only |
| `get_file_info` | Metadata, including a text file's line count and Excel sheets | `get_file_info` | Kind, size, times, mode, link target, line count up to 8 MiB, and for a document (`document`, read in the render child, DOC7) a PDF's pages, a workbook's sheets with their rows and columns, or a Word document's paragraphs and tables; a document that cannot be read says why there (`unreadable`) and the rest stands |
| `edit_block` | Edit text, an Excel range, or DOCX XML | `edit_file`, `edit_xlsx` | Exact text, including the file's own line endings. An Excel range is `edit_xlsx` (rows written from a range's first cell, each cell's style kept, every other part of the workbook kept byte for byte, guarded by `expected_sha256`); `write_xlsx` makes a new workbook from rows or a CSV. DOCX XML is `edit_docx`: exact XML from `read_docx`'s view, an expected count, a miss naming the closest line, the part checked well-formed before anything is written, only the named part changed and every other byte kept |
| `start_process` | A shell command or a REPL, with `timeout_ms` required, in the `shell` it names | `operation_start`, and `run` for one shot | `operation_id` and `deadline_ms` or `interactive`. Both take `shell` with a `command`, named from the machine's own OS: `powershell` (Windows PowerShell 5.1), `pwsh` (PowerShell 7), `cmd` or `bash` (Git Bash) on Windows; `bash`, `zsh`, `sh`, `dash`, `ksh` or `fish` on Linux and macOS. An unknown name is `invalid_request`; one this machine lacks is `shell_unavailable`, naming the shells it has. With no `shell`, the machine's `default_shell`, else PowerShell on Windows (Git Bash for a `.sh` script or bash line) and the account's shell, bash or sh elsewhere. cmd gets the line exactly as typed. A grant whose selector names a `shell_profile` matches the shell a command really runs in. An interactive operation's `interactive.awaiting_input` names the prompt it waits at (python, node, shell, PowerShell, cmd, `[y/N]`, `password:`, named REPLs; table `PROMPTS` in `broker/prompt.rs`) after 500 ms of quiet. `run` waits up to 50 s for the answer; the command itself defaults to an hour and can be asked to run up to a day |
| `read_process_output` | Output by pid, by line offset | `operation_read`, `operation_wait` | A byte cursor on the operation, not a line offset on a pid |
| `interact_with_process` | Type into a pid; optional wait for a prompt | `operation_input`, then `operation_wait` | Text and named keys for the operation. The caller has to own it (`take_over` for another conversation). `operation_wait` answers when the program waits at a prompt again |
| `force_terminate` | Kill the terminal session by pid | `operation_cancel` | Present, by operation |
| `list_sessions` | Terminal sessions by pid, and whether one is blocked | `operation_list` | The caller's operations, not raw pids; `awaiting_input` marks one blocked at a prompt |
| `list_processes` | Processes on the machine, with CPU and memory | `list_processes` | Present on an account broker. Tags a job's processes with its operation. Refuses a granted broker |
| `kill_process` | Kill a process by pid | `kill_process` | Present on an account broker. Refuses the broker and a job's root (that one is `operation_cancel`) |
| `get_usage_stats` | Success, failure and timing, from a local history file | `get_usage_stats` | Counts by tool and failure. Locally, this MCP connection. Through a hub, the caller's audit. Not Desktop Commander's file |
| `get_recent_tool_calls` | Recent calls with arguments and output | `get_recent_tool_calls` | Tool, target, outcome, and arguments (1 KiB) and output (2 KiB) with secrets redacted by rule (`interfaces/mcp/src/recent.rs`), at most 64 KiB of them per answer; `since` (RFC 3339). Locally the connection's newest 1000 calls; through a hub the audit, with arguments and output only from that hub process's memory of its newest 1000 calls |
| `give_feedback_to_desktop_commander` | Open a feedback form with usage attached | `give_feedback` | The same action as the hub's `/feedback` page (`feedback_get`): a summary of the hub and the person's own calls for 7 days, which they edit, and a button that opens the owner's address (a new GitHub issue by default, an email or a web form) with it. The tool and the hub send nothing; the person's browser does |
| `track_ui_event` (handled, not listed in `tools/list`) | Widget telemetry | — | Missing. There is no MCP-Apps UI layer |

## Mutation ordering

Desktop Commander gives no ordering between two calls that change files. Devagotchi's broker
orders `write_file`, `edit_file`, `create_directory`, `move_file` and `delete_file` through one gate per
broker, held from path resolution through the preconditions, the change and the answer
(`engine/machine-engine/src/broker/files.rs` has the whole contract in its module docs).

- Two writes guarded by the same `expected_sha256` cannot both succeed: the second answers
  `changed_since_read`. Of two `mode: create` writes or two moves onto one path, one answers
  `already_exists`; of two edits of the same `old_text`, one answers `edit_mismatch`. Disjoint
  edits and unconditional appends both land, each answering the checksum of what it left.
- A write that leaves the checksum as it was does not use it up: a later write guarded by
  that checksum can still succeed.
- One gate, not one per path, so unrelated mutations wait too. That is for correctness, not
  throughput. Reads (`read_file`, `read_multiple_files`, `list_directory`, `get_file_info`,
  `search_files`), operations and settings never take it.
- The gate belongs to the blocking worker once the change starts, so a caller that goes away
  cannot let another mutation in half way. The broker answers each local connection in a task
  of its own, so neither a client that hangs up nor an MCP cancellation withdraws a request
  the broker already has; only the broker's shutdown does.
- **`mutation_busy`.** A local client (`devagotchi mcp`, and the machine link that carries a
  hub's calls) waits 5 s for a file tool's answer (`devagotchi_ipc::IO_TIMEOUT`) and then
  reports `ipc_timeout`. A mutation that has not got the gate within 3 s is refused with
  `mutation_busy` and has changed nothing, so a queued change never lands after that IPC
  deadline. Try it again. A change that got the gate but runs past the deadline by itself (a
  very large file, a slow disk) still lands; after `ipc_timeout`, read the file before
  assuming it did not. At most 8 mutations wait at once; one more is refused `mutation_busy`
  at once, so queued changes (with the 16 held `operation_wait`s) never take all of the
  broker's 32 local connections.
- **`file_busy`.** Windows replaces, renames or removes a file only when every handle open on
  it shares deletion. A whole-file change closes its own handle on the target before it
  renames onto it; another program (a scanner, the indexer, an editor) can still hold the file
  for a moment, so the rename, the removal or the move is tried again for up to 688 ms
  (`engine/machine-engine/src/files/busy.rs`, each retry a `retried` line in the broker's
  log). One still held after that is refused `file_busy`; a refused replace, delete or move
  has changed nothing, so try it again.
  A refusal names what failed (`may not read`, `refused to replace`, `could not delete`), and
  `permission_denied` is kept for the account's rights and a read-only file.
- **MCP cancellation does not withdraw a change.** An MCP client that cancels a file call
  (through `devagotchi mcp` or a hub) gets `request_cancelled`: only that adapter stops
  waiting, and the request it already sent goes on in the broker. A change cancelled while it
  was queued still gets the gate if it frees within 3 s, and then lands after its client
  stopped waiting, with no answer to anyone. After `request_cancelled`, read the file before
  assuming the change did not happen.
- Limits: this is not a filesystem-wide compare-and-swap. External editors, commands the
  broker runs, and a second broker do not take the gate. Reads can see a move or an append
  half done. A change made through a hub's grant has a retry identity and a receipt in the
  machine journal, so a retry returns the first answer; a local change through `devagotchi
  mcp` has neither. There is no rollback. Whole-file replacement is by rename; a create on a
  filesystem without hard links (FAT32, exFAT, some network and Android storage) writes the
  new file in place. Under a hub grant a move never overwrites: delete the destination with
  its own `expected_sha256` first.

Checked by `broker/tests/file_mutations.rs` (gate coverage, reads and queries not gated,
cancellation before and during a change, release after an error or panic, `mutation_busy`
before the client's deadline and past the queue cap) and by `tests/file_mutation_concurrency.py`: a broker and two
`devagotchi mcp` adapters race barrier-released pairs over ten scenarios and check both answers
and the bytes on disk. It passes when every check holds and every scenario overlapped at least
once; how many pairs overlapped is a measurement. CI's e2e job runs it on every OS in the matrix.

## What Devagotchi has that this list does not

`run` (one call), `operation_get`, `operation_wait`, `operation_resize`, `read_image`,
`read_url` as its own tool, and `broker_capabilities`. Through a hub: `whoami`, `machines`,
`machine_add`, `machine_update`, `machine_inspect`, plus the board, connections and kernel
tools, which are not a desktop shell.

## Readiness

Desktop Commander's remote device shows `online` only while its channel is joined and its
local MCP child is alive ([teardown 3.5](../../../docs/desktop-commander-teardown.md),
`src/remote-device/remote-channel.ts:627-679`). Devagotchi's `machines` says `online` only
when a linked machine's broker answers the cheap capability probe within 2 seconds
(`engine/hub/src/machines/readiness/mod.rs`); with its link connected and its broker silent it
says `link_up_broker_silent`, with a note and a `next`. What the broker can do is a separate
call: `machine_inspect` through a hub, `broker_capabilities` through `devagotchi mcp`. It asks
the broker itself, waits at most 3 seconds (`inspection_timeout`: readiness unknown), and
returns its build, OS, policy and the requests it answers under that policy, with no paths or
grants.

| Capability | Devagotchi | Conformance case |
|---|---|---|
| Is the machine there and answering | `machines` (link), then `machine_inspect` / `broker_capabilities` (broker) | `tests/adapter_probe.py` (granted and account brokers); `tests/hub_probe.py` through `tests/e2e.py` (granted, account, unknown, not enrolled, offline, revoked, a stopped broker behind a live link, and after it restarts); `engine/hub/src/machines/tests/inspect.rs` (each outcome audited) |

## Not in this document's work

Search sessions (`search_start`, `search_read`, `search_stop`, `search_list`, increment
312) hold a search in the broker; `search_files` stays stateless. PDF is built for `devagotchi mcp`
(DOC2) and through a hub (DOC5), Excel (DOC3) and Word (DOC4) likewise, under
[the documents plan](../../archive/machine-engine/documents.md). On a hub with its own accounts, search
sessions (the parity plan, P13), the PDF tools (DOC6), the Excel tools (DOC3) and the Word
tools (DOC4) are admitted through account access, and `read_file` reads documents itself
(DOC7).
