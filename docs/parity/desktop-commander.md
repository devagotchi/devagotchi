# Desktop Commander parity, proven live

Plan: [launch-ui.md](../../.ai/ui/plans/launch-ui.md), L17. Desktop Commander's tools and its
users' top complaints, with sources, are in
[launch-ui-research.md](../../.ai/ui/research/2026-12-12-launch-ui.md).

## The run

| | |
|---|---|
| When | 2026-12-12, 23:57 to 00:01 UTC |
| Client | Claude, as the person, through app.devagotchi.com (build `main-0224084`) |
| Machine | the operator's laptop: Windows 11, PowerShell 5.1, exec policy `account` |
| Setup | none: no grant asked for, no agent registered (#384) |
| Workspace | `l17-proof` |

Every row below is a real call and its real answer.

## Desktop Commander's tools and ours

| Desktop Commander | Devagotchi | Live result |
|---|---|---|
| `start_process` (a command) | `run` | `hostname` answered the laptop's own name, exit 0 |
| `start_process`, `interact_with_process`, `read_process_output` | `operation_start` (interactive, terminal), `operation_input`, `operation_read`, `operation_wait` | Python 3.11 REPL: typed `print("parity", 6*7)`, read back `parity 42` |
| a command past the client's request timeout (complaint #19) | `operation_start`, `operation_wait` | `ping -n 75` ran 75 s and ended exit 0, the client never holding a request open |
| `force_terminate` | `operation_cancel` | the REPL's job ended; its state settled |
| `list_sessions` | `operation_list` | this conversation's jobs, newest first, each with its state |
| `list_processes` | `list_processes` | the pings listed, each tied to the job that started it |
| `kill_process` | `kill_process` | a detached ping (PID 61728) ended |
| `create_directory` | `create_directory` | `l17-proof/docs` made |
| `write_file` | `write_file` | written; its SHA-256 returned for a guarded next write |
| `read_file` | `read_file` | the text read back exactly, with its SHA-256 |
| `edit_block` | `edit_file` | one exact replacement; the new SHA-256 returned |
| `get_file_info` | `get_file_info` | size, times, line count (8), whole-file SHA-256 |
| `list_directory` | `list_directory` | depth 1: the folder, its two files and their sizes |
| `move_file` | `move_file` | renamed, guarded by the source's SHA-256 |
| (none) | `file_copy` | copied in 133 ms, SHA-256 checked |
| (none) | `delete_file` | deleted only because the SHA-256 still matched |
| `read_multiple_files` | `read_multiple_files` | **refused, `grant_required`**; fixed in this change (below) |
| `start_search` (contents) | `search_files` | 1 match, `line two: ALPHA` |
| `start_search`, `get_more_search_results` | `search_start`, `search_read` | found `docs/report.md` by name |
| `write_pdf` (from markdown) | `write_pdf` | 1 page, 16,980 bytes, with a table and a list |
| `read_file` on a PDF | `read_pdf` | each page's text, plus page 1 drawn to an 800 × 1132 PNG |
| `write_pdf` (edit) | `edit_pdf` | inserted a page from markdown and rotated it: 2 pages |
| `read_file` on an image | `read_image` | **refused, `grant_required`**; fixed in this change (below) |
| `write_file` on .docx | `write_docx` | real Word headings, lists and a table |
| `read_file` on .docx | `read_docx` | the body's XML, which edits match |
| `edit_block` on .docx | `edit_docx` | `Status: draft` became `Status: proven live`; every other part kept byte for byte |
| `write_file` on .xlsx | `write_xlsx` | 11 cells and a formula |
| `edit_block` on .xlsx | `edit_xlsx` | a row added, the total's formula moved to `=SUM(B2:B4)` |
| `read_file` on .xlsx | `read_xlsx` | the cells as CSV, plus the formula text |
| `read_file` on a URL | `read_url` | `https://example.com/`: 200, `text/html` |
| `get_config` | `get_config` | OS, shells (PowerShell, cmd, bash), the workspace and the limits |
| `get_usage_stats` | `get_usage_stats` | calls per tool and machine, failures by code, and the cost of each |
| `get_recent_tool_calls` | `get_recent_tool_calls` | the last calls, with arguments and output |

## What the run found, and the fix

`read_multiple_files` and `read_image` were refused with `grant_required`, where every other tool
reached the person's own machine as them.

**The cause.** These two open a grant-based file session (`file_session_for_route`), and that
opener did not know the case #384 added: a person on their own machine.

**The fix.** The opener now returns no session for that person, so the call reaches the machine
directly, as `call` sends every other tool. Registered agents, keys, organisations and other
people's machines still need grants.

`tests/file_access_journey.py` now checks `read_multiple_files` for the person's own client.

## Complaints, answered or not

| Complaint (issue) | Shown in this run |
|---|---|
| Request timeouts (#19); polling (#101) | a 75 s job ended on its own; `operation_wait` answered when it changed |
| Allowed paths (#7); denials without detail (#873) | none of it needed on the person's own machine; the two refusals found named their code and are fixed |
| Command blocklist bypass and parser false positives (#24, #731, #795, #822, #1061) | PowerShell ran at once, with no command parsing in the way |
| Tool descriptions too long (#266) | the tool list is under a byte budget, tightened in #400 |
| Rollback (#22) | not addressed: no undo yet |

## Not yet proven

- A Linux or macOS machine.
- Root steps.
- A second account's isolation (L18).
- The same run on the newer build, once it is live.
