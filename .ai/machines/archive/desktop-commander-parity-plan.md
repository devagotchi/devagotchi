---
status: superseded
category: machines
type: plan
updated: 2026-12-06
---

# Desktop Commander parity: every capability working, traced, and better written

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-16, shippin channel: pre-release, no baseline; map every
  Desktop Commander capability against Devagotchi with evidence, make each one work as intended
  and better written, with traces that say why a run failed (".py files not properly
  associated for running"), then make the code canonical. No CI work, no PR stacks.
- PR: not_created (lands on main as each stage works)
- Branch / baseline: `increment-179/desktop-commander-parity` from `main` at `5104f35`
- Objective: an agent can do through Devagotchi everything it does through Desktop Commander,
  on every machine a person connects (Linux, macOS and Windows, x64 and Arm64; corrected
  2026-12-04, it said Linux and Windows), locally (`devagotchi mcp`) and through a hub on
  Linux, each tool behaving as that system does, and every failure says why.
- Non-goals: `agenticff` (another session owns it); the kernel move (parked on
  `increment-178/kernel`, step 3).

## The gate (operator, 2026-12-04)

The operator's documentation was only half used: the teardown
([desktop-commander-teardown.md](../research/2026-11-03-desktop-commander-teardown.md)) became the tool
map below, but the complaint ledger and the operator's own lessons
([desktop-commander-user-evidence.md](../research/2026-10-17-desktop-commander-user-evidence.md), §1 to
§11) were linked from no plan row or test, and their acceptances were never run. This table is
the one checklist. A row is done only when its proof has run on every machine kind: Linux x64
and Arm64 (Lx, La), Windows x64 and Arm64 (Wx, Wa), macOS Apple silicon and Intel (Ma, Mi).
"Proven" names what CI shows passing through a hub: on 2fb86447 for Lx La Wx, and on B12's first run (47401707989, 2026-12-04) for every kind.

### A. Desktop Commander's offering (teardown §1.3)

| # | Capability | Devagotchi | Proven through a hub | Open |
|---|---|---|---|---|
| A1 | Files: read, read many, write, create directory, list, move, info, `edit_block` | `read_file`, `read_multiple_files`, `write_file`, `create_directory`, `list_directory`, `move_file`, `delete_file`, `get_file_info`, `edit_file` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989); the account file journey on Lx La Wx Wa | The account file journey on Ma Mi (its work folder under macOS's symbolic-linked /var, fixed in B12) |
| A2 | Documents: PDF, Excel, Word, images | `read_pdf`, `write_pdf`, `edit_pdf`, `read_xlsx`, `write_xlsx`, `edit_xlsx`, `read_docx`, `write_docx`, `edit_docx`, `read_image`, `read_file` on a document | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989) | none |
| A3 | Search sessions | `search_start`, `search_read`, `search_stop`, `search_list`, `search_files` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989) | none |
| A4 | Processes and terminal sessions | `run`, `operation_start`, `operation_read`, `operation_wait`, `operation_input`, `operation_cancel`, `operation_list` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989); the shell per process and `default_shell` on every kind (#342, run 47448289814) | none |
| A5 | The machine's processes | `list_processes`, `kill_process` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989) | none |
| A6 | Configuration | `get_config`, `set_config_value` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989); the shell per process and `default_shell` on every kind (#342, run 47448289814) | none |
| A7 | History | `get_usage_stats`, `get_recent_tool_calls` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989) | none |
| A8 | A URL read (`read_file` with `isUrl`) | `read_url` | all six kinds (hub_probe through `tests/e2e.py`, run 47401707989) | none |
| A9 | Feedback (`give_feedback_to_desktop_commander`) | `give_feedback`, the same action as the `/feedback` page (`feedback_get`): a summary the person edits (the hub's build, its machines by platform, their own calls for 7 days), opened at the owner's `feedback.address` (default the site's GitHub issues, or an email or web form); the tool and the hub send nothing (operator D5, 2026-12-04) | hub tests (`feedback::tests`: the person's own draft over HTTP and MCP, the owner's address, refusals); UI tests (`FeedbackView`, 11) | the e2e matrix ([telemetry-and-feedback.md](../../ops/archive/telemetry-and-feedback.md) T7) |
| A10 | Views in the chat: file preview with a markdown editor, config editor (MCP Apps and OpenAI Apps SDK keys; `track_ui_event`) | none | none | After the action groundwork, built on actions (operator D4, 2026-12-04; factory flow F2 to F7); plugins G3 |
| A11 | Telemetry (`telemetryEnabled`, `capture`) | `ops::telemetry`: the hub alone sends one anonymous report a day (a random id per report, counts and codes, never content), part of the free edition, turned off only at deploy; today's report and every send on `/admin/telemetry`; nothing in the first 24 hours, at install, or to say it was turned off; the plugin counted through the hub | hub tests (`ops::telemetry::tests`, 14) | the e2e matrix (T6); receiver location, GDPR and licence for the operator and counsel ([telemetry-and-feedback.md](../../ops/archive/telemetry-and-feedback.md) Q1 to Q3) |

### B. What Desktop Commander's users complained of (ledger §1 to §9)

Each row's acceptance is the ledger's own "Measurable acceptance"; none has been run.

| # | Complaint | Devagotchi's answer today | Proof today | Open |
|---|---|---|---|---|
| B1 | Startup and installation eat the host's connection budget (§1) | The installer is separate from launch; the broker needs no network to be ready; `devagotchi diag check` | Install checks on Lx La Wx Ma (CI), Wa without a hub until B12 | 30 cold and 30 warm starts per host, optional network blocked, an interrupted update |
| B2 | Session changes lose ownership (§2) | The broker owns operations, not the MCP connection; idempotency keys; output cursors; uncertain after a broker crash | Broker tests; `tests/retry_lifecycle.py`, now on every e2e leg (it was run by no workflow): a real broker and real MCP adapters through 4,097 retirements, 100 clients gone and back mid-job (the job runs on, its output read on from the cursor with no line lost or repeated, a retry the same operation and one effect), an unread answer and a broker restart, and a crash after an effect left unknown and never run again | Logs telling a received-but-refused request from an accepted one are shown (`refused` and `admitted` lines) but not asserted |
| B3 | Windows execution depends on the host's environment (§3) | Explicit executable and argv, the program resolved by `launch/` (PATHEXT), the account's environment with `SystemRoot` kept | Resolver tests on Windows; Wx through a hub | Shell choice B12 (2); Wa Ma Mi B12 (1); the packaged app in real AI clients on each host |
| B4 | What a client shows differs from what was returned (§4) | One contract per tool, unknown fields refused, byte-bounded pages, one JSON text block per answer (TOK2) | MCP protocol tests; the MCP SDK and Codex on Lx | A client matrix (Claude Desktop, claude.ai, ChatGPT, VS Code) on the same fixtures; text stays complete when views come (B12 (3)) |
| B5 | Reads leave Windows files locked (§5) | Each change closes its handle before replacing; `file_busy` retries up to 688 ms | File tests on Windows; `broker/tests/read_handles.rs` (Windows, in core on x64 and Arm64): in one broker, 1,000 bounded, whole, line-page, checksum, content-search and refused reads, each followed at once by an open that shares nothing (refused while any handle on the file is open, in any process) and an atomic replace; CRLF kept. A control holding one handle fails at the first cycle | Cancelled reads (an MCP cancel mid-read) are not in it |
| B6 | "Online" while nothing can run (§6) | A machine is online only while its broker answers (B7, increment 334); `machine_inspect` | Hub tests | Fault injection: worker death, stale presence, partition, clock skew |
| B7 | Devices, conversations and handles need owners (§7) | Every call names its machine and never falls back; an operation belongs to its caller (`take_over` to move it) | hub_probe refusals; broker caller tests | Two machines and two clients at once, isolated and shared |
| B8 | Unrequested prompts, telemetry and logs (§8) | The broker, the link and the MCP adapter send nothing on their own; the broker's `telemetry_enabled` takes only 0 (telemetry is the hub's, A11); no promotion in answers | `deny.toml` limits which crates may make requests | Capture every outbound request and all protocol output from install to shutdown: zero optional calls and zero browser launches outside the hub's daily report, and none from the hub when telemetry is off |
| B9 | Wrong refusals with no explanation (§9) | No command-text parser: a broker runs by its policy and exact grants; each refusal has a code and what to do next; approvals bound to exact content | Hub and broker tests: an admission whose input changed after approval is `request_conflict` (`machines/access/admission_tests.rs`); a call wider than its grant (another program or argv, path, host, level, capability, environment) is refused (`platform/contracts/src/grants/tests.rs`); a continuation with a changed principal, enrollment or sandbox, or an expired, completed or revoked admission, is refused (`continuation_tests.rs`) | None: there is no command-text parser to give fixtures (a broker runs by policy and exact grants) |

### C. The operator's own lessons (ledger §10, §11, 24 October 2026)

| # | Lesson | State |
|---|---|---|
| C1 | It adds itself to every AI client on the machine | `devagotchi setup` registers Claude Code, Codex and Claude Desktop (install checks). Cursor and Gemini CLI: not. A claude.ai and ChatGPT directory listing: plugins G6, G9 |
| C2 | `machines` first, with live status | Built (increment 12) |
| C3 | Intent verbs; an ungranted program asks for approval | `run`, files, search, interactive operations built; approvals built |
| C4 | Words written for the model | Built; held to the tool-list budget (TOK3) |
| C5 | Windows PCs linked by one command | Built (the join line; install checks on Wx) |
| C6 | An approved root step: the AI asks, the person approves on the phone, it runs and is recorded | Built (increment 357, [root-steps.md](root-steps.md)): `run` with `as_root` asks; the person's phone is told; the step's page (`/machines/root-steps/{id}`) approves it with a passkey assertion made for that step alone, and the hub signs it (Ed25519, its key pinned by the machine); the machine's root helper (`devagotchi root-helper`, installed by `install-devagotchi.sh --root-helper`) runs it once, within ten minutes, believing only that signature. On the account's chain and the helper's journal. Proven by the hub's `machines::root_steps::tests` (the software authenticator, and the helper's own code answering for the machine) and the helper's tests on Linux. Linux only; not yet run on the operator's machine (C12) |
| C7 | Put and get a large file (a 25 MB build) | Built (increment 356): `file_copy` copies a file up to 1 GiB between machines or within one, in one call and one audit line. The hub relays 512 KiB chunks (`file_chunk_read`, `file_chunk_write`, remote file access version 6, the account's grants deciding each one) and hashes every byte it relays; the destination's broker writes a part file and moves it into place only when the last chunk's SHA-256 matches, through `write_file`'s own commit, so the target is the old file or the whole new one. A file there is replaced only with its SHA-256. Proven by `files::chunks::tests` and the hub probe (3 MB, byte for byte, on every OS). A download or upload link for a person's own device is not built yet |
| C8 | A CLI sign-in in a terminal, with its link handed to the person's phone or browser | Built (increment 354): the broker offers the links an interactive command's output asks a person to open, with their codes (`InteractiveView::links`; a URL counts only near words that ask a person to act, a `localhost` one is marked local); `operation_hand_off` sends one, taken from the operation itself and never from the AI, to the person's phone; `/machines/hand-off/{id}` shows its host first, its code, Open, and "I did not ask for this" (audited). Proven by `broker::links` and a real interactive process (`broker::tests::prompts`), `machines::handoff::tests`, and the hub probe on every OS; on a phone, with C12 |
| C9 | `run`: start, wait, output in one call | Built |
| C10 | A long session picks up new tools (`notifications/tools/list_changed`) | Built (increment 352): the hub says `tools.listChanged` at initialize and keeps every open session by account (`mcp::service::Sessions`); turning an app's switches on or off on `/apps` tells that account's sessions, and a site change (offers shown or hidden) tells every session; a restart ends every session, and its client starts a new one and lists again. Proven by `identity::tests::tools_changed` over HTTP (an open stream hears it, the next list holds the new tools); in a real client, with C12 |
| C11 | §10's acceptance: a fresh session asked to "check the disk space on <machine>" uses Devagotchi unprompted | Never run |
| C12 | §11's acceptance: the evening's work through Devagotchi alone, no SSH, no Desktop Commander | Never run; needs C6, C7, C8, C10 |

## Step 1: the map (2026-11-16, run on this commit, Linux)

How it was run: `devagotchi mcp` over stdio against a fresh broker (account policy), about 70
tool calls with a driver script covering the happy path and the failures; then the repository's
`tests/e2e.py` (broker, adapter, hub on a throwaway Postgres 16, machine link enroll, revoke)
passed. Windows was read in code only: no Windows machine was reachable (the hosted hub lists no
machines for the account; Desktop Commander's Windows devices are offline).

### Works, run here

| Desktop Commander | Devagotchi | Evidence |
|---|---|---|
| read_file (offset, length, tail) | read_file | text, line ranges, `start_line: -1` tail, byte offset, binary as base64, clear errors for a missing file or a directory |
| read_multiple_files | read_multiple_files | one read and one per-file error in one answer |
| (image read) | read_image | PNG returned as an image; a text file refused with `not_an_image` |
| write_file (rewrite, append) | write_file | overwrite, create, append, `create_dirs`, base64, SHA-256 guard refuses a stale write |
| edit_block | edit_file | exact match; 0 or several matches refused with the count; `expected_replacements` |
| create_directory, list_directory, move_file, get_file_info | same names | depth, paging cursor, symlink reported with its target, move refuses to replace without `overwrite` |
| start_process, read_process_output, interact_with_process, force_terminate, list_sessions | run, operation_start, operation_wait, operation_read, operation_input, operation_resize, operation_cancel, operation_list | exit codes, `timed_out`, a still-running handoff, Python REPL in a terminal (`print(6*7)`), pipe input, Ctrl-C, cancel with SIGTERM then SIGKILL, another conversation refused without `take_over` |
| (remote devices) | hub routing and machine link | `tests/e2e.py`: E2E PASSED, every file and operation tool through the hub and through an enrolled link |

### Broken, with evidence

1. **A symlinked program runs as the wrong program.** `operation_start` with
   `/root/.cargo/bin/cargo --version` printed "This is the version for the rustup toolchain
   manager". The broker canonicalises the path and spawns the link's target, so the program
   sees `rustup` as its name. `devagotchi start` lists the cargo grant as "rustup" too.
2. **`run` loses the order of its output.** `echo 1; echo 2 >&2; echo 3; echo 4 >&2` returned
   `2 4 1 3`; the tool says "in the order written". stdout and stderr are two pipes.
3. **Nothing runs past five minutes.** `deadline_ms` is capped at 300000 and `run`'s
   `timeout_seconds` at 300; a longer build is killed. Desktop Commander has no such cap.
4. **Scripts are not launched as scripts.** `operation_start` takes only an absolute executable
   (`python3` is refused, no PATH lookup) and refuses a `.py` with "Executable is not an
   executable regular file". On Windows only `.exe` and `.com` pass, and `run` hands a `.py`,
   `.ps1`, `.cmd` or `.bat` line to PowerShell, which opens a `.py` with whatever the file
   association names (an editor on many machines) and captures nothing. Only `.sh` has an
   interpreter route (Git Bash). (Windows: read in code.)
5. **No trace of why a run failed.** After about 70 calls, failures included, `broker.log` holds
   its five start-up lines and nothing else; the broker has no tracing. The reason lives only
   in each operation's `detail` string.

### Half-done

- `edit_file` on a CRLF file: `a\nb` does not match `a\r\nb`; Desktop Commander normalises.
- `~` and relative paths are refused by every file tool and `cwd`; Desktop Commander resolves both.
- `run` cuts long output mid-line. (Fixed in P6.)
- `devagotchi hub serve --help` says it routes "run and operation_start/get/read/cancel"; it
  serves every file tool too. (Fixed in P6.)

### Missing

- Search: file names and file contents (start_search, get_more_search_results, stop_search,
  list_searches). (Built in P7.)
- Processes the broker did not start: list_processes, kill_process. (Built in P8.)
- Settings over MCP: get_config, set_config_value (broker.json is edited by hand). (Built in P8.)
- write_pdf (P10, waiting on the user's choice); read_file from a URL (built in P9 as `read_url`); usage stats and recent tool calls (built in P9).

### Dead code

`cargo check --workspace --all-targets` (desktop app excluded: this container lacks its GTK
libraries): 19 never-used items in `devagotchi-hub` (for example `store::open`,
`machines/link/registry.rs` `reassign_owner` and `issue_owned_code`, `config.rs` `operator`,
`is_operator`, `site.rs` `asset_url`, `hosted_hub`) and an unused import in
`machine-engine/src/execution/platform/linux.rs:449`.

## Step 2: make it work, in this order

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| P1 | Tracing in the broker: one line per operation (admitted, spawned, how the program was resolved, exit or refusal with its reason) to `broker.log`, and the launch reason in every operation's `detail` | a refused file and a missing interpreter each leave a line naming the reason | done: `trace.rs`; `broker.log` shows `refused operation_start ... not_executable` and `program_not_found ... (15 directories searched)`, and `admitted`/`settled` lines with `Launch: ...` |
| P2 | Script launch: resolve a bare program name on PATH (PATHEXT on Windows, Store alias skipped); run `.py` with the Python launcher or python, `.ps1` with PowerShell `-File`, `.cmd`/`.bat` through cmd.exe, `.js` with node, `.sh` with bash; honour `#!`; say which interpreter ran it; never hand a script to the file association | Linux runs here; Windows unit tests on the resolver | done (Linux run; Windows in 14 resolver tests, not run on Windows): `launch/` |
| P3 | Keep the program's own name: spawn the path as found after checking the canonical target, so `cargo` runs cargo | `cargo --version` prints cargo | done: prints `cargo 1.97.0` |
| P4 | `run` in order: one pipe for stdout and stderr | the 1 2 3 4 probe | done: `1\n2\n3\n4\n` |
| P5 | Long jobs: the deadline cap is a day; `run` defaults to an hour | a job past five minutes | done: `deadline_ms` 3600000 accepted, 90000000 refused naming the day cap; a 330 s `run` (see receipts) |
| P6 | Paths: `~` and relative paths in every file tool and `cwd` (one rule, `files/given.rs`); edits that match the file's own line endings; `run` keeps the tail from a whole line | probes | done: `read_file ~/tilde.txt`, `write_file p9/rel.txt` (under the workspace), `cwd: "~"` and `cwd: "p9"` ran there, `~bob/x` refused with the reason; `alpha\nbeta` edited a CRLF file and kept `\r\n`; the 3000-line tail starts at `line-1788` |
| P7 | Search: names and contents, paged, through the broker (`search_files`, `files/search.rs`; gitignore-aware walk, binary and >8 MiB files skipped, stateless cursor, 5 s per page) | probes | done: names skip hidden and gitignored unless `include_ignored`; contents with `glob: *.rs` and one line of context; case-sensitive and regex finds; 34 matches over 4 pages of 10 with none lost or repeated; a bad regex, a missing directory and a forged cursor each refused with the reason, and broker.log traces each as `refused search_files` |
| P8 | Processes and settings (`get_config`, `set_config_value`, `list_processes`, `kill_process`; `broker/settings.rs`, `broker/system.rs`). The workspace, exec policy and grants stay the operator's; the three limits change live and are saved to broker.json; processes only on an `account` broker; never Devagotchi's own processes; a job's root goes to `operation_cancel` | probes | done: get_config named the file, policy, account (`root`, from the OS, not `USER`) and home; `max_concurrent` 4 to 6 applied, was written to broker.json and survived a broker restart; `workspace`, `colour` and 99 refused with the reason; lowering `max_operations` to 5 retired 36 kept jobs to 5 at once; list_processes tagged a job's `bash` and both `sleep`s with its `operation_id`; kill_process refused the job's root (pointing to operation_cancel), the broker and the adapter, stopped a job's child with SIGKILL and an outside `sleep` with SIGTERM (exit -15), and said `process_not_found` for a missing PID; a granted broker refused list_processes; broker.log traces each change, stop and refusal |
| P9 | `read_url` (`broker/system/web.rs`: the machine fetches, so its localhost is reachable; http and https only; paged with `Range`, skipped by hand when a server ignores it; only on an `account` broker), `get_recent_tool_calls` and `get_usage_stats` (shapes in `contracts/history.rs`; through a hub from the audit by subject, migration 0031 indexes it; through `devagotchi mcp` from the connection's last 1000 calls) | probes, e2e | done: read_url read a 55 KB UTF-8 page in 3 pages byte for byte, after a redirect and with a 206 server and a plain 200 server; binary came back as base64; a 404 came back with its body; `file:`, a closed port and a non-address were refused with the reason; HTTPS worked direct and through the container's proxy; a granted broker refused it; broker.log traces each read. Recent calls listed a missing file as `path_not_found`, a still-running `run` as `running`, and two paths as `/etc/hostname and 1 more`; usage tallied per tool and failure. Through the hub only the caller's own machines count as machines (another tenant's name or a board's project never does) |
| P10 | `write_pdf` | probes | built for `devagotchi mcp` with `read_pdf` and `edit_pdf` ([documents.md](documents-plan.md), DOC2; `tests/adapter_documents_probe.py`); through a hub at DOC5. Spec history: [write-pdf.md](write-pdf.md) |
| P12 | Increment 312, the gaps P7 to P9 left: search sessions (`search_start`/`search_read`/`search_stop`/`search_list`, `broker/searches.rs`, bounded 8 held, 4 running, 10000 matches, 5 min idle), prompt detection on interactive operations (`interactive.awaiting_input` and `OperationSummary.awaiting_input`, `broker/prompt.rs`, `operation_wait` answers on it), `set_config_value` for every Desktop Commander key (`SETTING_KEYS`, `ConfigRefusal` with `next`), `get_recent_tool_calls` with `since` and redacted, bounded arguments and output (`interfaces/mcp/src/recent.rs`; the hub's from `ops/audit/details/mod.rs`) | contracts, machine-engine, mcp and hub tests; probes | done locally on Windows: unit and real-broker tests pass; probes written, not run (no Linux e2e here); Postgres hub tests skip locally |
| P13 | Search sessions on a hub with its own accounts: the account access admission (`mcp/callers/files`) admits one file request at a time and holds no session, so `search_start`, `search_read`, `search_stop` and `search_list` refuse there with `not_granted` and point to `search_files`. Admit a held search through account access (an admission per search id, its grant re-checked on every read) | P12 | the four tools work through an account hub on Postgres; the grant revoked mid-search refuses the next read | built with the documents plan's DOC6 (increment 328, local commit): each step is its own admission (`FileOperation::Search*`, remote file access 2); the broker names the session's root to the grant on every `search_read`, `search_stop` and `search_list`, and the session stays its account's. Tests: `engine/hub/src/agenticff/http/tests/access_documents.rs` (Postgres: the four through an account hub, a revoked grant refusing the next read; CI only), `engine/machine-engine/src/broker/tests/remote_files/sessions.rs` (the real broker: the root named, another account refused, a grant interrupted after the start refusing the next read). The held search itself runs on without the grant's authority, as it does locally; what it finds shows only through an admitted read |
| P11 | File changes in order (increment 203, from the Nov 6 copy): one gate per broker for `write_file`, `edit_file`, `create_directory` and `move_file`, from path resolution to the answer, owned by the blocking worker; reads, operations and settings never take it; a wait past 3 s is refused `mutation_busy` with nothing changed, below the local client's 5 s IPC deadline, and at most 8 wait at once; an MCP cancellation (`request_cancelled`) does not withdraw a queued change, which can still land within those 3 s (`broker/files.rs`, contract in [the parity doc](../research/2026-12-05-desktop-commander-gaps.md#mutation-ordering)) | `broker/tests/file_mutations.rs`; `tests/file_mutation_concurrency.py` (two `devagotchi mcp` adapters, ten scenarios; passes when every check holds and every scenario overlapped at least once; the count is a measurement), in CI's e2e job on every OS | done (local; CI not run): on main 219e008 the harness reproduced two same-SHA writes both succeeding; with the gate, 160 of 160 pairs checked, every scenario overlapped (16 of 16 each), on Windows 11 and on Linux (rust:1.99.1-bookworm, after `chmod -R go-w` on the tree copy: the IPC state check refuses group- or world-writable ancestors); the 7 Rust tests pass on Windows, the first 6 also on Linux (before the review fixes); a gate released by the caller, an unbounded wait and no queue cap each fail them |

| P11 | Readiness, as Desktop Commander's device is `online` only while its MCP child is alive ([teardown 3.5](../research/2026-11-03-desktop-commander-teardown.md)): a connected link is not a broker that answers. `broker_capabilities` (wire request, a newtype over `CapabilitiesInput` like `config_get`; `broker/settings.rs`) answers `api_version`, `version`, `os`, `arch`, `exec_policy`, `shell_commands`, `workspace_scope` and `supported_requests` (contracts `REQUEST_METHODS`, less what a `granted` broker always refuses: `config_set`, `process_list`, `process_kill`, `url_read`), no paths, grants, env or secrets; it admits no work, and a closing or faulted broker refuses with `shutting_down` or its fault. Local tool `broker_capabilities`, hub tool `machine_inspect {machine}` through the audited `Hub::call`, both bounded to 3 s (`devagotchi_mcp::capabilities`, `inspection_timeout`). Every "online means usable" wording corrected (hub instructions in `site.json`, the `machines` skill, `mcp/machines.rs`, `mcp/schema.rs`, `mcp/tools/machines.rs`, the landing catalog, docs and llms). Non-goals: no link protocol bump, no protocol-1 admission, no capability cache. Risk, accepted: a machine on an older build cannot parse `broker_capabilities`, and its link ends the session on a frame it does not understand (`runtime/link/src/session/mod.rs`, "hub sent a frame this link does not understand"), so its other in-flight calls fail as `broker_offline`; the stance is main's build-skew hint (`mcp/callers/mod.rs` `outdated`, which names `machine_update`) plus auto-update on connect (`machines/link/serve.rs`), not a gate. Also noted: AGENTS.md still says contracts belong in `contracts/src/lib.rs`; they live in its modules (`system.rs` here), as main already does | contracts, machine-engine, mcp and hub tests; probes | see Fix P11 below |

| P11 (listings) | Readiness in every status (increment 334, B7): `machines`, the person's pages, `/api/v1/me` and the add-a-machine screen's poll report `online` only when a linked machine's broker answers `broker_capabilities` within 2 s (`machines/readiness/`, the probes of several machines at once); a connected link with a silent or refusing broker is `link_up_broker_silent`, with a note and a `next`; a link that drops while asked is `offline`. Local brokers keep their endpoint check. Risk, as P11's: a machine older than P11 cannot read the probe and its link ends; the stance is auto-update on connect | `machines/tests/readiness.rs` (judging, and offline, online and silent on a hosted hub), `machines/tests/add.rs`, `machines/tests/inspect.rs` adapted | implemented on `increment-334/friendly-screens`; the judging test ran on Windows; the hosted-hub tests need Postgres and run only in CI |

## Verification receipts

Step 1 driver and logs: kept outside Git. `tests/e2e.py --bin-dir target/debug` with
`DEVAGOTCHI_HUB_STORAGE_URL=postgres://postgres@127.0.0.1:55432/e2e`: E2E PASSED.

Step 2, fixes P1 to P5 (2026-11-16, Linux, this branch): `cargo test` for machine-engine
(115, including 14 launch tests), mcp (26) and contracts passed; the layout ratchet passed
after splitting `execution/output.rs` and `broker/input.rs` out. Probes through `devagotchi
mcp`: `cargo --version` by name printed cargo's version; `./hello.py a b` ran with
`/usr/bin/python3`; a non-executable `#!/usr/bin/env python3` file ran with python3; `python9`
and `data.xyz` were refused with `program_not_found` and `not_executable`; `run` returned
`1 2 3 4` in order and ran `./hello.py x` through python3. `tests/e2e.py` (hub on Postgres,
link) passed again on this code. Windows: not run (no Windows machine reachable).

Fix P6 (2026-11-16, Linux): machine-engine 118, mcp 26, hub 435 unit tests and the layout
ratchet passed; the P6 probes above ran through `devagotchi mcp`; `tests/e2e.py` passed again.

Fix P7 (2026-11-16, Linux): machine-engine 122, mcp 26, hub 435 unit tests and the layout
ratchet passed; the P7 probes ran through `devagotchi mcp`; `tests/e2e.py` passed with a new hub
check that `search_files` finds a line with its context on an enrolled machine. An older machine
refuses `file_search` as an unknown request, and the hub names `machine_update` for that.

Fix P8 (2026-11-16, Linux): machine-engine 125, mcp 26, hub 435 unit tests and the layout
ratchet passed (broker restart recovery moved to `broker/recover.rs`, API key scopes to
`api_keys/scope.rs`, the hub's machine routers composed in `machines`); the P8 probes ran
through `devagotchi mcp`; `tests/e2e.py` passed with hub checks for get_config, set_config_value,
list_processes and kill_process on an enrolled machine, and a granted broker's refusal. The
execution identity no longer includes the limits (they change live), so a retry key from before
this build is refused as `idempotency_conflict` once. rustfmt now runs on everything P1 to P8
touched, and the generated contract schema and desktop types are current
(`node scripts/generate-contracts.cjs --check`).

Fix P9 (2026-11-16, Linux): machine-engine 125, mcp 27, contracts 5, hub 436 unit tests (on
Postgres) and the layout ratchet passed; the P9 probes ran through `devagotchi mcp`;
`tests/e2e.py` passed with hub checks that read_url reads the machine's localhost page by page,
that a granted broker refuses it, and that get_recent_tool_calls and get_usage_stats show the
caller's own calls. Splits for the size cap: `operation_read` to `broker/output.rs`, the AI
capture types to `contracts/ai.rs`, three hosted-account tests to `tenancy/tests/accounts.rs`,
and `machine_names` (what whoami lists) to `tenancy/machines.rs`.

Retry lifecycle (increment 202, branch `increment-202/retry-history` from `main` at `219e008`,
2026-11-18, Windows): the Nov 6 retry work, ported to `engine/machine-engine` without its
legacy pieces (contract [DG-RETRY-1](../patterns/retry-lifecycle.md)). A retired key is a
permanent tombstone: the 4096 prune is gone and triggers refuse any delete, update or replace
of one. The grant list left the execution identity too (the limits left it in P8), so, as in
P8, retrying a key admitted before this build is `idempotency_conflict`; grants and cwd are
still checked live on every start. A refused start (`concurrency_limit_reached`,
`operation_limit_reached`) retires nothing; a smaller `max_operations` after a restart retires
down to it on the next start; `set_config_value` saves before it applies (`config_not_saved`
otherwise) and returns a journal error while retiring instead of ignoring it. Retirement moved
to `broker/history.rs` (broker.rs 1202 -> 1164 lines in the ratchet). Not ported: the pre-v2
replay, its `legacy_config_identity` and `v2:` prefix, and the harness's baseline mode
(.ai/product/archive/product-and-platform-plan.md S08 resolved as alpha). Evidence (Windows 11, this
branch): `cargo test -p devagotchi-machine-engine` 99 passed, with four new tests in
`broker/tests/retry.rs` and `journal::tests::retry_evidence_is_permanent_and_immutable`, all
five of which fail against `main`'s broker, settings and journal; the layout ratchet passed;
`tests/retry_lifecycle.py` (ported, baseline mode dropped) passed the full gate with 4097 real
retirements through `devagotchi broker run` and `devagotchi mcp` (4119 child effects, each
once) and `--quick` on the final build; `tests/e2e.py --no-hub` passed. Linux and the hub e2e
were not run for this increment, and the harness is not wired into CI. The full 4097 gate ran
on the binary built before the last `set_config_value` edit; only `--quick` ran on the final
one. Review fix: the contract said an older build fails every retirement on a journal this
build opened; it retires normally below 4096 tombstones and fails only once a prune would
forget one, now stated and tested (`journal::tests::a_pruning_build_fails_only_once_it_would_forget_a_key`).
After it, `cargo test -p devagotchi-machine-engine` 100 passed, and with `main`'s
`journal.rs`, `broker.rs` and `broker/settings.rs` swapped in, those six tests failed (94
passed) before the branch's files were restored.

Fix P11 (2026-11-18, Windows 11 and Linux in Docker): machine-engine 100 unit tests (Windows; 6 new
in `broker/tests/file_mutations.rs`, which also pass on Linux), ipc 4 and the layout ratchet
(`broker.rs` lowered to 1194: the broker.json defaults moved to `broker/settings.rs`) passed.
Two deliberate breaks were each caught: dropping the gate in the caller instead of the worker
failed `cancelled_caller_cannot_release_a_running_mutation`, and an hour-long gate wait failed
`a_mutation_that_waits_past_the_bound_is_refused_and_never_lands`. `tests/file_mutation_concurrency.py`
`--expect-race` on a build of 219e008 reproduced the lost update on its first pair, and the normal
mode failed on that build at its first pair (two winners); on this code it printed PASS with 160
pairs on Windows and on Linux. The Linux run (rust:1.99.1-bookworm, a copy of the tree) first
failed twice with "State directory has an untrusted or symbolic-link ancestor" and passed after
`chmod -R go-w` on the copy (`platform/ipc/src/unix.rs` refuses group- or world-writable
ancestors of the broker's state). Receipts: [verification](../../../tests/verification/README.md#file-mutation-ordering-increment-203)
(Windows; the Linux receipt is kept outside Git). CI has not run the new step yet; it uses
`--work-root target` inside the checkout.

Fix P11 review (2026-11-18, Windows 11 only): the "never lands late" promise now covers only
the IPC deadline (`ipc_timeout`), and the module docs, the parity doc and the CHANGELOG say
that an MCP cancellation (`request_cancelled`, from `devagotchi mcp` or a hub) does not
withdraw a queued change, which the Nov 6 copy had documented. At most 8 mutations queue
(`MAX_QUEUED_MUTATIONS`; one more is refused `mutation_busy` at once), so queued changes and
the 16 held waits never take all 32 broker connections. `mutation()` names every request
variant. machine-engine 101 unit tests passed (7 in `broker/tests/file_mutations.rs`, one new
for the queue cap) and the layout ratchet passed. Three deliberate breaks were each caught by
exactly one test: the guard kept in the caller failed
`cancelled_caller_cannot_release_a_running_mutation`, an hour-long gate wait failed
`a_mutation_that_waits_past_the_bound_is_refused_and_never_lands` at its 10 s outer timeout,
and skipping the queue cap failed `a_mutation_past_the_queue_cap_is_refused_at_once`. The
harness now records `--source-commit`; its gated receipt is a fresh run on a build of 767ed7b
(PASS, 160 pairs, 16 of 16 overlapping in each scenario). Linux was not re-run for this pass.

Fix P11 (2026-11-18, Windows, branch `increment-204/machine-inspect` from `main` at `219e008`):
contracts 8, machine-engine 96, mcp 30 unit tests passed; hub 455 on the test Postgres, with
three tests failing once under parallel load (a connection reset by the shared Postgres, and a
board page) that passed alone, `machines/tests/inspect.rs` and the link test among the passes;
the layout ratchet passed (broker.rs 1199 after `no_caller` moved to `broker/input.rs`);
`node scripts/generate-contracts.cjs --check` current after regenerating all three artifacts.
`tests/e2e.py` on Windows against a throwaway Postgres: E2E PASSED. `broker_capabilities`
through `devagotchi mcp` described both brokers (the granted one without `config_set`,
`process_list`, `process_kill`, `url_read`) and changed no operation; `machine_inspect` answered
for the granted and account brokers, refused an unknown machine, said `not_enrolled`,
`broker_offline` and `device_revoked` with the link, and with the broker stopped behind a live
link said `ipc_io` in 0.3 s while `machines` still said `online`; after the broker restarted on
its state (same endpoint) it answered again. Linux: not run on this branch.

Seen once: right after the broker was killed, `devagotchi mcp` reported "your broker is running
but did not answer within 20 s" while the old one was still shutting down; the next start worked.

## Delivery

Implementation: map, and fixes P1 to P9 and P11. Validation: P1 to P9 run here on Linux,
Windows not run; P11 run on Windows 11 and on Linux in Docker.
Push: P1 to P9 on increment-179/desktop-commander-parity, and main fast-forwarded to it after
each fix; P11 on `increment-203/file-mutation-order`.
PR: none for P1 to P9 (no PR ceremony, by the user's instruction). Main: P1 to P9 are on
main; P11 reaches main when its branch merges.
**DELIVERY INCOMPLETE: P10 (write_pdf, waiting on a choice) and step 3 remain**
