# Devagotchi

**Your AI, at home in your workspace.**

Devagotchi is the central point for a solo developer: a self-hosted Desktop Commander that
lets Claude, ChatGPT and Codex run commands, files and processes on your own machines through
your own hub, plus AgenticFF (a ticket board your AI agents share, with approvals), an Android
phone app, and plugins. The hub runs on Linux (x86_64, arm64); machines run on Windows and
Linux, and on macOS (Apple silicon and Intel), whose support is built and is proven only by CI's
macOS runners so far. It is alpha: pre-release.

**[docs/product.md](docs/product.md) is the one description of what is being built and what
works today, with the evidence for each.** Where another document disagrees, it holds.

## Prerelease status

What is being built, and what works today, feature by feature with its proof:
[docs/product.md](docs/product.md). What is next, in order: [the work order](.ai/poam.md). The
earlier delivery roadmap and the oldest-first source plan are finished: they stay in `.ai/product/plans/`, marked with
what replaced them.
The prerelease is not yet complete.

## Install: one line, for you or your AI

Tell your AI "install Devagotchi from github.com/devagotchi/devagotchi", or paste the line
for your system into a terminal. It installs Devagotchi for your user (no administrator rights),
starts your broker now and with the computer, then runs `devagotchi setup`, which gives every AI
client it finds (Claude Code, Codex, Claude Desktop) an MCP server named `devagotchi`. No
account, nothing to start by hand.

> The first release is **v0.1.0**. The operator re-cuts that tag at the release commit
> on `main`. The notes are under Unreleased in [CHANGELOG.md](CHANGELOG.md). `Cargo.toml`
> stays `0.1.0`. This repository does not create, move, or delete the tag. Until that
> re-cut, building from source is how you run what is on `main`
> ([Linux](#build-the-linux-core), [Windows](#build-and-run-on-windows)). Clone with
> submodules (`git clone --recurse-submodules`), or `cargo build` cannot see AgenticFF.

Linux (x86_64, ARM64; glibc 2.35 or later, e.g. Ubuntu 22.04, Debian 12) or macOS (Apple
silicon, Intel), in a terminal:

```sh
curl -fsSL https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.sh | sh
```

Windows (x64, ARM64), in PowerShell:

```powershell
irm https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.ps1 | iex
```

Each line fetches our installer from the latest release; the installer fetches the archive for
your machine from that same release and checks it against the release's `SHA256SUMS` before
installing anything. A failed download or check stops it before anything is installed or set
up. Restart any AI client that was open. On a Mac the same line hands over to the macOS
installer (`install-devagotchi-macos.sh` from the same release, checked the same way). A server
for a dedicated account, a hub, or a machine joining a hub: see
[deploy/linux](deploy/linux/README.md) and the hub's own `/add` line.

**Another MCP client** (Cursor, VS Code, Windsurf…): `setup` prints the server's full path
first (`Devagotchi MCP server: <path> mcp`); give your client a stdio server with that
absolute path as its command and `mcp` as its argument. A client does not expand `~` or
`%USERPROFILE%`. Run `devagotchi setup` again once you have installed an AI client: the line
says so when it found none.

**What it changes**, which an AI doing this for someone should tell them before running it:
- the program: Linux and macOS `~/.local/share/devagotchi/versions/<version>`, with
  `~/.local/share/devagotchi/current` pointing at it and `devagotchi` linked on `~/.local/bin`
  (the installer says when that is not on your `PATH`); Windows
  `%LOCALAPPDATA%\Devagotchi\versions\<version>`, with `current` beside it;
- your broker, which starts now and with the computer: Linux, as systemd user services
  (`devagotchi-broker`, and a path unit that applies updates a hub asks for), from boot where
  the system lets a user's services linger, else at login; macOS, as LaunchAgents in
  `~/Library/LaunchAgents` (`com.devagotchi.broker`, and `com.devagotchi.update`, which applies
  updates a hub asks for), loaded now and at every login, logs in `~/Library/Logs/devagotchi`;
  Windows, an entry in your user's
  Run key (`HKCU\...\Run`, "Devagotchi Broker") and the user variables
  `DEVAGOTCHI_STATE_DIR` and `DEVAGOTCHI_BROKER_CONFIG`. Its config and state are in
  `~/.config/devagotchi` and `~/.local/state/devagotchi` (Windows `%LOCALAPPDATA%\Devagotchi`).
  It runs what your account can: shell commands, any program, and files anywhere you can
  reach. So an AI client with Devagotchi can do whatever your account can, including
  administrator rights when you install from an elevated (Run as administrator) window. To
  narrow it to the developer tools it found on your `PATH`, inside its workspace, set
  `"exec_policy": "granted"` in `broker.json` and restart the broker;
- the `devagotchi` entry in each AI client's config: Codex's and Claude Desktop's files are
  backed up beside themselves first (`.bak-<time>`), Claude Code's is set with `claude mcp`.

`setup` ends with `Check: Devagotchi answered with N tools` when it works;
`devagotchi setup --help` lists the choices (one client, `--local` or `--hub`).

**To update:** run the line again: it installs the latest release beside the one you have and
moves `current` to it (the old version stays, for a rollback).

**To undo:** Linux, `~/.local/share/devagotchi/libexec/install-devagotchi.sh --uninstall`
(macOS: `sh ~/.local/share/devagotchi/libexec/install-devagotchi.sh --uninstall`);
Windows, download `install-devagotchi.ps1` from the release page and run
`.\install-devagotchi.ps1 -Uninstall` in PowerShell. Both stop the broker and remove what starts it; then
remove the `devagotchi` entries (`claude mcp remove --scope user devagotchi`, the
`[mcp_servers.devagotchi]` table in `~/.codex/config.toml`, `mcpServers.devagotchi` in Claude
Desktop's config) and delete the directories above.

**Checking what you run:** both installers check the archive's SHA-256 against the release's
`SHA256SUMS`. Every release's archives also carry GitHub build attestations: download one from
the release page and run `gh attestation verify <archive> --repo devagotchi/devagotchi` (the
Linux and macOS installers do this themselves when `gh` is installed). The macOS binaries carry
an ad-hoc code signature, not a Developer ID one, and are not notarized: a download with `curl`
is not quarantined, so Gatekeeper does not stop it, but a copy downloaded with a browser is.

## Project status and source preview

The canonical lifecycle is **alpha** ([DG-LIFECYCLE-1](.ai/process/patterns/lifecycle.md)).
Contributors and AI clients start at [AGENTS.md](AGENTS.md).
The [.ai contracts](.ai/README.md) define PR plans, configurable operator autonomy,
private opt-in session capture and explicit production promotion.
`devagotchi ai --help` exposes the native controls; capture is off until authorized.

| Surface | Current status | What its evidence establishes |
|---|---|---|
| Desktop broker, local stdio MCP, and inspector | Linux and Windows broker source; historical Linux verification; lifecycle, journal, and IPC tests on Linux and Windows in [CI](.github/workflows/ci.yml) | The recorded process/protocol/native UI scenarios and the CI test results; no macOS, Windows installer, or named-host certification. |
| Public website and reference HTTP API/MCP | Published as Site version 3; HTTP reference/download verified, MCP enabled with OAuth and installed plugin | Read-only docs, local schemas, capability information, and a labelled graph example; no workstation execution. |
| Custom domain | devagotchi.net added, DNS pending | No verified custom-domain activation is claimed here. |
| Task graphs | Candidate contract and scoped implementation plan | No graph execution engine is implemented in this foundation. |
| Trusted mesh and runtime HTTP API/MCP | Committed direction; proposed contracts and acceptance gates | No public or peer-to-peer workstation runtime endpoint is implemented. |

This directory is the desktop foundation and planning source preview, not a signed product installer. Website/reference-service verification belongs to the existing Site's separate publication receipt and does not extend the original Linux evidence. A public tool schema is documentation; it does not grant access to the documented operation.

**Planning revision, October 17, 2026 UTC** (history: superseded by [docs/product.md](docs/product.md) and [the work order](.ai/poam.md)): the [architecture and growth plan](.ai/product/plans/product-and-platform-plan.md) retained the existing owners, G0–G5 native/scale gates, and immediate P0 reference publication. The [task-graph and mesh contract](.ai/agenticff/plans/task-graph-and-mesh-contract.md) defined proposed task/step/attempt/output/event records, local-to-mesh packets, and failure/authorization semantics. The [performance specification](.ai/engine/plans/performance-and-experience.md) defines proposed budgets and reproducible comparisons; none is an achieved benchmark. The [execution guide](.ai/product/plans/implementation-guide.md) separated public publication from core baseline work.

## Current desktop behavior

- The independently running broker owns admitted jobs. Closing the inspector or MCP connection does not terminate them.
- Every job has a stable operation ID, exact executable and argument vector, working directory, deadline, and durable state.
- Matching retries return the recorded job. Reusing a key with changed inputs is a conflict.
- Each output reader supplies its own cursor. UTF-8 decoding is incremental; raw bytes remain available losslessly. Retention limits produce explicit gaps.
- Cancellation and deadlines supervise the root and its inherited Linux process group. A parent exiting does not abandon children that remain in that group.
- On Windows, the root is created suspended and assigned to a broker-owned Job Object before it runs. Cancellation and deadlines terminate the job and verify that no active process remains in it.
- Restarted brokers preserve unfinished work as `unknown`. They do not replay it or signal a remembered PID.
- The desktop inspector reads the same operations, displays exact command details and live retained output, and can request cancellation.
- The native host validates broker responses against Rust types. Desktop types are generated from the same canonical Rust contracts.

The desktop broker provides the file, search, edit and process tools in the table below, including interactive jobs on a pseudo-terminal (Linux) or a pseudo-console (Windows, ConPTY). It does not yet provide macOS process supervision, signed updates, task-graph execution, a trusted mesh, or runtime HTTP. Those follow the scoped sequence in the [master plan](.ai/product/plans/product-and-platform-plan.md). `write_pdf`, and reading PDF, Excel and DOCX inside the file tools, are not in this tree; the gap list is [.ai/machines/research/2026-12-05-desktop-commander-gaps.md](.ai/machines/research/2026-12-05-desktop-commander-gaps.md). The website/reference publication is a separate workstream and does not wait for a full native release.

## Components

| Component | Source | Responsibility |
|---|---|---|
| Broker | `services/machines/machine-engine/src/broker.rs`, `services/machines/machine-engine/src/journal.rs`, `services/machines/machine-engine/src/service/` | Admission, operation lifecycle, output retention, cancellation, recovery |
| Execution | `services/machines/machine-engine/src/execution.rs`, `services/machines/machine-engine/src/execution/platform/linux.rs`, `services/machines/machine-engine/src/execution/platform/windows.rs` | Process orchestration; spawning, observing, and terminating one root's owned process group or Job Object |
| Local IPC | `services/machines/ipc/src/lib.rs`, `services/machines/ipc/src/unix.rs`, `services/machines/ipc/src/windows.rs`, `services/machines/ipc/src/windows/security.rs` | Private state directory, Unix socket or named pipe, peer UID or SID, instance lock, bounded framed requests |
| MCP adapter | `services/clients/mcp` | Official `rmcp` 3.9.0 stdio transport and the tools in the table below |
| Desktop app | `apps/desktop` | Tauri 2 native host and React/TypeScript inspector |
| Website and public reference service | [`apps/website`](apps/website/README.md) | Product documentation, source download, and read-only HTTP/MCP reference routes |
| AgenticFF | [`agenticff`](services/agenticff/src/lib.rs) | The agents' board: tickets claimed under a lease, worked, noted and handed off, approvals, notes that reach agents; in Postgres (a hub's, or the one `DEVAGOTCHI_BOARD_STORAGE_URL` names for a project's own board), events exported to ClickHouse when there is one. The hub serves it (MCP tools, `board` command line, pages) from `apps/hub/src/agenticff/` |
| Store | [`platform/store`](platform/store/src/lib.rs) | The database the hub and AgenticFF share: Postgres in its own schema with tenant row-level security; retrying transactions; the migrations |
| Contract authority | `platform/contracts/src/lib.rs` | Rust DTOs, strict decoding, generated JSON Schema and TypeScript |
| Verification | `tests`, module tests, `verification` | Real process and protocol checks plus recorded evidence |

The desktop process and MCP adapter both connect to the broker. Neither owns a job's lifetime or silently restarts a job after a lost connection.

As the product grows, graph scheduling extends this broker and journal. A step attempt references its real operation; transport redelivery does not create another attempt. Mesh targets keep their local grants and settlement authority. The website presents public reference material without acquiring either role.

## Build the Linux core

AgenticFF is its own repository ([devagotchi/agenthub](https://github.com/devagotchi/agenthub)), pulled in as a submodule at `agenticff`: clone with `git clone --recurse-submodules`, or run `git submodule update --init` in an existing checkout.

Install the Rust toolchain specified in `rust-toolchain.toml`. Then, from this repository root:

```bash
cargo build --locked --bins
cargo test --locked --lib
```

The account (D22): `devagotchi login` signs in at a hub from any terminal. There is no built-in hub address: pass `--hub`, set `DEVAGOTCHI_HUB`, or reuse the hub the last login saved (it asks when none of those is set). `--issuer` signs in at an OpenID Connect issuer you name. It shows a code and a URL, you approve on any device where you are signed in with a sign-in method configured for that hub, and the tokens land owner-only in `~/.config/devagotchi/account.json` (`whoami` names the account, `logout` revokes). `devagotchi login --local` records the other choice: no account, everything on this machine. `devagotchi start` says which it is until one is on file. An agent reaches the hosted hub as that account with `devagotchi mcp --hub` — the same stdio command, relayed to the hub, the token never in the agent's config. `devagotchi connect` sets that up in Claude Code, Codex and Claude Desktop in one go (each config backed up and written whole), then starts the server once and lists its tools; `--local` points them at this machine's broker instead. A project's board moves to the hub with `devagotchi board bind`: from then on `devagotchi board …` and the hook pack run there as your account, your agents as seats, from every machine you sign in on (`board unbind` goes back).

The quick way: `devagotchi start` runs your broker with no paths to remember — the first run writes `broker.json` (it runs what your account can, `exec_policy` `account`; workspace: your home directory, or `--workspace`; grants, used only if you set `exec_policy` to `granted`: the toolchains found on PATH, plus `--grant`) under `~/.config/devagotchi`, keeps its state under `~/.local/state/devagotchi`, and tells `devagotchi mcp` where to find it. The explicit way, with your own config (`services/machines/config/broker.example.json` as a template; absolute, existing paths; only executables you intend to authorize; the state directory's parent must already exist — the broker creates the state directory with mode `0700` or verifies an existing private directory):

```bash
./target/debug/devagotchi broker run \
  --state-dir /absolute/private/state/devagotchi \
  --config /absolute/path/broker.json
```

The endpoint is `/absolute/private/state/devagotchi/broker.sock`. Run the broker independently of the MCP client. `SIGTERM` or Ctrl-C requests bounded shutdown and cancellation of active owned jobs.

The example config's paths are placeholders, deliberately not broad default grants. The broker loads one workspace and one operator configuration at startup. Configuration errors prevent admission. MCP tools cannot modify grants.

## Build and run on Windows

AgenticFF is its own repository ([devagotchi/agenthub](https://github.com/devagotchi/agenthub)), pulled in as a submodule at `agenticff`: clone with `git clone --recurse-submodules`, or run `git submodule update --init` in an existing checkout.

Install the toolchain from `rust-toolchain.toml` for the MSVC host and the Visual Studio C++ build tools, which compile the bundled SQLite. From the repository root in PowerShell:

```powershell
cargo build --locked --bins
cargo test --locked --lib
```

Use `services/machines/config/broker.windows.example.json` as the template. Grants must name `.exe` or `.com` images. Batch files are interpreted by `cmd.exe`, so grant `cmd.exe` itself when you intend to run scripts. The state directory's parent must exist. The broker creates the state directory owned by your user, with a protected DACL that grants only your user, and refuses an existing directory that inherits other permissions.

```powershell
.\target\debug\devagotchi.exe broker run --state-dir X:\absolute\private\state\devagotchi --config X:\absolute\path\broker.json
```

The ready line names the endpoint: a local named pipe, `\\.\pipe\devagotchi-broker-<digest>`, derived from your user SID and the state directory. Pass it to `devagotchi mcp --socket` and to the desktop app (`devagotchi start` leaves it in `<state>\endpoint` so `devagotchi mcp` needs no flag). The pipe's DACL grants only your user and it rejects remote clients. The broker refuses to start if a pipe with its name already exists, and each end checks that the other runs as your user. Ctrl+C, Ctrl+Break, closing the console, or system shutdown request bounded shutdown and cancellation of active owned jobs.

Each root is created suspended, assigned to a new Job Object, and only then resumed, so neither it nor anything it starts runs outside that job. The job permits no breakaway and terminates its members when the broker's job handle closes, including when the broker exits. Cancellation and deadlines call `TerminateJobObject` and verify that no active process remains. Windows has no general graceful-stop request for arbitrary programs, so there is no grace period. Arguments are encoded with the Microsoft C runtime quoting rules most programs parse; a program with its own command-line parser may read them differently.

## Claude Code, Codex and Grok plugins

This repository is also a plugin marketplace. In Claude Code:
`/plugin marketplace add devagotchi/devagotchi`, then `/plugin install devagotchi@devagotchi`
(the connector and the AgenticFF and machines skills) and, with `devagotchi` on PATH,
`/plugin install devagotchi-agenticff@devagotchi` (board hooks). In Codex:
`codex plugin marketplace add devagotchi/devagotchi`, `codex plugin add devagotchi@devagotchi`,
`codex mcp login devagotchi`. Details, Grok and updates: [plugins/README.md](services/clients/plugins/README.md).

## Connect a local MCP client

One step, no account: `devagotchi setup` gives Claude Code, Codex and Claude Desktop (every one
it finds) an MCP server named `devagotchi`, then starts it once to check it answers. The
server is `devagotchi mcp`, which starts your broker in the background when none is running
(log in `<state>/broker.log`) and finds it after that, so nothing has to be started first and
the broker keeps running when the client closes. Signed in with `devagotchi login`, `setup`
points the clients at your account's hub instead; `--local` or `--hub` choose explicitly.

For clients using an `mcpServers` configuration object, the entry has this shape:

```json
{
  "mcpServers": {
    "devagotchi": {
      "command": "/absolute/path/to/devagotchi/target/debug/devagotchi",
      "args": ["mcp", "--socket", "/absolute/private/state/devagotchi/broker.sock"]
    }
  }
}
```

`"args": ["mcp"]` is enough: it finds your broker, or starts it. On Windows, `command` is the path to `devagotchi.exe` and the `--socket` value is the broker's `\\.\pipe\` endpoint, escaped as `"\\\\.\\pipe\\devagotchi-broker-<digest>"` in JSON.

The exact configuration location and format depend on the selected host. A named desktop client's integration has not yet been certified. The adapter's raw stdio tests cover both `initialize` with protocol `2025-11-25` and discovery/per-request metadata with `2026-07-28`.

Those are historical local-adapter results. The separate Site reference MCP targets an explicitly modern `2026-07-28` profile and requires its own published-route verification; it does not expose the following runtime tools for execution.

| Tool | Effect |
|---|---|
| `run` | Run a command line in one call: start it, wait up to 50 s for the answer (default 30), return the last 16 KiB of its output and its exit code. The command itself runs up to an hour unless you set a shorter or longer limit (a day at most). One still running keeps running and is followed with the operation tools |
| `read_file` | Read a file (text as text, anything else as base64), 8 KiB a call by default and 24 KiB at most: by lines (`start_line`, negative for the last lines, `line_count`; it gives `next_line` and `total_lines`) or by bytes (`offset`, negative for a log's end) |
| `list_directory` | List a directory, up to three levels deep |
| `write_file` | Overwrite (atomically), create or append; returns the SHA-256 to guard the next write |
| `edit_file` | Replace exact text an exact number of times, or change nothing |
| `read_image` | Look at a PNG, JPEG, GIF or WebP up to 3.75 MB and 8000 px a side: it comes back as an image the AI can see, scaled down (never up) to `max_tokens` visual tokens (default 1,568) or `fidelity: high` (4,784), with its size and visual tokens |
| `read_multiple_files` | Read up to 20 files in one call, 64 KiB in all; a file that cannot be read is reported beside the rest |
| `get_file_info` | Kind, size, times, read-only, Unix mode, a link's target, a text file's line count |
| `create_directory` | Make a directory and its missing parents; an existing one is not an error |
| `move_file` | Move or rename on the same filesystem; never replaces without `overwrite`, never a directory |
| `search_files` | Search file names or contents under a directory, one page at a time (`cursor` continues) |
| `read_url` | Read an http or https page from this machine (so its localhost is reachable), one page at a time. An account broker only |
| `get_config` | The broker's workspace, exec policy, grants and limits |
| `broker_capabilities` | Ask the broker itself, within 3 seconds, what it is and which requests it answers under its policy. No paths, grants or secrets; it starts nothing. Through a hub: `machine_inspect` |
| `set_config_value` | Change a live limit (`max_concurrent`, `max_operations`, `output_limit_bytes`) and save it. Workspace and policy stay the operator's |
| `list_processes` | Processes on this machine, on an account broker. A job's processes are tagged with its operation |
| `kill_process` | Stop a process by pid. Refuses the broker and a job's own root (that one is `operation_cancel`) |
| `get_recent_tool_calls` | Recent tool calls on this connection (through a hub: the caller's own audit) |
| `get_usage_stats` | Counts of those calls, by tool and by failure |
| `operation_start` | Admit a command line, or an executable with exact arguments, with a retry key |
| `operation_list` | List the broker's operations, newest first, before and after restarts |
| `operation_wait` | Wait until an operation finishes or prints, without polling |
| `operation_get` | Read the job's observed state and exact request |
| `operation_read` | Read retained output after a caller-owned cursor |
| `operation_cancel` | Stop a job |
| `operation_input` | Type into a job started with `interactive` (a prompt, a REPL, a sign-in): text, then named keys |
| `operation_resize` | Resize an interactive job's terminal |

A machine `online` in the hub's `machines` has its link connected; that does not show its broker answers. `machine_inspect` asks the broker through that link and waits at most 3 seconds: `inspection_timeout` means readiness is unknown, and any other error (`broker_offline`, `ipc_io`, `shutting_down`, ...) is the link's or the broker's own. What it lists is what the broker serves, not a grant: the broker still checks every request.

The hub serves the same tools for every linked machine, each with the machine's name. Every request names who is calling, set by the transport and never by the AI: this machine's own account and the adapter process locally, `hub:<subject>` and the MCP session through a hub. So a hub account reaches only its own account's jobs: `operation_list` shows them (`scope: "mine"`, only this conversation's), and getting, reading, waiting on or cancelling another account's answers `not_found`; only the conversation that started an interactive job types into it (another of the same account takes over with `take_over`), and a machine's link refuses a hub that claims to be anyone but its own accounts. Interactive jobs run on Linux (a pseudo-terminal, or a pipe) and on Windows (a pseudo-console of the job's own, ConPTY, or a pipe). On Windows a program on a pipe cannot be sent Ctrl-C: end its input with `ctrl_d`, cancel it, or start it on a terminal.

Stopping an MCP request only stops waiting for that response. Once admission is committed, reuse the same retry key and request to reconcile a lost reply. A different retry key can start new work.

## Desktop app

The desktop source is in `apps/desktop`. Install the native dependencies in the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), then:

```bash
cd apps/desktop
npm ci
npm run build
DEVAGOTCHI_SOCKET=/absolute/private/state/devagotchi/broker.sock npm run tauri dev
```

The UI does not create grants or start a hidden broker. Its unconfigured, offline, empty, failed, and connected states are explicit. See the desktop README for the exact native build and QA commands. The separate browser fixture is for UI tests only and is not included in the production app.

## Generate contracts

After installing the desktop development dependencies:

```bash
node deploy/scripts/generate-contracts.cjs
node deploy/scripts/generate-contracts.cjs --check
```

The Rust exporter produces one JSON Schema bundle. `json-schema-to-typescript` generates the UI DTOs. The check compares fresh Rust output and generated TypeScript without changing either checked-in artifact. Rust remains responsible for domain bounds and executable grants; JSON Schema generation is not a substitute for that validation or an implemented task-graph engine.

## Run the acceptance checks

These tests create disposable workspaces and launch only their own fixture processes. The Python suites are Linux harnesses; on Windows, `cargo test --locked --lib` runs the shared lifecycle tests plus the Windows IPC and journal tests. Linux local Unix sockets must be available; the boundary suite performs a preflight so an environment that blocks sockets cannot produce misleading passing startup-denial tests.

```bash
python3 -B tests/mcp_smoke.py --output test-results/mcp-smoke.json
python3 -B tests/security_boundary.py --devagotchi target/debug/devagotchi
python3 -B tests/mcp_protocol.py \
  --devagotchi "$PWD/target/debug/devagotchi" \
  --socket /tmp/devagotchi-protocol-unused.sock \
  --output test-results/mcp-protocol.json
```

The smoke test covers real process execution, split Unicode, independent readers, retries/conflicts, reconnect, cancellation, deadlines, output overflow, and restart without re-execution. The boundary tests cover malformed frames, grants, distinct UIDs, socket/state collisions, journal hardlinks, connection saturation, single broker ownership, and children that outlive their root.

## Authority and limits

The local trust boundary is the OS user. A same-user process can use the same private endpoint; this version does not authenticate individual MCP applications separately. Neither the Unix socket nor the named pipe accepts remote clients.

Future authenticated runtime HTTP and trusted peer routing must reuse broker authorization and recorded operation identity. A website login, graph edge, route advertisement, or client-supplied device label cannot widen a workstation grant. An unreachable target or uncertain attempt is not permission to execute the work on another machine.

Executable grants authorize the behavior of that executable as your OS user. Granting Python, a shell, or a similar interpreter grants its ability to run code. A checked working directory is not filesystem or network containment. Stronger restrictions require an actual OS isolation provider.

Output and command arguments can contain sensitive or hostile text. The broker and inspector do not send telemetry, and the journal is stored locally. The hub sends one telemetry report a day of counts and codes, never content, which its owner reads on `/admin/telemetry` and a deploy can turn off ([docs/telemetry.md](docs/telemetry.md)). Connected MCP clients receive tool results and may forward them to their configured model or services. The UI renders output as text. The journal contains exact arguments and retained output, so choose a private local state directory and appropriate retention. Logical output/frame and operation counts are bounded; a strict physical disk quota and a complete denial/audit event chain are later release requirements.

Non-interactive jobs use pipes: the broker clears inherited environment variables and closes stdin. On Windows those jobs keep only `SystemRoot`, which Windows system libraries require. A job started with `interactive` keeps a pseudo-terminal on Linux or a pseudo-console (ConPTY) on Windows and accepts typed text and named keys (`operation_input`, `operation_resize`).

## License

Devagotchi is source-available under the [Functional Source License, Version 1.1, ALv2 Future
License](LICENSE) (FSL-1.1-ALv2), held by AngryVibes LLC. You may use, change and run it for
your own and your organization's use, self-hosted, at no cost, and for non-commercial education
and research, and you may provide professional services to someone who uses it. You may not
make it available to others in a commercial product or service that substitutes for it or for
a product or service AngryVibes LLC offers with it. Each version becomes available under the
Apache License 2.0 two years after it is published.

## Source and release status

The implementation here is a new foundation written from scratch in Rust. It makes no claim of benchmarked superiority over any other project.

The broker, desktop inspector, planning documents, audit evidence, and website source are published in this repository. The initial complete source import is commit [`72ea5db`](https://github.com/devagotchi/devagotchi/commit/72ea5db73e898efa0ebfc8800a531a2df29fe6f7), whose Git tree matches the verified 211-file source snapshot. Website code lives in [`apps/website`](apps/website/README.md) and retains its existing Sites deployment identity. The earlier `404` is preserved in historical audit artifacts; repository access is now verified.

The website is published at https://devagotchi.justsayit.chatgpt.site as version 3, source commit `91bb93c49eb35fa37315973666ce71dbb437a659`. The [publication receipt](tests/verification/website-publication.json) records 12 passing reference-handler checks, successful type checking/build, 13 successful public GET checks, and the deployed MCP OAuth challenge. The MCP plugin is provisioned and installed; its tools did not surface in this chat, so an authenticated named-client call is not claimed. Browser visual QA remained unavailable. `devagotchi.net` is pending DNS validation. Public reference availability does not imply graph/mesh/runtime HTTP implementation, a native installer, or measured superiority.
