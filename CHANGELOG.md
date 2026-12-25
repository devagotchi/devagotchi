# Changelog

Releases are the operator's act: a tag `vX.Y.Z` on `main` runs `.github/workflows/release.yml`
(cargo-dist: archives for x86_64/aarch64 Linux, macOS and Windows, GitHub attestations; our
three installers and `SHA256SUMS` beside them).
The version in `Cargo.toml` is bumped by the operator in the same commit as this file's next
heading. Agents draft the fragments below; they never tag.

## Unreleased

These notes are the `v0.1.0` release. The operator re-cuts that tag at the release commit
(this work on `main`). This file does not create, move, or delete a tag, and `Cargo.toml`
stays `0.1.0`. The earlier tag was not a baseline. `v0.1.0-alpha.1` was never tagged. A
prerelease tag would not move the `:latest` image. The project stage stays alpha
([.ai/project.json](.ai/project.json)); this tag is a public pre-release a solo user can
install, not a production promotion. The gap that is still open is in
[.ai/areas/machine-engine/desktop-commander-gaps.md](.ai/machines/research/2026-12-05-desktop-commander-gaps.md).

### Cloud Admin › Service: the service measured by itself

- **Health**: requests, failures and how long they took (p50, p95, p99) per page and API and per
  AI tool, over the last hour, day or week; the service's six promises over 28 days with the room
  left for failure and the last hour's burn; the database's queries and connections; outside
  services; the hub's memory, CPU and open files (on Linux). Measured by the hub itself and kept in
  its own database (minutes 2 days, hours 35 days): no outside service needed.
- **Errors**: every refusal and failure by its code over time, newest first, each with its request
  id; a search by request id. **A request**: one request's way through the service step by step
  (its AI tool call, each query, each outside call, a machine's hops) and the lines it logged.
- **Diagnostics**: sending to the telemetry provider (level 1, off as it ships), one account
  recorded in full for up to a day (level 2: a person's own Calls switch, or support for a
  customer), the whole hub at debug for up to an hour (level 3); each with who turned it on and
  when it ends, on the service's record. Level 2 is that account's alone now (it was the whole
  hub's). Behind a release flag until it has been looked at; each page by its permission.

### The console's overview (increment 381)

- The operator console opens on **Overview**: customers in, waiting, paid and comped; AI calls
  and failures over 7, 30 or 90 days and how many customers were active; the plan mix; the
  busiest tools across every customer; and the most active customers. Anyone waiting leads to
  the Customers tab. Staff see usage too; changing anything stays an operator's.

### Home: your dashboard, guided (increment 380)

- **Home** (`/home`) is where you land signed in, and first in the app's navigation. Getting
  started is four steps that tick themselves off as you do them: connect your AI, add a
  machine, run a first command, connect a service. The next one is lifted, with its button.
- **Connect your AI** opens a guide: every AI the hub knows (Claude, ChatGPT, Codex, Cursor, VS
  Code and more), grouped by where it runs, then its own steps, with the command or config to
  copy and where the config lives on each system.
- What your AI is doing, as it happens: machines online, calls in the last 24 hours and how
  many succeeded, the AI apps you connected, calls by tool, your machines and where each is,
  and a live feed of each call, read again every five seconds.

### What a hosted edition may ask the hub for billing (increment 379)

- `extensions::HubHandle` lends an edition the person signed in and their tenant, the hub's
  store (for the edition's own tables), its vault (a secret sealed with the hub's own key for one
  name, never answered to a browser) and its plans, with `set_plan` to put a tenant on one as a
  payment does. `Extensions::with_migrations` makes an edition's own tables at start, after the
  hub's, under their own history. The cloud edition's billing (Stripe and PayPal) builds on them.

### The operator console, and the app's navigation (increment 377)

- The app now has navigation: every page shows the domains you may see, built from each
  domain's folder, who is signed in, your account and, for the owner or an operator, the hub's
  settings. The hub's staff alone see **Operator**.
- The operator console (`/tenancy/customers`, `/tenancy/staff`), in the app's design system:
  every customer, those waiting first, with their plan and how it is held; let one in, or put
  them on a plan, comped for a cohort until a day (friends and family). Who is on the staff, a
  one-time staff or operator link to send, and taking a role away. Staff see it all and are told
  a change needs an operator.
- The account page and the role link now lead to the console.

### Staff roles: your own account runs the service (increment 376)

- A hosted hub's staff are accounts holding a role: **operator** (the operator page, its changes
  and the hub's settings) or **staff** (sees the operator page, changes nothing). A role holder
  keeps their own space, as every customer does, and only they see the way to the staff pages
  on their account page.
- The first operator needs no mail and no Google: `devagotchi hub role-link` on the server prints
  a one-time link; open it signed in to your own account (email and password are enough) and
  take the role. Operators make further staff or operator links, and take roles away, in the
  operator page's new Staff section. Each grant and removal is on the hub's event chain.
- Before, only the hub's owner (an identity in `--operators`, which needs a verified email or a
  linked sign-in) reached the operator page, so a hub with password sign-in alone had no way in.

### Comped plans and what everyone uses (increment 362)

- **A paid plan, given free.** On a hosted hub the operator page sets how each person holds
  their plan: standard, comped or paid, with a cohort (`friends-and-family`), a note, and a
  day a comped plan ends. Until then they have everything the plan gives; from that day they
  are on the site's default plan, with nothing to run. Each change is in the tenant's chain.
- **What everyone uses.** A hosted hub that counts (analytics on) meters every MCP call per
  tenant, a day and a tool at a time: calls, failures, data in and out, estimated tokens and
  time. Never what a call said. `/operator/usage` shows it by plan, basis and cohort, by
  tenant and by tool, over 7, 30 or 90 days, and `GET /api/v1/tenancy/usage` answers the same
  for the operator alone (`tenancy_usage_get`, in the UI's generated client). Migration 0055.

### Hosting grouped in its own domain (R4a, R4b1)

- **One seam.** Core asks what a hub that hosts many customers does differently by name, through
  `HubConfig::hosting()` (`tenancy::model::Hosting`), never a bare "is it hosted?" anywhere else;
  the bebop rule `boundary.hosting-through-the-seam` holds it.
- **Grouped by what it is.** The operator's usage (its page, its endpoint and the answer behind
  them) lives in `tenancy::operator`; the endpoint is `tenancy_usage_get` at
  `/api/v1/tenancy/usage`. A single environment's local users (`/admin/users`) are core and live
  in `identity`. Organisations or local users are chosen in one place, `tenancy::web`.
- **One door for a customer's tenant (R4b2).** Every way someone new gets an account and a
  tenant on a hosted hub (connecting an AI with no session, a first sign-in with a provider or a
  password) makes it through `tenancy`'s one door (`tenancy/store.rs`), so the solo build cuts
  hosting there. The operator's analytics page (`/operator/analytics`) lives in `tenancy::web`,
  split by subject (the chart, traffic, the funnel, accounts).

### A username for your hub, and names that are never your email (increment 359)

- **A username of your own.** On a hosted hub, `/account/address` shows the address your AI
  apps connect to and, where your plan gives one, takes a username for it
  (`jesse.hub.devagotchi.com`). A username is one name across every address the hub gives:
  once it is yours, nobody else can have it on any of them.
- **Names the hub keeps, and words it does not allow.** The site's `content/names.json` lists
  the names nobody may take and the words no name may hold. Look-alike letters, accents and
  separators do not hide a word, and a refusal says why.
- **Every name shown is held to that list.** An account's name, the name you are called by and
  an organisation's name are checked when they are set.
- **Your email is never your name.** A sign-in that gives no name leaves your account "Your
  account" until you name it, and the app never greets you by your email. Accounts an email
  named before are renamed.
- Plans may now set `usernames` (`0` for none); a plan card does not list a limit of `0`.

### Every hosted tenant has its own address (increment 358)

- **A hub's address of its own, on a hosted hub.** A hub that lists suffixes
  (`tenancy.domains`, for example `hub.devagotchi.com`) gives every new tenant a friendly random
  name on one of them (`quiet-falcon-17.hub.devagotchi.com`), and names the tenants it already
  had when it next starts.
- **A request on that address is that tenant's.** Its MCP address and discovery are the
  tenant's own; a host nobody holds is refused. Sign-in stays on the hub's own address.
- **A credential works only where it belongs.** A token is good at the address it was issued
  for, and an address takes only its own tenant's credentials. Before this, a token's address
  was checked when it was issued, never when it was used.
- A self-hosted hub with one owner, or a hosted hub with no suffixes, works exactly as before.

### A root step, approved on your phone with a passkey (increment 357)

- **`run` takes `as_root`.** The AI asks; your phone is told which client wants to run a
  command as root on which machine; the step's page shows the exact command, and you approve it
  with a passkey or deny it. It runs once, within ten minutes of your approval, and the next
  call answers its output. Another run is another approval.
- **The machine believes the hub's signature, nothing else.** `install-devagotchi.sh
  --root-helper` (as root, on a machine that joined a hub) adds a small root service that pins
  the hub's key and this machine's name, and runs a step only when the hub signed it for this
  machine, once. Code an AI runs as the broker's account cannot forge one. Linux; Windows and
  macOS later.
- **On the record.** Asked, approved (with the passkey's id), denied, expired and ran are on your
  account's chain; the helper logs every step it starts and ends to its journal.

### Copy a whole file between machines (increment 356)

- **`file_copy`** copies any file up to 1 GiB (a build, an archive, a database dump) from one
  of your machines to another, or within one, in one call. The hub moves it in 512 KiB pieces
  and checks the whole by SHA-256: the destination gets the entire file or nothing, never a
  half-written one, and a file already there is replaced only with its own SHA-256.
- On a hub with accounts each piece is checked against your grants on both machines, like any
  file request (remote file access version 6).
- The tool list is smaller than before it: seven options described twice now say it once.

### A command's sign-in page, sent to your phone (increment 354)

- **CLI sign-ins finish without SSH.** When a command run interactively prints a page to open
  and a code (`gh auth login`, `az login --use-device-code`, `wrangler login`), the operation's
  view lists it, and `operation_hand_off` sends it to your phone. The page shows the site's
  name first, then the code, then Open.
- **Only a link the command printed.** The hub takes it from the operation's own output, never
  from what the AI says, so an AI cannot send you an address of its choosing. A link to the
  machine's own `localhost` is refused with how to sign in by device code instead. "I did not
  ask for this" is on the page and on the record.
- The tool list stays inside its budget, now lowered: the lexicon tools' options were described
  twice.

### A long AI session picks up new tools (increment 352)

- **The hub tells an open session when its tools change** (`notifications/tools/list_changed`,
  announced at initialize as `tools.listChanged`). Turning an app's switches on or off on
  `/apps` tells that app's sessions at once, and the site changing tells every session, so a
  long conversation lists the tools again instead of working from the list it started with
  (Desktop Commander parity C10, from the operator's 24 October session).

### Feedback: from your AI or the hub's page, sent by you (increment 351)

- **`give_feedback`** and the hub's **`/feedback`** page are one action. Both give the
  person a summary they read and edit: the hub's build, its machines by platform, and their own
  calls for 7 days by tool, with how many failed.
- **You send it.** The page's button opens the owner's feedback address with your title, your
  words and the summary: a new GitHub issue by default, an email, or a web form. Neither the
  tool nor the hub sends anything.
- **The owner chooses where it goes** on `/admin` → Data and signals → Feedback. Empty means
  the site's own GitHub issues.

### Telemetry: one anonymous report a day, from the hub alone (increment 350)

- **What is sent.** Once a day the hub sends the project a report of counts and codes: the
  tools called and how they ended, the AI apps and plugin versions that called them, the build,
  and the operating systems and processors of the hub and its machines. Never a command, path,
  file content, name, email or address. Each report has its own random id, so two cannot be
  joined. Every field is listed in [docs/telemetry.md](docs/telemetry.md), and the receiver
  refuses any other.
- **You read it first.** `/admin/telemetry` shows today's report as it would be sent, and every
  report made with what was sent, when, where and the answer. Nothing is sent in a hub's first
  day, at install, at start, or to say it was turned off.
- **Part of the free edition.** It is on by default. A deploy turns it off with
  `DEVAGOTCHI_TELEMETRY=off`; nothing else changes. A development build and a run under CI
  send nothing.
- **Only the hub sends.** Machines' brokers, links and the MCP adapter still make no request of
  their own. The plugin says its version on its own connection (`X-Devagotchi-Plugin`), and a
  machine's link says its platform (`linux-x86_64`), so the hub counts both.
- **No load on the database.** The hub folds new audit lines into each day's counts once an
  hour, by the chain's primary key. Nothing is written on a call's path.

### Connections: apps, email and Vaultix (increment 337)

- **Your apps call your services through the hub.** An app's server code (a Lovable server
  function or Edge Function, any backend) posts a call to `/api/v1/connections/call` with a
  Devagotchi API key. The key reaches only the connections it names: on API keys, tick the
  ones the app may call; a key that names none calls none. Browsers are refused: a session
  never counts, and no cross-site request is answered. Each call is in the audit, under the
  key.
- **Send email.** AIs get `email_send`: one email through your Resend connection, with
  Resend's id back. A sending-only Resend key, the one an app should hold, is now accepted.
- **The Connections screen is new** (`/connections`, from You and from Hub settings): your
  connections, connecting one (its key is checked with the service first), removing one, and
  a guide for an app with ready snippets for a server function and an Edge Function.
- **Keys from your Vaultix.** The hub's owner sets a Vaultix and its machine identity on Hub
  settings → AI access → Vaultix. A connection can then point at a secret there
  (`vaultix://<project id>/<environment>/<path>#<name>`) instead of holding a key: the hub
  reads it at each call and keeps nothing. Only the hub's own environment reads through it.
- **More services:** SendGrid, GitLab, Cloudflare, npm, Sentry, PagerDuty, Google Gemini,
  Mistral, Cohere, Groq, OpenRouter, DeepSeek, xAI, Together AI, Fireworks AI and Perplexity,
  27 in all.

### Every machine's own shells (increment 338, B12)

- **Choose the shell a command runs in.** `run` and `operation_start` take `shell` with a
  `command`. On Windows: `powershell` (Windows PowerShell 5.1), `pwsh` (PowerShell 7), `cmd`
  or `bash` (Git Bash). On Linux and macOS: `bash`, `zsh`, `sh`, `dash`, `ksh` or `fish`.
  cmd gets the line exactly as typed, on a pipe and on a terminal.
- **Each machine says what it has.** `get_config` lists the machine's `shells` and its
  `default_shell`. A shell it lacks is refused `shell_unavailable`, naming the ones it has. A
  name its OS has no such shell for is refused `invalid_request`.
- **A default per machine.** `set_config_value` sets `default_shell` (or `defaultShell`) live
  and saves it to broker.json; `""` goes back to the OS's own default. `value` is now a whole
  number or a name. With no default set, a command runs where it always did.
- **Grants see the shell.** A grant that names a shell profile matches the shell a command
  really runs in.

### Fixed after the merge (increment 335, B9)

- **The Windows one line, run by a program PowerShell 7 started.** An AI client or agent
  started from a PowerShell 7 terminal hands PowerShell 7's module path to the Windows
  PowerShell that runs the line, and the install stopped at checking the download
  ("The term 'Get-FileHash' is not recognized"). The installer now takes its modules from
  Windows PowerShell's own folder (increment 337).
- **The Windows one line with GitHub's CLI installed.** When `gh` was installed but not signed
  in, its complaint stopped the install under Windows PowerShell 5.1; the provenance check is
  best effort again, as on Linux and macOS (increment 336).
- **A command slower than 5 seconds, run through a hub under an access grant.** Waiting for
  its result timed out (`ipc_timeout`) on every system: the wait's own time was added to
  every hop's deadline for a started command but not for one being watched. A watched wait
  now gets it too (increment 336).
- **The Windows one line no longer keeps whoever ran it waiting.** The broker and link it
  starts held the pipes of the command that ran the line, so an AI tool running it and reading
  its output waited for ever. They now start through the shell and hold nothing of the
  caller's (increment 336).
- **The Windows one line installs.** `irm https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.ps1 | iex`
  stopped before doing anything ("The attribute cannot be added because variable ExecPolicy
  ... would no longer be valid"); `-ExecPolicy` is now checked after the parameters.
- **Documents and cancelling on macOS.** Ending a finished child's process group failed with
  "Operation not permitted", so every PDF, Excel and Word job and every cancel failed on a Mac.
  A group whose processes have all exited now counts as ended.

### Every call followed hop by hop (increment 334, B8)

- **One id per call, everywhere.** Each AI call gets a request id at the hub (or in
  `devagotchi mcp`), carried to the machine's link, its broker and a document's render child.
  Every process now writes a JSON-lines log, one file a day in `<state>/logs`, seven kept;
  `DEVAGOTCHI_LOG=debug` raises the level.
- **Where the time went.** Each hop of a call (hub, link, machine, broker, render) is timed and
  shown in milliseconds beside its tokens on Ops > Tokens, and on the new Ops > Calls page.
- **Dev stats.** One switch on Ops > Calls logs your calls in detail on the hub, the link and
  the broker for 24 hours, then turns itself off; while it is on, a drawer at the foot of the
  app lists your newest calls and their hops.
- **The dev app.** A hub that is not a release installs as "Devagotchi Dev", beside the release
  app; Ops > Calls and `/healthz` say the build and channel.
- **Export diagnostics.** One button (or `devagotchi diag export` on a machine) makes one zip an
  AI can read: logs, calls, usage and settings, every secret replaced with `<redacted>` and
  counted. `diagnostics_get` lets an AI read it through the hub; `devagotchi diag check` says
  what is wrong on a machine, one line each.

### Friendly screens and real machine readiness (increment 334, B7)

- **The approval screen is Svelte.** When an AI app connects, `/oauth/authorize` shows the
  UI's screen: the app and the account, one switch per permission with a tooltip, what it can
  never do in a popover, and 1, 8 or 24 hours (8 chosen). The hub still checks the request,
  the origin of the answer and that the switches and a length came with it; the server-rendered
  page is gone.
- **Connected apps.** `/apps` lists the AI apps connected to your account, what each may do and
  when its session ends. Turn a switch on or off (it holds from the app's next call) or end a
  session now; each change is recorded on your account. An app refused a tool for a switch it
  lacks is sent here.
- **Add a machine, guided.** `/machines/add` asks which system, gives its one line to copy,
  says to approve the code the machine prints, and watches until the machine is online.
- **The screens are in the binary.** Released builds and the hub image carry the UI built in
  (about 260 KB, embedded with `rust-embed`), so a hub installed with the one line serves the
  approval screen with nothing beside it. `DEVAGOTCHI_HUB_UI` still overrides it for development; a hub built without its UI
  says so on the approval page, with how to fix it.
- **Online means ready.** A linked machine is `online` only when its broker answers a quick
  capability probe within 2 seconds; with its link up and its broker silent, `machines` says
  `link_up_broker_silent` and what to do.

### The whole solo journey as one test (increment 333, plugins F7)

- `tests/first_connect.py` walks what one person does, on this build, and CI's e2e job runs
  it last on Linux, Windows and macOS: the README's one install line into a throwaway home
  against the build staged as a release; a self-hosted hub claimed by its owner; an AI client
  connecting as the plugin's connect skill does, signing in, then choosing 1 hour on the
  approval page; that session's end enforced (moved into the past, the next call is refused
  and the refresh says to sign in again); a machine added with the code-free `/add` line and
  approved on `/device`; Desktop Commander's file, search, run, interactive and process tools
  and the PDF, Excel and Word tools through the hub; and `get_usage_stats` and the ops token
  API counting those calls. Each step prints PASS or FAIL with the answer that failed.

### Every answer worth its tokens (increment 333, token economy TOK1 to TOK6)

- **Measured.** Every tool call, through `devagotchi mcp` and through a hub, records what it
  cost: the answer's bytes as sent, the arguments' bytes, the time, the answer's text in
  estimated tokens (four characters a token) and its images in exact visual tokens.
  `get_recent_tool_calls` shows each call's `cost`; `get_usage_stats` sums it per tool and in
  all, and says what the surface's tool list and instructions cost. On a hub the cost is kept
  beside the call's audit line in its memory, never in the hashed chain. A test per surface
  holds the tool list and the instructions to a budget that only comes down.
- **One payload per answer.** A tool's answer is one compact JSON text block and nothing
  else: no `structuredContent` copy and no `outputSchema` (approved by the operator on
  2026-12-02). A refusal is `isError: true` with its `{code, message}` in that block. A client
  that read `structuredContent` reads the text block instead (`devagotchi login`'s client, the
  probes); a hub from before this release still sends both. Answers and the tool list halve.
- **A lean tool list.** Input schemas leave out `$schema`, `$defs` used once, integer formats
  and `"default": null`; every description is at most 400 characters, search words first; the
  server instructions are at most 2,000 characters and repeat no description; tools are listed
  in one order, by name. `devagotchi mcp`'s list went from 142,702 to 56,703 bytes and its
  instructions from 2,454 to 887; the hub's from 311,197 to about 123,000 and 5,118 to 1,958.
- **Concise by default.** `operation_read`, `operation_get`, `list_directory`, `search_files`,
  `search_start`, `search_read` and `read_multiple_files` take `detail: concise | full`.
  Concise leaves out an output frame's base64 when its text is the same bytes, the job record
  inside every output page, modified times and a file's name on each of its matches.
  `read_file` reads 8 KiB by default (24 KiB at most), `run` returns the last 16 KiB of output,
  and `read_multiple_files` holds 64 KiB in all. An answer that was cut says in `next` how much
  is left and how to read it or narrow the call.
- **Images by budget.** `read_image` scales an image over its budget down, never up:
  `max_tokens` (default 1,568 visual tokens) or `fidelity: high` (4,784, 2,576 pixels on a
  side). Its first block is JSON with the width, height, bytes and visual tokens, and the size
  it was scaled from.

- **See what your calls cost.** A hub's `/ops/tokens` page shows a signed-in person what
  their own AI calls cost over the last hour, day or week: calls, estimated text tokens, exact
  image tokens and bytes in all; each tool's share of the tokens, costliest first; each AI
  session's calls; what each tool list and its instructions cost before the first call; and
  any recent call opened to its arguments and answer as kept (secrets taken out, long text
  cut), with its bytes, time and tokens. The numbers come from the hub's memory of its newest
  1,000 calls, never from a provider. The page reads three typed endpoints under
  `/api/v1/ops/` (`tokens`, `tool-lists`, `calls/{seq}`); each answers only for the person the
  browser is signed in as.
- The public reference MCP on the website answers in the same one compact JSON text block,
  without a `structuredContent` copy.

### A Mac installs, joins a hub and updates itself (increment 333, macOS MAC5 to MAC8)

- The same line installs on a Mac: `curl -fsSL …/releases/latest/download/install-devagotchi.sh | sh`.
  On Darwin the Linux installer's first part fetches the release's own macOS installer
  (`install-devagotchi-macos.sh`, from `deploy/macos/install-devagotchi.sh`), checks it with
  `shasum -a 256` against the release's `SHA256SUMS` and runs it. It is POSIX sh (macOS ships
  bash 3.2), installs for the user with no sudo (`~/.local/share/devagotchi`, `~/.local/bin`),
  and starts the broker and, once the Mac has joined a hub, the link as LaunchAgents in
  `~/Library/LaunchAgents` (`com.devagotchi.broker`, `com.devagotchi.link`: `RunAtLoad`,
  `KeepAlive`, `AbandonProcessGroup`), loaded with `launchctl bootstrap gui/<uid>`, restarted
  with `launchctl kickstart -k` when their binaries change, removed with `bootout` by
  `--uninstall`. A link the hub refused (exit 2) is unloaded, not restarted.
- Updates on a Mac: the link writes `update-request.json` as on Linux; the
  `com.devagotchi.update` LaunchAgent watches it (`WatchPaths`) and runs the installed
  installer, which rolls back when the new build does not come up.
- The hub's `/add` and `/join` lines are the same for Linux and macOS: their script picks the
  Mac's installer and its `*-apple-darwin` archive on Darwin, checks them with `shasum`, needs
  no `xz` (macOS's tar unpacks it) and refuses `sudo` on a Mac. `macos` is a machine OS for
  workflows; "Connect a Mac" is a workflow, offered where the hub hands out a Mac build.
- Releases carry `aarch64-apple-darwin` and `x86_64-apple-darwin` archives, built natively on
  `macos-15` and `macos-15-intel`, each binary signed again ad hoc after dist's strip and
  checked with `codesign --verify --strict` before the attestation. Not Developer ID signed or
  notarized: a `curl` download is not quarantined, so Gatekeeper does not assess it.
- CI: the install check runs the line on both Mac runners; host-install runs the macOS
  installer for real on `macos-15` (`deploy/macos/ci-install-check.sh`, with a hub on
  Homebrew's Postgres); e2e runs the broker, adapter and concurrent-file probes on `macos-15`.
- Proven only by CI's macOS runners and a tagged release: no Mac was at hand.

### The broker on macOS (increment 333, macOS MAC1 to MAC4)

- The broker builds and runs on macOS (Apple silicon and Intel): commands, files, processes,
  terminal sessions and the document tools, as on Linux. `devagotchi mcp` starts this user's
  broker in the background there too, instead of answering `unsupported_platform`.
- Linux and macOS share one POSIX core (`execution/platform/posix/`: the root's own process
  group, `waitid` without reaping, `kill(-pgid)`, the pseudo-terminal, detached processes).
  macOS waits for exits with kqueue (`EVFILT_PROC`, `NOTE_EXIT`), lists a group with libproc,
  and names a held file with `fcntl(F_GETPATH)`, which answers its real path
  (`/private/var/...`, the case it has on disk).
- macOS does not enforce an address-space limit, so a document job's memory cap is a watchdog:
  the broker adds up the physical footprint of the render child's group every 20 ms and kills
  the group past the cap. An allocation can overshoot between two looks; the deadline and the
  CPU limit stay the backstops.
- A filesystem with no hard links is now recognised by macOS's own error numbers (`ENOTSUP`,
  `EOPNOTSUPP`), not Linux's.
- Installing and joining a Mac: the section above (MAC5 to MAC8). macOS is proven only by
  CI's macOS runner; no Mac was at hand.

### One install line per system; the fonts built into the binary (increment 333)

- Install with one line, from the latest GitHub release (free-edition D8): Linux
  `curl -fsSL https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.sh | sh`,
  Windows (PowerShell)
  `irm https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.ps1 | iex`.
  Each release publishes our installers (`install-devagotchi.sh`, `install-devagotchi.ps1`),
  stamped with its version, and `SHA256SUMS` over every archive and both installers. Run with
  no arguments, the installer installs that release for the user who runs it (no sudo, no
  administrator), checks the archive against `SHA256SUMS`, starts the broker now and with the
  computer, and runs `devagotchi setup` for every AI client it finds. cargo-dist's own shell
  and PowerShell installers (`devagotchi-installer.sh`, `.ps1`) are gone: there is one way in.
- Behaviour that changed with it: the program now lives where our installers put it (Linux
  `~/.local/share/devagotchi`, linked on `~/.local/bin`; Windows `%LOCALAPPDATA%\Devagotchi`),
  not in `~/.local/bin` alone, and the installers no longer edit shell startup files or the
  user `Path`. The broker is the installer's service, started with the computer, with
  `exec_policy` `account` as before. The Windows line runs in PowerShell only. `--version` from GitHub (both
  installers) checks `SHA256SUMS` instead of each archive's `.sha256`, so it installs only
  releases that have one.
- `install-devagotchi.sh` run as `curl … | sh` works where `sh` is dash: its first part is
  POSIX sh, and fetches its release's own copy (checked against `SHA256SUMS`) to run with bash,
  so the self-update keeps a real file.
- The font pack is built into the `devagotchi` binary (documents DOC1c): every way of getting it
  (our installers, an archive unpacked by hand, the image, a self-update, a source build) can
  write a PDF. `documents.fonts_dirs` in `broker.json` now adds packs to the built-in one and
  never replaces it; a directory there that is not a pack is refused `fonts_missing`. The
  installers, the release archives and the hub image no longer carry a `fonts/` directory, and
  `DEVAGOTCHI_FONTS_DIR` and `/usr/share/devagotchi/fonts` are no longer looked at.

### read_file reads PDF, Excel and Word documents (increment 332)

- `read_file` on a `.pdf`, `.xlsx` or `.docx` now reads the document itself (DOC7 of
  [the documents plan](.ai/machines/archive/documents.md)) in the render child, as the document
  tools do, on `devagotchi mcp`, through a hub, and through a hub with its own accounts (as the
  read of that one path). It used to answer a document's bytes as base64.
- New input `as`: `auto` (the default) shows each PDF page as its text when the text layer is
  usable, and as a page image when the page is scanned, mostly images, mostly drawing (a
  chart, a form's boxes), has form fields, or its text is empty or garbled; `text` and
  `images` force one. `offset` and `line_count` count pages, rows or blocks; `range` picks a
  workbook's sheet or cells.
- A page image is drawn to cost at most 1,568 visual tokens by the vision formula
  (⌈w/28⌉ × ⌈h/28⌉, no side past 1,568 pixels), as PNG or JPEG, whichever is smaller, and is
  handed over inline as image content (no file is written). An answer holds at most 192 KiB of
  text and images; the rest is the next call (`next_offset`).
- Lines repeated at the top or bottom of every text page (a running header, a page number)
  are kept on the first page only, with a note saying so.
- A workbook is its rows as CSV, a Word document its outline (or its text with `as: text`).
  Every part says what it was shown as and its estimated tokens (text ⌈chars/4⌉, an image the
  exact formula), and the answer their total.
- `get_file_info` on a document adds `document`: a PDF's pages, a workbook's sheets with their
  rows and columns, a Word document's paragraphs and tables, or why it could not be read.
- A text file reads exactly as before. `read_file` no longer declares an output schema (a
  document's answer is text and images, not structured content, so clients that show only
  structured content still pass the images on). `read_multiple_files` refuses a document and
  points to `read_file`; `read_image` refuses one and points to `read_file`.
- The link: remote file access is now version 5. A hub with its own accounts sends `read_file`
  or `get_file_info` on a document only to a machine whose broker answers 5; one that answers
  4 or older is refused `machine_update_required`, naming `machine_update`. Any other file is
  read by a broker of any version.

### Word documents: read_docx, write_docx, edit_docx (increment 331)

- Three new tools (DOC4 of [the documents plan](.ai/machines/archive/documents.md)), on
  `devagotchi mcp`, through a hub, and through a hub with its own accounts (each path checked
  against the caller's grant, the markdown a write reads and the images it shows included;
  writes guarded and keyed with `idempotency_key`, as the PDF and Excel tools are). Every job
  runs in the render child under the machine's `documents` deadline and memory cap.
- `read_docx` shows one part of a document, the body or a header or footer (`parts` lists
  them): as an `outline` of its blocks with each one's true index, kind (paragraph, heading,
  list item, table), style and text; as `text` (headings with `#`, list items with `-`, table
  rows as `| a | b |`); or as `xml`, an element a line, which is what `edit_docx` matches.
  The text leaves out field codes and tracked deletions. Paged by `offset` (negative from the
  end) and `length`, with the file's `sha256`.
- `write_docx` makes a new document from markdown, through the same block model as
  `write_pdf`: Word's Heading 1 to 6 styles, real numbered and bulleted lists (a numbered list
  starts at its first number, nested lists are list levels), tables with a repeating header
  row, code, quotes, links, page breaks (`<!-- pagebreak -->`, a page-break `<div>`, or
  `\pagebreak`; `write_pdf` reads them too now) and PNG, JPEG or GIF images embedded from the
  machine's files. Title and author go in the document's properties.
- `edit_docx` replaces exact XML in one part, guarded by `expected_sha256`, in place or into
  `output_path`: `old_xml` must occur `expected_replacements` times (default 1) in the XML
  view, a miss names the closest line, and the part must still be well-formed XML, or nothing
  is written (`document_damaged`). Only the bytes the match shows change; every other byte of
  the part, and every other part (styles, numbering, images), is kept as it was.
- Fixed from the Go bridge this replaces: a negative offset no longer panics; an edit changes
  only the part it names (the bridge fell through to headers and footers its reader never
  showed); the XML is checked after a replace; the outline's index counts empty paragraphs;
  field codes and tracked deletions are not shown as text.
- `DocumentWritten` now says the `part` an edit changed and its `replacements`.
- The link: remote file access is now version 4. A hub with its own accounts sends a Word
  tool only to a machine whose broker answers 4; one that answers 3 or older is refused
  `machine_update_required`, naming `machine_update`. Version 3 still serves the Excel tools.

### Excel workbooks: read_xlsx, write_xlsx, edit_xlsx (increment 330)

- Three new tools (DOC3 of [the documents plan](.ai/machines/archive/documents.md)), on
  `devagotchi mcp`, through a hub, and through a hub with its own accounts (each path checked
  against the caller's grant, writes guarded and keyed with `idempotency_key`, as the PDF
  tools are). Every job runs in the render child under the machine's `documents` deadline
  and memory cap.
- `read_xlsx` reads one sheet's cells as a compact CSV table, a window of rows at a time
  (`offset`, `length`, `next_offset`), by `range` (`Sheet!A1:C10`, `'My sheet'!B2`, or a
  sheet's name alone), with formulas as cached values, text or both, dates as ISO 8601 or
  Excel serial numbers, every sheet's rows and columns, the merged ranges among the cells and
  the file's `sha256`.
- `write_xlsx` makes a new workbook from rows (numbers, booleans, text, null), its sheets in
  the order given, or one sheet from a CSV file (`source_path`); text starting with `=` is a
  formula unless `literal_strings`. An existing file is replaced only with `overwrite`.
- `edit_xlsx` writes rows into a range of an existing workbook, guarded by `expected_sha256`,
  in place or into `output_path`. Each overwritten cell keeps its style; only the sheet and the
  shared strings change, and every other part (charts, comments, images, styles, other
  sheets) is kept byte for byte. `<dimension>` is made to cover the sheet's cells, and the
  calculation chain is dropped with its references, so the spreadsheet program rebuilds it.
  An edit that would split a shared or array formula is refused.
- Fixed from the Go bridge this replaces: the sheet named inside a range is the one read; a
  sheet's name alone is that sheet, not a cell; sheets are written in the order given; a cell
  past column XFD or row 1,048,576 is refused `document_limit`, naming the bound.
- `DocumentWritten` now says a workbook's `sheets` and the `cells` a write or edit put.
- The link: remote file access is now version 3. A hub with its own accounts sends an Excel
  tool only to a machine whose broker answers 3; one that answers 2 (or 1) is refused
  `machine_update_required`, naming `machine_update`, and is never sent a shape it cannot
  read. Version 2 still serves the PDF tools and search sessions, 1 the file tools.

### Documents and search sessions on a hub with its own accounts (increment 328)

- A hub with its own accounts now admits `read_pdf`, `write_pdf` and `edit_pdf` (DOC6 of
  [the documents plan](.ai/machines/archive/documents.md)) and `search_start`, `search_read`,
  `search_stop` and `search_list` (the parity plan's P13) through account access, as it admits
  `read_file` and `write_file`, instead of refusing `not_granted`. Every path a call names is
  checked against the caller's grant first: the PDF, `output_path`, every `source_path`, every
  PDF inserted or merged, a page image's file and every image its markdown shows (the machine's
  broker reads a markdown file to name them).
- Writes are guarded: `write_pdf` replaces a file only with its `expected_sha256`, `edit_pdf`
  in place needs one, and into `output_path` never overwrites. The three PDF tools take
  `idempotency_key` on the hub; a write (and a `read_pdf` that draws a page image) needs it,
  and a retry with it is answered from the broker's receipt, never rendered twice.
- A search session stays its account's. Each `search_read`, `search_stop` and `search_list`
  is admitted again on the session's root, so a grant revoked while a search runs refuses the
  next read.
- A document job through an account's grant also ends when the grant's authority does
  (`authority_ttl_ms`, 10 s by default), within the machine's own `documents` deadline.
- The link: remote file access is now version 2. A hub sends a document job or a search
  session step only to a machine whose broker answers 2; an older one is refused
  `machine_update_required`, naming `machine_update`, and is never sent a shape it cannot
  read. A hub accepts version 1 and 2 for the file tools, so update the hub first: a hub from
  before this change refuses a version 2 machine's file capabilities.
- The `not_granted` refusals and the `next` text DOC5 gave the PDF tools there are gone.

### Documents: the PDF tools through a hub (increment 327)

- The hub serves `read_pdf`, `write_pdf` and `edit_pdf` on a named `machine`, with the same
  inputs, words and hints as `devagotchi mcp` (DOC5 of
  [the documents plan](.ai/machines/archive/documents.md)); the parity test now holds every local
  tool to its hub twin, with no exception left. A refusal carries `next`, as locally.
- A hub with its own accounts refuses the three `not_granted`, before anything reaches the
  machine, with a `next` naming where they work instead: account access does not admit
  document operations yet (DOC6), as it does not admit search sessions.
- Scopes: the three need the machines-files switch; an API key needs `files.read` for
  `read_pdf` and `files.write` for `write_pdf` and `edit_pdf`, and for `read_pdf` with
  `page_image` too, since that draws a page into a new file.
- Lists: the landing page's tools, the hub's MCP instructions, the machines skill,
  `tests/hub_probe.py` (its tool list, and write, read with a page image, a guarded edit, a
  stale checksum and a non-PDF through the hub) and the parity doc name the three.

### Windows: a file another program holds for a moment (increment 326)

- `edit_file` closed its own handle on a file only after renaming the new content onto it.
  On Windows that rename then always failed in `MoveFileExW` and relied on a POSIX-semantics
  retry inside Rust's `std::fs::rename`, which fails too while another program holds the file
  without sharing deletion, or where that rename is not supported. CI's windows-2022 leg saw
  both edits of its disjoint-edit race refused as `permission_denied`. An edit and a guarded
  delete now close their handle before the change.
- On Windows a rename into place, a removal or a move that another program holds is tried
  again for up to 688 ms (each retry a `retried` line in the broker's log), then refused with
  the new code `file_busy` and a message saying so; a document job's refusal adds `next`.
- A file refusal says what failed: `may not read`, `may not write to`, `Windows refused to
  replace ... (access denied)`, `Could not delete ...`. Before, every access denied said the
  broker's account `may not read` the file, even when a write, rename or removal failed.

### Documents: PDF on this machine (increment 323)

- `devagotchi mcp` serves `read_pdf`, `write_pdf` and `edit_pdf`
  ([.ai/patterns/documents.md](.ai/machines/patterns/documents.md), DOC2 of
  [the plan](.ai/machines/archive/documents.md)). `read_pdf` reads text by page (`offset`, negative
  from the end, and `length`), title, author, encryption and the file's `sha256`, and can draw
  a page into a new PNG for `read_image`. `write_pdf` makes a PDF from markdown, inline or a
  file, with images from the machine's files; Greek and Cyrillic come out as written (the Go
  bridge printed them as `?`). `edit_pdf` deletes, inserts (markdown or another PDF), rotates
  and merges pages, in order, guarded by `expected_sha256`, in place or into `output_path`.
- Every job runs in `devagotchi render` under the machine's `documents` deadline and memory
  cap; the broker reads every path through its grant first and takes the file-change gate
  only to commit, so a render never holds up `write_file`. Refusals carry `next`
  (`DocumentRefusal`): `render_timeout`, `render_failed`, `document_damaged`,
  `document_encrypted`, `document_limit`, `document_too_large`, `fonts_missing`.
- Markdown text reaches the PDF engine only as data: `#import`, `#read(..)`, `$` and `*` in
  a text are printed as written and read nothing.
- `read_file` is unchanged: a PDF still comes back as its bytes. The hub gains the PDF tools
  with DOC5.
- The PDF engine (Typst 0.15.1, lopdf 0.47.0, hayro 0.9.0, pulldown-cmark 0.13.6) brings
  `deny.toml` exceptions: three BSD-2-Clause crates and eight advisories in Typst's tree, each
  with its reason. The release binary grows by about 46 MB (80.2 MB to 126.1 MB on Windows).

### Documents: the font pack (increment 322)

- The fonts the document writers will use ship with Devagotchi, each from its family's own
  upstream release with its license file: Libertinus Serif and Libertinus Math (OFL-1.1),
  DejaVu Sans Mono (Bitstream Vera license) and Inter 4.1 with its woff2 copies (OFL-1.1),
  5.28 MiB in all ([engine/documents/fonts/README.md](services/machines/documents/fonts/README.md)).
- Release archives carry the pack as `fonts/` beside the binary. Both installers
  (`install-devagotchi.sh`, user and system scope, and `install-devagotchi.ps1`) put it at
  `share/devagotchi/fonts` in the version directory, from a release archive or from a
  `--bin-dir`/`-BinDir` that holds it; without one they say so and carry on. The hub image
  holds it at `/usr/share/devagotchi/fonts`.
- The pack's check is now only what a broken install would get wrong: every file
  `fonts.json` lists is there and every role (text, math, mono, ui) has a face; `fonts.json`
  lists file, family, style and role. A pack is also found as `fonts` beside the binary (an
  archive unpacked by hand).
- The README's install line (dist's own installers) installs the binary alone, so a machine
  installed that way has no pack yet.

### Documents, first part: the crate and the bounded child (increment 321)

No document tool yet: this is what PDF, Excel and Word stand on
([.ai/patterns/documents.md](.ai/machines/patterns/documents.md), DOC1 of
[the plan](.ai/machines/archive/documents.md)).

- A new crate, `engine/documents` (`devagotchi-documents`): bytes in, bytes out, nothing about
  the machine. It opens a zip package (`.xlsx`, `.docx`) under bounds (size, entry count read
  before the directory is parsed, each part's declared and inflated size, the total) and
  refuses `document_too_large`, `document_limit` naming the bound, or `document_damaged`
  (a zip bomb, truncation, headers that disagree or overlap); it rewrites a package changing
  only the named parts and copying every other part raw. It reads a font pack's
  `fonts.json` (faces by role).
- `devagotchi render`, kept out of the help text: the child every document job will run in,
  one job frame on stdin and one answer frame on stdout. Today it answers a `probe` job.
- The broker can run a child under a memory cap and a deadline: on Linux `RLIMIT_AS`,
  `RLIMIT_CPU` and its own process group; on Windows a Job Object with a process memory
  limit, one active process and kill-on-close. A child past its deadline is killed and
  reported as a timeout; one past its memory cap fails; the broker carries on.
- broker.json takes an optional `documents` object (`enabled`, `deadline_ms`, `memory_mib`,
  `fonts_dirs`, `system_fonts`); every key has a default, so existing files load unchanged,
  and an unknown key or an out-of-range value is refused at start. `set_config_value`
  refuses `documents` as the operator's setting.
- `write_file`'s create and overwrite now commit through one helper with no size cap of its
  own, which document writes will share; `write_file` keeps its 32 KiB per call.

### Search sessions, prompts, settings and recent calls (increment 312)

- New tools on both surfaces: `search_start`, `search_read`, `search_stop`, `search_list`. The
  broker runs `search_files`' own search in the background and holds it (at most 8 searches,
  4 running, 10000 matches each, dropped after 5 minutes unread), owned by the caller's
  account. A hub with its own accounts refuses them (`not_granted`); `search_files` is
  unchanged.
- An interactive operation waiting at a prompt (python, node, a shell, PowerShell, cmd,
  `[y/N]`, `password:`, a named REPL) says so in `interactive.awaiting_input` and in
  `operation_list`'s `awaiting_input`, after 500 ms of quiet. `operation_wait` now also
  answers when that becomes true: a wait on an interactive operation sitting at a prompt
  returns at once instead of holding until the timeout.
- `set_config_value` answers every Desktop Commander key (camelCase too): the three limits
  change, `telemetry_enabled` takes only 0, the operator's keys refuse
  `setting_not_changeable` and the absent ones `setting_not_supported`, each with `next`. Its
  refusal schema is now `{code, message, next}`.
- `get_recent_tool_calls` takes `since` (RFC 3339) and returns each call's `arguments` and
  `output`, secrets redacted, cut to 1 KiB and 2 KiB, at most 64 KiB per answer
  (`details_omitted`). Through a hub they come from that hub process's memory of its newest
  1000 calls.

### A machine joins with no sudo, approved in the browser (free-edition D2)

- On a hub with its own accounts, `machine_add`'s Linux and Windows lines carry no code:
  `curl -fsSL <hub>/add/<name> | sh` and `irm <hub>/add/<name>.ps1 | iex`. They install for
  the user who runs them (no sudo, no administrator) and start with the computer; the
  machine shows a code, and its person approves it on `<hub>/device` in the browser where
  they are signed in. The approval is the hub's device grant (a `machine` column on
  `oauth_devices`, migration 0047); it becomes a one-time join code for the approving
  account, never tokens. New answer fields `approve` and `server` (the code's `sudo` line).
- `install-devagotchi.sh --scope user` (the default without root): `~/.local/share/devagotchi`,
  `~/.local/bin/devagotchi`, `systemd --user` units, lingering when the system allows it
  without root, the background with a clear message when there is no user manager.
  `--scope system` (the default as root) is the server install as before. `--connect` and
  `devagotchi link connect` join by approval; the Windows installer takes `-Connect`.
- The code lines from "Add a machine" and workflows lose `sudo`: `curl … /join/<code> | sh`
  installs for the user; `| sudo sh` stays the server install.

### bebop, the rules devtool (B0)

- A new crate, `devtool/bebop` (the `bebop` binary, never shipped: `dist = false`). A rule is
  data: `.ai/rules/<category>/<name>/rule.toml`, with a shrink-only `baseline.txt` and good and
  bad example trees beside it. `bebop check` reports each violation with the rule's statement,
  why, what good looks like, the fix and an example, as XML (`--format xml`) or text; it exits
  1 on a violation and 2 on a malformed rule. `bebop rule test` runs every rule's examples, and
  `bebop baseline tighten` lowers and drops baseline entries and never adds one.
- The layout tests are bebop rules now: `layout.file-size-cap` (the 500-line ratchet, its
  list moved from `runtime/devagotchi/tests/layout/oversize.txt`) and `layout.module-home`
  (from `beside.txt`), with `layout.tests-with-their-domain` (no `*_tests.rs`).
  `runtime/devagotchi/tests/layout.rs` and `DEVAGOTCHI_WRITE_LAYOUT` are gone; use
  `cargo run -p devagotchi-bebop -- baseline tighten`.
- The naming rules N1, N2, N4 and N5 are enforced, each with today's violations on its
  baseline: `naming.forbidden-folder-names`, `naming.folder-case`,
  `naming.crate-name-matches-folder`, `naming.layer-folders` and `naming.domain-role-files`.
  N3 (plural count nouns) needs judgment and has no mechanical rule.

### Each domain serves its own pages

- The hub's flat `web/` folder had about 63 files from every domain. The pages now live in
  their domains:
  - `identity/web`: sign-in, passkeys, OAuth, keys, me, agents;
  - `settings/`: a new domain for `/admin` and its store;
  - `agenthub/web`: board, ticket, approvals, configuration;
  - `machines/web`, `catalog/web`, `site/web`, `tenancy/web` and `ops/web`;
  - `connections`, `offers`, `workflows` and `notify`.
- Each domain merges its own `routes()`. `web/` keeps only the shell: the HTML kit, the
  router, the phone frame and the shared assets and styles.
- No behaviour or route changed: the same 235 route paths, and 1241 tests passing before and
  after.

### The workspace is laid out in layers

- The crates moved out of `crates/` into layers, with no behaviour change:
  - `platform/`: `contracts`, `store`, `ipc`;
  - `engine/`: `machine-engine`, `hub`, `kernel`, `connectors`;
  - `interfaces/`: `mcp`;
  - `runtime/`: `devagotchi`, `link`.
- AgentHub's submodule moved from `crates/agenthub` to `agenthub/`. After pulling, run
  `git submodule sync && git submodule update --init` once.
- `AGENTS.md` describes the runtime as one wrapper binary that starts and supervises the
  sub-processes. Layout rule 0 names the layers.
- `.ai/areas/product/program.md` is now the one living plan: every operator instruction, the
  target structure and the order of the work.

### Account-backed file access

- Ordinary file tools, search, batch and image reads share live grant selection and
  admission. A batch or image consumes one use; ended credentials or grants refuse access.
- Account file mutations require a stable `idempotency_key`. Lost-response retries return
  the original receipt; unresolved mutations after a crash are uncertain and never repeat.
- `get_file_info(sha256=true)` supplies whole-file guards; partial reads omit SHA-256.
  `delete_file` requires that guard and removes one regular file only. Remote write/move
  guards and exact edit counts are checked before effects, through checked native handles.
- Search reads ignore rules only inside its requested root, with nested rules taking precedence.

### Hosted process access

- `operation_heartbeat(machine, operation_id)` renews an existing interactive process's
  access permission after checking its current credential, original grant/task and policy.
  Expired authority cannot be revived. The task lease and program deadline stay separate.
  This account-hub tool does not spend another grant use or expose an authority token.

### A solo install

- Sign in with Shippin has a card on `/admin` → Sign-in from the hub's first start. The
  switch offers it (on once you save) and turns it off without deleting the issuer. The
  issuer is the one you type, or the one you pass to `install.sh --nomen`. Nothing fills a
  host in. The button says what a Shippin account is for. A hub with no issuer shows no
  Shippin button. Signing in with no client registered at all waits on Nomen accepting
  Client ID Metadata Documents, which is not in this repository.
- `install.sh` keeps tenancy, operators, sign-in providers, mail and analytics when a re-run
  omits those flags. Passing `--google`, `--github` or `--nomen` replaces the provider list
  with the ones named that run. `--nomen` labels the button Shippin.
- Machine tools in this release: `search_files`, `read_url`, `get_config`,
  `set_config_value`, `list_processes`, `kill_process`, `get_recent_tool_calls`,
  `get_usage_stats`. Script launch by name and by interpreter, ordered command output, `~`
  and relative paths, and deadlines up to a day (a `run` defaults to an hour). The gap that
  is still open is in the parity doc. `write_pdf` is not implemented.
- A fresh `git clone` needs `git submodule update --init` before `cargo build`. AgentHub is
  the `agenthub` submodule.
- A project's own board (`devagotchi board init`, no hub bound) is in Postgres: set
  `DEVAGOTCHI_BOARD_STORAGE_URL` to a `postgres://` URL, or pass `board init --storage URL`
  (kept in `.devagotchi/config.json`, refused with a password in it). With neither, every
  `board` command says so and names `board bind`. The SQLite `board.sqlite3` is gone, and nothing
  is moved from one: `board init` makes a new board (ADR 0005).
- An importer names where a ticket comes from: `board_create` takes `origin`
  (`{path, item, revision?, content_sha256?}`), so does `devagotchi board new --origin JSON`.
  One ticket per origin on a board: creating it again with the same inputs returns the ticket
  as it is now (its edits, holder and lease kept, nothing written); changed inputs, a new
  revision included, are refused as `source_conflict` naming that ticket (exit 2). The
  machine, repo, agent and session anchors are never compared, so a repeat from another
  session or naming another repo is still a repeat. Who recorded it and when are the board's,
  never the caller's; `board_get`, `board show` (its time in UTC) and the export show it as
  `provenance`. AgentHub migration 0002 adds `board_sources`. `board scan --import` does not
  pass an origin yet (increment 205; the scanner's evidence, manifest and review are factory
  F5b and F5c).
- A store takes the hub's Postgres role (`devagotchi_hub`) only in a database that granted it the
  tables' schema. Roles belong to the server, so a standalone AgentHub board on a server that
  also holds a hub took a role its own database never granted and could not see its tables
  (`relation "board_projects" does not exist`; seen in CI, increment 207).
- `/admin` changes the settings the hub reads while it runs, in force the moment they are
  saved: the shortest password, sign-up rate and the limits of an account nobody has secured,
  connecting an AI with no sign-in, machines updating themselves, how long a workflow link
  works, and how long a hosted hub keeps visits. A value the config file sets is shown, not
  changed. The page lists every key that is set at deploy, with why.
- `/admin` → Email sets the hub's mail server (any SMTP login, Resend with an API key), checked
  before it is saved and in force at once; a test email on request. The password is encrypted
  in the hub's Postgres.
- `/admin` → Signal sinks adds, changes and removes where the hub pushes its signals (log
  services, your own collector), each running the moment it is saved, its token encrypted.
- A broker remembers every retired idempotency key for good, not only the newest 4096 that
  "Bounded history" (increment 24a) below describes: past 4096 retirements the oldest key was
  forgotten, and a late retry with it ran its work again. A retired key is a compact
  tombstone in the journal that nothing deletes, changes or replaces (DG-RETRY-1,
  [.ai/process/retry-lifecycle.md](.ai/machines/patterns/retry-lifecycle.md)). A key is bound to the
  workspace and exec policy and to the executable, arguments, cwd, deadline and `interactive`
  it ran with; changing a limit or an unrelated grant keeps every retry, and a revoked grant
  still refuses one. A start refused with `concurrency_limit_reached` or
  `operation_limit_reached` no longer retires finished history first; a `max_operations`
  lowered in broker.json retires down to it on the next start after a restart, and every
  retired key stays retired. `set_config_value` saves a limit first and applies it only once
  saved (`config_not_saved` otherwise), and a journal error while retiring down to a lower
  `max_operations` is returned instead of ignored. A key admitted by an earlier build
  (bound with the grant list) is `idempotency_conflict` on this one. Keys an earlier build had
  already forgotten past 4096 retirements cannot be brought back. An earlier build run on a
  journal this one opened fails each retirement once the journal holds 4096 tombstones.

### AgentHub's pages fit a phone and a wide browser alike, on one fluid scale

- The stylesheet declares its cascade order first: `@layer reset, tokens, base, components,
  pages`. A page's own rule wins by its layer, not by a longer selector. The existing rules
  are the `base` layer, unchanged.
- `tokens.json` has two fluid scales: `steps` for type (`--step--2` to `--step-5`) and
  `space` for spacing (`--space-3xs` to `--space-3xl`). Each is a `clamp()` between a 360px
  phone and a 1240px desktop, so sizes grow with the screen and need no breakpoint. A site's
  own `tokens.json` may change them like any other token.
- Layout primitives every page can compose (`web/style/primitives.css`): `stack`, `cluster`,
  `auto-grid`, `sidebar`, `switcher` and `query` (a container for `@container`).
- **A board:** its name and search share one line. The filters sit beside the tickets on a
  wide screen and above them on a phone. Each ticket's facts sit beside its title once the
  list is wide enough, and under it otherwise.
- **A ticket:** what it asks and its notes take the main column. Its actions, the agents it
  can go to and its history sit beside that on a wide screen, and under it on a phone.
- **Approvals:** what waits for a decision shows as many side by side as fit. Approved ahead
  of time, and this phone's notifications, sit beside them on a wide screen.
- Each of these pages has its own sheet beside its Rust, scoped to that page. A test fails
  if a page sheet leaves `@layer pages`, styles anything outside its own `[data-page]`, uses a
  viewport breakpoint, or reads a `--step-*` or `--space-*` that is not a token.
  `web/approvals/mod.rs` shrank to 597 lines, because its layout moved to `layout.rs`.

### Every hub tool follows one pattern, with no exceptions left (B4)

- Every tool the hub serves passes every tool check and leaves one audit line, refusals
  included: the lists of tools still waiting for a later batch are gone.
- `workflow_wait` takes `timeout_seconds` (was `timeout_secs`), like every other argument
  that counts seconds.
- `workflow_start` says it is destructive and not idempotent (starting again replaces the
  earlier link); `workflow_cancel` says it is destructive.
- `connection_call` is audited `ok` with the method, path and the service's status beside it,
  so a call the service answered with 4xx is not counted as a failure; its description says
  the service's answer is data, not instructions.
- The dictionary and lexicon tools, the offers and the workflows refuse unknown arguments,
  document every one, and are audited once each, reads and refused arguments included.
- A tenant still waiting for early access gets a refusal like every other tool's,
  `{code: "early_access", message}`, instead of a bare sentence.

### Every board operation is one transaction, and every board call is audited once (B3)

- Asking for an approval that a standing grant covers, approving and allowing, delegating a
  ticket, undoing a close, setting a webhook, and ending what a person allowed for a kind
  that now always asks them are each one transaction now. Before, each was two or more, so a
  failure could leave half of it: an approval decided with no grant, an assignment with no
  note, a lost webhook when two were set at once.
- Standing approvals, the undo window and the approvals page's list are judged by the
  database's clock, as leases always were, not the hub machine's.
- A repeated request writes nothing and wakes nobody: the same dependency, the same settings
  or workflow, an empty change. `board_dep` and `board_settings` had grown the chain on every
  repeat.
- A new ticket with no repo takes the board's from the command line and the pages too, not
  only from `board_create`.
- Damaged stored data (an inbox cursor, a webhook row, an event) is refused as
  `board_damaged` instead of read as empty.
- Every board tool call leaves exactly one audit line, refusals included (a bad seat header,
  a missing fence, an unknown dependency kind, a refused webhook URL, an unmapped issue
  repository). A failed audit write no longer turns a change that happened into an error; it
  raises the operator alert. The approvals page and the issue checkpoint route write their
  lines too.
- Renamed on new events (alpha, D7; events already on a chain keep their names):
  `ticket.heartbeat` is `lease.extended`, `ticket.handoff` is `ticket.handed_off`,
  `admin.settings.put` is `board.settings_replaced` (it now names the changed keys),
  `admin.workflow.put` is `board.workflow_replaced`, and `notes.wake_set` is `wake.set`. A
  handoff's event now names its recipient (`assignee`).
- MCP answers that were lists are objects: `board_list` and `board_ready` answer
  `{"tickets": [...]}`, `board_events` and `board_wait` `{"events": [...]}`, `board_dep`
  `{"deps": [...]}`. Every board tool now declares an output schema, takes only the fields it
  documents (a mistyped field is refused), and has a hint for every refusal an agent can act
  on. `board_claim` no longer claims to be idempotent; `board_settings` says it is
  destructive. No tool schema holds a boolean where a schema goes: the MCP TypeScript SDK
  refused the whole tool list over the `true` schemars writes for a ticket's `progress`.
- AgentHub's store is one file per subject (`agenthub/src/hosted/`), and the hub runs no
  SQL on board tables (`hosted::registry`).

### Every commit on main is built again (B2a)

- From `2b3feec` to `86b9d8b` the release workflow passed on main but built nothing: making
  pull requests skip the release build made main skip it too. No archive or hub image of
  those commits exists. Main now builds, attests and pushes its hub image (`:main`,
  `:sha-<short>`) on every commit again; only a tag publishes a release; pull requests still
  skip it. Main's archives are attested too, so `scripts/fetch-main-build.sh` accepts them.
  `runtime/devagotchi/tests/release_builds.rs` fails if any job main needs can be skipped.

### The machine link notices a hub that went away, and has one door (B2)

- **A hub that vanished is noticed in a minute.** The link Pings the hub with every
  heartbeat and reconnects after 60 seconds without an answer. Before, a hub lost to a NAT
  timeout or a sleeping host was noticed only when TCP gave up, while the hub already showed
  the machine offline. Every write on either side gives up after 10 seconds. Both sides take
  these times from `devagotchi_contracts`.
- **One way to join:** a machine binds its key only by signing the hub's challenge with its
  code. `POST /enroll`, which bound a key with no signature, is gone (decision D3). Nothing
  released called it.
- **The code stays off command lines.** The Windows installer takes it from
  `DEVAGOTCHI_ENROLL_CODE`, as the join line already passes it; `-EnrollCode` still works
  and warns that it is going away. The hub's "Add a machine" page shows the variable form.
- **Where Windows installs.** The join line and the installer install under
  `DEVAGOTCHI_ROOT` when it is set, else `%LOCALAPPDATA%\Devagotchi`. A machine already
  installed keeps its folder and its workspace when it updates.
- **Audit:** a link event that cannot be saved raises the operator alert from B1. Link
  outcomes are `ok` or a code (`update_failed` for a failed update); the detail is in the
  target column.
- **Checks:** a golden list of every frame a released machine sends, pinned signing bytes,
  a socket test against the real `/link` route, fake-hub tests on the link, and
  `runtime/devagotchi/tests/link_protocol.rs`, which fails on a wildcard frame arm, a shared
  word written by hand, or a personal path in a join script or installer.

### The Desktop Commander tools follow one pattern (B1)

- **Every machine tool follows the same path:** contract, broker, local tool, hub tool
  (`.ai/patterns/machine-capability.md`).
  - Each tool's description is written once (`platform/contracts/src/describe.rs`), so the
    local and hub tools say the same thing.
  - Defaults and bounds are defined once in the contracts.
  - A parity test fails if the two surfaces drift apart.
- **Changed for callers:** the hub's `operation_*` tools take `machine` beside their other
  arguments, like every other machine tool. They no longer take `{broker, input}`.
- **Bad arguments:** a known tool given bad arguments now answers with a coded tool error,
  `invalid_arguments` (MCP 2025-11-25), not a protocol error. An unknown tool is still a
  protocol error.
- **Audit failures after the work** (operator decision, 2026-11-19): when a tool call has
  already done its work and its audit line then cannot be saved, the caller gets the real
  result.
  - The hub logs `audit.write_failed` (no arguments or output in it).
  - It latches an operator alert into `/healthz` (`operator_alerts`, and `ok: false`) until
    it restarts.
  - Before the work, a failed audit write still refuses the call.
- **Tool hints:** `set_config_value` is marked destructive on both surfaces, since lowering
  `max_operations` drops retained jobs. `read_url`'s hints now match.
- **Time limits:** `read_url` gives up after 4 seconds, inside the 5-second local call
  deadline. Before, a 20-second fetch could never answer. A search page's time is derived
  from the same deadline.
- **Tests:**
  - The probes now call every local tool, including search, config, processes, `read_url`
    and terminal resize.
  - `tests/mcp_protocol.py` checks the complete tool catalog and runs from `tests/e2e.py`.
- **The link frames** moved to `platform/contracts/src/link/`. The import paths are the same.

### The Docker line leaves a running machine (increment 209)

- `machine_add`'s Docker line now brings up a machine that stays: a broker, its link to the
  hub, and a one-shot enroll. Before, the compose file ran the Linux join script in a slim
  Debian container, which stopped at its first check and left nothing running.
- The link and enroll run the hub's own image, of the hub's own build (`:sha-<short>` for a
  main build, the version for a release). The broker runs the same binary on Debian, so a
  command has a shell. The join code is only in the enroll service's environment.
- Running `docker compose up -d` again is harmless: `devagotchi link enroll` succeeds without
  a code when its key is already enrolled for the same hub and machine.
- A machine in Docker updates with its image, not by itself. `machine_update` says how
  (change the image tag, then `docker compose up -d --build`), and the hourly update round
  passes it by. Its link tells the hub it is a container.
- A hub on a `dev` build has no published image, so its Docker line answers 409 and says to
  use the Linux line. A used or unknown code answers 410, so the line stops before
  `docker compose` runs.
### A one-user hub shows no pages for managing other people (increment 225)

- A hub set up for one person (`tenancy.mode single`, the default) no longer offers the
  pages for organisations, members and invites. `/orgs`, every page under it, `/invite` and
  `/assets/invite.js` now answer like a page that does not exist.
- Hub settings (`/admin`) has no People section and no People chip there. The sign-up
  limits it held are for strangers starting accounts, which only a hosted hub allows.
- You (`/app/me`) has no Organisations card, and Boards no link to organisations.
- A hosted hub (`tenancy.mode multi`) keeps all of them, as before.
- Hub settings counts the AI clients from the list `/connect` shows, instead of a fixed
  "17 clients".
### Install the app on Android, from the sign-in page too (increment 246)

- The app has PNG icons now: 192 and 512, a separate maskable one that Android crops to its
  own shape, and a one-colour badge for the status bar. The manifest lists each one at the
  size its file really is.
- The sign-in page and the landing page carry the app's manifest. A phone that is not signed
  in yet can install the app from the page it lands on.
- The installed app opens on the page's own background colour (`--bg`). A site's
  `tokens.json` no longer has `background_color`; remove it if yours sets it.
- A site names its icons in `site.json` `assets` with `app_icons`, `maskable_icon` and
  `badge`. A site whose icons are not square PNGs does not start, and says which file is
  wrong.

### The phone checks tell the truth, and Android gets its own suite (increment 245)

- The phone app's offline check in CI waited on a cache the service worker no longer fills,
  and passed anyway. It now reads the cache name from `/sw.js` and waits until `/app/offline`
  is really in it.
- `tests/android_browser.py` is new: the one-user hub on a Pixel 7. The owner claims the hub
  with a passkey, then `/app`, `/approvals` and `/app/me` open and none scrolls sideways at
  412 px. CI runs it. Later phone checks go there.

### read_file works again in claude.ai after an update (increment 208)

- Every tool's answer schema, through a hub and through `devagotchi mcp`, now allows fields
  added later. Before, answers were advertised as closed. When `FileContent` gained
  `identity`, claude.ai, which still held the older tool list, refused every `read_file` and
  `read_multiple_files` ("must NOT have additional properties").
- Arguments stay closed, so a misspelt argument is still refused.
- A client that cached the closed schemas needs one reconnect to pick up the open ones.

### A command on Windows starts without walking every thread on the machine (increment 201)
- The broker still creates each root suspended, puts it in its Job Object, and only then
  resumes it. It now finds the root's threads from a snapshot of the root alone
  (`PssCaptureSnapshot`, Windows 8.1 or later) instead of a ToolHelp walk of every thread on
  the machine. That walk took 6.2 s under a parallel test run (a Windows PC, 2026-11-06), past a
  5-second deadline, so commands timed out before they ran. On a loaded machine the first
  input to a new interactive operation could also be refused as `input_blocked`.
- Every thread is checked before any is resumed: its process ID and creation time must match
  the snapshot, and `ResumeThread` must report the initial suspend count of one, so another
  caller's suspension is never consumed. Any mismatch fails the start and terminates the job.
  This is not sandboxing; the residual limits are in `windows/resume.rs`.

### File changes on one machine happen one at a time (increment 203)
- `write_file`, `edit_file`, `create_directory` and `move_file` on one broker wait for each
  other, from resolving the path to the answer. Two writes guarded by the same
  `expected_sha256` no longer both succeed: the second answers `changed_since_read`. Two creates
  or two moves onto one path give one `already_exists`, two edits of the same text one
  `edit_mismatch`. Reads, searches, operations and settings never wait for a file change.
- New error `mutation_busy`: a file change that waited 3 s for another one is refused having
  changed nothing, before a local client's 5 s deadline, so it never lands after that client
  reported `ipc_timeout`. At most 8 changes wait at once; one more gets `mutation_busy` at
  once, so waiting changes never take every broker connection. Try it again.
- An MCP cancellation (`request_cancelled`, from `devagotchi mcp` or a hub) only stops the
  caller's wait: a change it cancelled while queued can still land within those 3 s, with no
  answer. Read the file before assuming it did not.
- External editors, commands and a second broker are not ordered by this; it is not a
  filesystem-wide compare-and-swap. `tests/file_mutation_concurrency.py` races two
  `devagotchi mcp` adapters on one broker in CI's e2e job on every OS.

### Ask a machine's broker whether it answers (increment 204)
- `machine_inspect` (through a hub, by machine name) and `broker_capabilities` (through
  `devagotchi mcp`) ask the broker itself what it is: its build, OS and architecture, exec
  policy, whether shell lines run, whether files stay in its workspace, and the requests it
  answers under that policy (a broker that runs only granted programs leaves out the
  settings change, processes and web reads it always refuses). No paths, grants, environment
  or secrets, and nothing is started. A closing or faulted broker says `shutting_down` or its
  fault.
- It waits at most 3 seconds: `inspection_timeout` means readiness is unknown. Every other
  error is the link's or the broker's own, and the hub's audit records each as it happened.
- `online` in `machines` now says what it means: a linked machine's link is connected, not
  that its broker answers. The hub's instructions, the `machines` skill, its docs and the
  landing page's tool list say so and name `machine_inspect`.
- A machine on an older build does not know this request: asking it ends that machine's link
  (it reconnects), and the hub's usual update hint names `machine_update`.

### Plans: three builds, the plugins on your machine, and the Go hub's last work (increment 206)
- Plans and docs only; no behaviour changes. The operator's decisions of 2026-11-18 are in
  [.ai/areas/product/editions.md](.ai/product/plans/editions.md): three builds under FSL-1.1-ALv2 (the Shippin
  build, commercial and multi-tenant; the standalone GitHub release, free and for one user, with
  no managing of other users or customers; managed deployments, which offer multi-tenancy);
  organisations and roles move from the core row to the multi-tenant side; AgentHub comes from
  Devagotchi or from a separate service Shippin hosts; LiftOffDB is recorded as an open
  decision, not a commitment.
- New milestones, all not started: the plugins for VS Code, Codex, Claude Code, the terminal,
  Claude Desktop and ChatGPT Desktop with their UI on your machine (plugins G11 to G15); asking
  whether a new project should be a Devagotchi project (factory F23); the 2026-11-06 project
  delivery plan (repository binding, scan evidence, the reviewable import, the provider on a
  designated host, SSH bootstrap, attempt provenance, the project overview) as factory F1b, F5b,
  F5c, F8b and F19 to F22.
- The Go hub's two unpushed branches are mapped capability by capability: what Rust already
  has, with file and line, and the gaps as milestones, among them OpenID discovery and JWKS
  without redirects and pinned to the issuer (free edition D1b), the hub's keys private on
  Windows (D6), access that ends (D7) and a `/readyz` that is not the `/healthz` report with a
  drain on SIGTERM (H1). `docs/devagotchi/README.md` now names the right source commit and
  where each Go capability lives today.

### The license is the Functional Source License (FSL-1.1-ALv2)
- Devagotchi moves from the Business Source License 1.1 to FSL-1.1-ALv2, held by AngryVibes LLC:
  self-hosting for yourself and your organization stays free; offering it to others as a
  competing commercial service does not. Each version becomes Apache-2.0 two years after it is
  published (it was AGPL-3.0 after four).

### The landing page shows getting started, and what it does more than Desktop Commander
- The hero's setup video is now an interactive walkthrough: connect your AI, approve it, add a
  machine, work, approve on your phone. Each step is drawn as the screens it happens on
  (a terminal, a browser window, a phone, the AI's chat), moves to the next after about four
  seconds, and goes to any step when it is chosen or clicked. It holds still on Pause, while a
  key has focus in it, off screen, in a hidden tab, and for anyone who asks for less motion;
  without JavaScript the steps still switch when chosen. Its steps are the site's
  (`content/landing.json` `hero.walkthrough`), checked like the rest of its content.
- The landing page runs one script of the hub's own (`/assets/landing.js`, `script-src 'self'`,
  nothing inline). The video and its 1.7 MB file are gone; its poster is the site's link-preview
  picture (`assets.preview`).
- The comparison is back, as "More than a computer in the chat": nine rows against Desktop
  Commander, each citing the line of its source (release v0.3.3) or its pricing page it is read
  from, and a footnote on where Desktop Commander is ahead today (macOS, PDF/Excel/Word
  files, its directory listings). Nowhere else names another product: the site, every other
  page, `llms.txt` and the MCP surface are still held to that.

### A hub names its own deployment (prepared for v0.1.0-alpha.1)
- `devagotchi login` and `devagotchi mcp` no longer assume a hub. Pass `--hub`, set
  `DEVAGOTCHI_HUB`, or reuse the hub the last login saved. `connect-nomen` requires
  `--issuer`. The admin OpenID Connect card starts empty; the operator types the issuer.
- A fresh hub still claims itself with no mail and no third-party sign-in: the claim link,
  then a password. Forgot password names the sign-ins that hub actually has, or
  `devagotchi hub owner` when it has none.
- `install.sh` follows the release channel (`ghcr.io/devagotchi/devagotchi:latest`) unless
  `--channel main`, `--tag vX.Y.Z`, or `--track IMAGE` says otherwise. `:latest` moves only
  for a stable tag. Until one exists, pin `--tag v0.1.0-alpha.1` or use `--channel main`.
- Interactive operations in the broker (Linux and Windows): an operation started with `interactive` keeps its
  input open on a pseudo-terminal (prompts, REPLs, Ctrl-C) or a pipe, and takes typed text and
  named keys, and a new terminal size, from the account that started it; another conversation of
  that account takes over explicitly, and a keyboard lease keeps two clients from typing at once.
  On Windows a terminal is a pseudo-console (ConPTY) of the operation's own: the root is created
  on it suspended, assigned to the broker's Job Object, then resumed, as every root is; a program
  on a pipe there cannot be sent Ctrl-C (`no_terminal`, with what to do instead). A broker made
  to ignore Ctrl+C by whoever started it (a new process group, some shells) no longer passes that
  on to the programs on its consoles.
- `operation_input` and `operation_resize` reach them from an AI, on this machine
  (`devagotchi mcp`) and through a hub, and the hub serves `operation_list`. Who is calling is
  named by the transport, never by the AI: this machine's own account and the adapter process
  locally, `hub:<subject>` and the MCP session through a hub; a `caller` in a tool call is
  replaced. A machine's link refuses a hub request that claims any caller but a hub account.
  `operation_list` shows the caller's account's jobs by default (this machine's own account sees
  everything here), `scope: "mine"` only this conversation's. A hub newer than a machine's
  broker names callers that broker does not know: update the machine (`machine_update`). When a
  call to a machine fails and its build differs from the one the hub hands out, the error now
  says so and names `machine_update` (an older link drops a request it cannot read, which
  otherwise reads as the machine going offline).
- An operation is its account's alone: `operation_get`, `operation_read`, `operation_wait` and
  `operation_cancel` (and typing into it) reach only operations the caller's account started,
  any for this machine's own account and the local inspector. Another account's answers
  `not_found`, so it does not learn the operation exists, and its retry key is a conflict, never
  a replay. Before, any account a shared machine was granted to reached any job by its ID.
- `list_directory` goes on past `max_entries`: a truncated listing names `next_cursor`, passed back
  as `cursor` for the entries after it in the same order (a vanished cursor is refused,
  `cursor_not_found`). An entry whose name is not valid Unicode is marked `name_lossy`.
  `read_file` says which file object it read (`identity`: device and inode, or volume serial and
  file ID), so pages read in turn are known to be of one file.
- `devagotchi hub set-password … --password-stdin` sets the password of an existing account from
  the hub's host (the password on stdin, never an argument or a terminal); the account's browser
  sessions end, its passkeys and sign-ins stay, and it is audited without the password.
- A new install's deploy files (`compose.yaml`, `update.sh`, `backup.sh`) come from the release its
  image comes from, not from `main`: the newest release's tag, the `--tag`, or `main` for
  `--channel main`. `install.sh --print-ref` shows it; `hub-up.sh` pushes the same files.
- A hosted edition starts the same hub through `serve_with` and replaces plan limits, tenant
  lifecycle, in-process events, and extra routes. The defaults are what a self-hosted hub
  already does. No billing or hosted deployment is in this repository.

### Connections: call Resend, Stripe, GitHub and more through the hub (increment 140)
- **You → Connections** (`/app/connections`): connect a service with its key. The hub checks the
  key against the service, keeps it sealed, and shows only its last four characters from then on.
  Resend, Stripe, GitHub, Slack, Vercel, Supabase, Linear, OpenAI, Anthropic, Postmark and Notion.
- Agents call them with `connection_call` and list them with `connections`: the hub adds the key,
  sends the call only to that service, takes the key out of the answer, and records the call
  under the agent's name. Agents never see the keys; another account never sees your connections.
- In a wide browser window the app's tabs become a rail on the left and pages get room; the
  phone keeps its tab bar.

### Assign a ticket to an agent (increment 139)
- A ticket's page has **Assign to an agent**: pick from the board's roster (the AI clients
  you connected, agents with a webhook, agents already on the ticket, and Claude, Codex,
  Grok, Cursor, Gemini) or type any agent's name. The ticket is assigned to it and the agent
  gets a note, so it hears on its next call, or at once when it has a webhook; it claims its
  assigned tickets first.
- Plans: the [connections gateway](.ai/connections/plans/connections-gateway.md) (Resend, Vaultix,
  Nomen and the well-known services, called through the hub with the secret never leaving
  it) and the factory plan's second research pass (F12 to F17).

### Your ClickHouse from the settings page, and where your boards are (increment 138)
- `/admin`, Data and signals: connect the ClickHouse AgentHub sends its board events to
  (address, database, user, password), checked when you save, the password sealed, and in use
  at once with no restart. It shows how many events wait and when they were last sent. A
  ClickHouse set in the config file or `DEVAGOTCHI_CLICKHOUSE_URL` is shown there, not changed.
- The same section says where AgentHub keeps its boards (which Postgres, which schema, whether
  the database keeps tenants apart) and the steps to move the hub to a Postgres you already run.

### AgentHub is its own crate (increment 137)
- `agenthub` (`devagotchi-agenthub`) holds the board: tickets, leases, workflow,
  approvals, notes that reach agents, the hosted Postgres board, GitHub issue records and the
  ClickHouse export. `platform/store` (`devagotchi-store`) is the database it shares with the hub,
  with the migrations. The hub serves AgentHub through the crate's public API; nothing changes
  for anyone running it. Next: AgentHub's own migrations, then a Postgres and ClickHouse of
  your own set from `/admin` (plan: `.ai/dev/plans/agenthub-crate.md`).

### Plugins for Claude Code, Codex and Grok (increment 136)
- This repository is a plugin marketplace. `devagotchi` gives a client the connector (your hub,
  signed in with OAuth) and two skills, AgentHub and machines; Claude Code can point it at your
  own hub. `devagotchi-agenthub` adds the board hooks to Claude Code.
- `devagotchi board hook --as auto` names the agent after the client whose plugin runs it
  (`DEVAGOTCHI_ACTOR` still wins), and `--if-board` answers `{}` in a project with no board, so
  the hooks can be installed once for every project.

### Sign in with Shippin, and any OpenID Connect provider, from Hub settings (increment 134)
- `/admin` has a Shippin (Nomen) card with its issuer filled in, a card for each provider added
  by name, and a form to add another OpenID Connect provider (issuer, button label, client ID,
  secret or none for a public client). Each is held to the config file's own rules (an https
  issuer), sealed, and offered at once without a restart.

### The phone app moves with a swipe (increments 131 and 132)
- AgentHub lives in one place: `engine/hub/src/agenthub/` (the board, its tools, inbox,
  approvals, GitHub issues) and `web/app/agenthub/` (its screens).
- Tabs: Overview, AgentHub, Approvals, Machines, You. Swipe left or right on a tab's page to
  move to the next or previous one; the page slides that way. Tapping a tab still works.
- A Go to sheet (the button beside you, or a swipe up on the tabs): your boards, machines and
  settings in sections that swipe sideways; drag it down, tap outside or press Escape to close.

### License, and an image anyone can pull (increment 127)
- For a short stretch after 0.1.0 the crates said `BUSL-1.1` (Business Source License 1.1,
  AGPL-3.0 after four years). The license change at the top of this section replaces that:
  the crates say `FSL-1.1-ALv2`.
- The hub image on GHCR is public. Each publish now pulls it back with no login and runs it, so
  a private package fails the release instead of a self-hoster's update.

### Hub settings, with sign-in set from the browser (increment 126)
- `/admin`, for the hub's owner: settings grouped as Sign-in, AI access, People, and Data and signals.
- Google and GitHub sign-in are set up there with step-by-step guidance and this hub's own callback
  address. Stored in Postgres with the secret sealed under a key in the state directory, applied
  without a restart, and written on the chain without the secret. The config file still works; a
  provider saved on the page replaces the file's of that name.

### API keys with scopes, limits and durations (increment 125)
- `/app/keys`: make a key for what it may do, which projects and machines, and how long (1 hour to
  1 year). Shown once, stored as a hash, with last use, Revoke and Replace.
- Enforced at the one place every tool passes through; a tool without a scope is closed to keys.
  A key reaches `/mcp` only and acts as the account's AI, never the person.
- Every client on `/connect` that takes a bearer header has its configuration with a key.

### Connectors for 17 AI clients, from one catalog (increment 124)
- `engine/connectors`: one JSON file per client under `catalog/<vendor>/<id>.json`, one schema generated
  from its types (`schemas/connector.v1.schema.json`), one renderer. Claude Code, Claude Desktop, Claude on
  the web, ChatGPT, Codex, Cursor, VS Code, Windsurf, Gemini CLI, Grok, OpenRouter, Zed, Cline, Continue,
  Goose, Junie and Hermes Agent.
- `/connect` gives each client's exact steps with this hub's address; `GET /api/v1/connectors` is the same
  for an agent; `devagotchi connect --list` and `devagotchi connect ID --hub URL --print` on the command line.
- Every entry records its source, the date it was read and what the documentation did not confirm. Only
  Codex is proven by a real client in this project's tests so far.

### Notes that reach who they are for, and the landing page's search basics (increment 123)
- A note with a `to` reaches that seat or AI by name (`claude`, `chatgpt`, `codex`, `grok`,
  `hermes` …) complete on its next tool call, once. `board_inbox` reads them again and marks them
  read; until then a short reminder comes at most every 15 minutes, with no text.
- `board_wake` gives a custom agent a webhook: complete, signed, at most one POST a minute per
  recipient. A hub with many tenants allows only https to public addresses.
- The phone's ticket page shows notes in sections and can address a new one. Delivery state is one
  document in each board's settings store, so there is no new table.
- Landing: an icon of its own, a page title and description that say what it does, three more
  questions (which also reach the page's FAQ data), and the board's notes.
- Tests: `board/inbox_tests.rs` on file and Postgres boards, a real webhook receiver, `notes_tests.rs`
  over HTTP on both backends, and `tests/app_browser.py` from the phone to the AI.

### The release lane (increment 121)
- Installs keep following `:main` while the project is alpha (`.ai/project.json`).
- Fixed: the deploy waited for ClickHouse, so one that never turned healthy rolled back a
  healthy hub and refused that image from then on. ClickHouse is now started and never waited
  for, and the hub no longer depends on it in compose.
- `backup.sh --restore DB.dump STATE.tgz` puts back the database and the state volume, with
  the update timer stopped while it runs. `tests/deploy_scripts.sh` runs it for real, and
  runs a deploy against a ClickHouse that never turns healthy.

### Approving ahead of time covers one exact step (increment 120)
- Fixed: a standing approval covered a kind and target, which are the AI's own words, so any
  command under an allowed label was approved with nobody told. It now covers its kind, its
  target and its command, character for character, and another command waits for the person.
  No target means only a request that names none, no longer every target. A standing
  approval with no command covers nothing.
- Fixed: a command or reason that imitated the description's `Why:` and `Undo:` separators
  could show part of the command as its reason on `/approvals`. Such a request is now shown
  whole and cannot be allowed ahead of time.
- Offers count one exact step; `/approvals` lists the command beside each one allowed.
- `preferences/tests.rs` now tests Postgres row-level security itself. The landing page says
  what these do: one exact command, no shortcut offered for a kind you always decide, and one
  switch for machine notifications.

### The phone, made for one person (increment 119)
- The app's frame says who is signed in: the person's mark in the bar goes to their page, and
  the bar no longer repeats the tabs. Five tabs with icons (Home, Approvals, Boards, Machines,
  You); the Approvals tab and the installed app's icon count what waits (`GET /app/attention`,
  the Badging API). The frame keeps clear of the phone's edges (`viewport-fit=cover`).
- Home greets the person by name, its mascot's mood follows what waits, and one button reviews
  the approvals. An approval leads with its kind and project, then what, why and how to undo
  it in plain text, a time that reads "5 min ago", big Approve and Deny, and a note folded
  away. Notification controls moved under the requests.
- `/app/me`: who is signed in (their login, even on an account with no name), their
  organisations and roles, this phone's notifications, preferences and Sign out.
- Preferences (`preferences.rs`, migration 0020): what to call them, light or dark, how long
  "approve and allow" lasts (7, 30 or 90 days), whether kinds are offered, which kinds always
  wait for them, and whether machines may push to them. One row per person under row-level
  security, versioned JSON read through `upgrade`, fields from a newer hub kept. Every change
  is `preferences.changed` on the tenant's chain, so signals sinks see it.
- A kind set to always ask is never offered, cannot be allowed by that person from any form,
  and saving stops what they already allowed for it. "Allow" and offers last what they set.
- Fixed: an approval from the account's own AI read "ai asks"; it reads "Your AI asks".
- Tests: `preferences/tests.rs` on SQLite and under Postgres row-level security;
  `me_tests.rs` over HTTP on both; `tests/app_browser.py` at iPhone size: greeted by name, the
  count on the tab, a request at a glance, allowed ahead of time, and a name, dark and a
  shorter allow followed by every screen.

### Approving ahead of time (increment 118)
- `approval_request` takes `kind` (`restart`, `deploy`, `edit-file`, ...) and `target` (a
  machine, a service); the ticket carries them as labels and `/approvals` shows them.
- **Approve, and allow {kind} on {target} for 30 days** on `/approvals` approves the request
  and grants a standing approval on that board. A later request of that kind and target is
  approved at once by `standing:<id>`, with no push to any phone, and the answer names the
  standing approval that covered it. Without a target it covers the kind on the whole board.
- Only a person grants or stops one (`humans_only` for agents); 1 to 90 days; at most 50 live
  per board; every grant and stop is on the board's chain. `/approvals` lists them per project
  with **Stop**, and offers a kind after 3 approvals in 30 days with no denial.
- Settings changes now run in one transaction on Postgres boards and one write on file
  boards (`Board::edit_settings`), so two grants at once never lose one.
- Tests: `board/standing_tests.rs` on file and Postgres boards (clock moved past expiry);
  `ahead_tests.rs` over HTTP on SQLite and Postgres, including a cross-site form refused.
- The landing page now describes organisations and roles, ClickHouse in the self-host
  compose, statistics and signals, approving ahead of time, and two items under Next.

### Signals: one versioned event stream for sinks (increment 117)
- `devagotchi.signal/v1` (`signals.rs`, `docs/signals.md`, JSON Schema in
  `docs/signals/v1.schema.json`, generated from the type and held equal by a test): every
  board event (tickets, approvals, issue context), every tenant event (organisations,
  members, roles, teams, invites, accounts) and every tool call with its outcome, each with
  a stable `id`, `source`, `kind` and `at_ms`, and `tenant`, `owner`, `project`, `actor`,
  `ticket`, `target`, `operation`, `outcome` where they apply.
- `signals.sinks` in the config: HTTPS endpoints (or http to this machine or a private
  service name) that take NDJSON batches of up to 500, with a bearer token and an
  HMAC-SHA256 signature from environment variables the config names. `metadata` (the
  default) never carries `data`; `full` does. Each sink keeps its own position per scope
  (`signal_cursors`, migration 0019), so delivery is at least once and in order within a
  board, a tenant or the audit chain, and a sink that is down falls behind alone, backing
  off up to a minute, holding back neither the hub nor another sink.
- `/healthz` `signals`: each sink's `ready`, `degraded`, `sent`, `waiting`,
  `oldest_waiting_secs`, `last_error`, never a token, a secret or a signal; never counted
  against the hub's health. Compose: `DEVAGOTCHI_HUB_SIGNAL_SINKS`, `DEVAGOTCHI_SIGNAL_TOKEN`
  and `DEVAGOTCHI_SIGNAL_SECRET`.
- Tests: `signals/tests.rs` (the published schema, timestamps, and on Postgres two sinks
  against a stand-in receiver: down, behind and reported, then every signal once, signed,
  `metadata` without the private text that `full` gets, and a sink's URL policy);
  `tests/signals_probe.py` in e2e: the sink is down through every other probe, the hub
  stays healthy and reports it, then listening it gets every signal once.

### AI development contracts and private session capture (increment 118)
- Add canonical root instructions, provider discovery/hook adapters, PR/plan templates
  and versioned `.ai` lifecycle, policy, capture and evaluation guidance.
- Add `devagotchi ai` local operator controls, opt-in private journal, native lifecycle
  capture, authorized incremental JSONL import, paged export and integrity verification.
  Raw content requires separate informed consent; exports remain partial and are not
  automatically eligible for training.
- Record a researched cross-project training-data standard and the remaining curation,
  rights, reproducibility and evaluation work; do not imply those pipelines are built.
- Keep release mode pre-release and alpha readiness unconfirmed. Main integration does
  not promote production or replace actual-client acceptance.

### Organisations on the hub's pages (increment 116)
- `/orgs` lists a person's organisations and makes one; `/orgs/{org}` shows its projects
  (who sees each, its own members, its events of the last 7 days when the hub exports to
  ClickHouse), its members and roles, its teams and its invites, with a form for each change
  an admin may make. The calls are `orgs.rs`'s, as the API makes them: the same checks, the
  same chain. Every form posts from this hub's pages only; every word is the site's
  (`messages.orgs`, with built-in defaults, so a site without them still loads).
- An invite's link is shown once, on the answer that made it (`no-store`). `/invite` keeps
  its token in the browser through signing in first (`/assets/invite.js`, session storage,
  out of the address bar) and joins with one press. The Boards tab links to `/orgs`.
- Fixed: the ticket page's actions acted as a person for anyone who could open the board.
  They now ask `Hub::board_access`: a viewer or an agent's role is refused and told why.
- Tests: `orgs_tests.rs` drives the pages through the whole router on SQLite and Postgres;
  `tests/orgs_browser.py` in the Chrome job: two people sign up, an organisation, a project,
  a team and an invite, the invite kept through signing up, the board and its ticket, a
  viewer's next comment refused, and the page at a phone's width.

### Board events in ClickHouse (increment 115)
- `clickhouse.url` (or `DEVAGOTCHI_CLICKHOUSE_URL`, `_DATABASE`, `_USER`; the password only
  in `DEVAGOTCHI_CLICKHOUSE_PASSWORD`) turns on the export of every board event from the
  Postgres outbox to ClickHouse (`warehouse.rs`): at least once, into a
  `ReplacingMergeTree` keyed by tenant, board and event id, counted with
  `uniqExact(event_id)`. The schema is made on first contact.
- ClickHouse down: the boards work, the events wait in Postgres, and `/healthz` reports
  `analytics` degraded with `pending` and `oldest_pending_secs`, never counted against the
  hub's own health and never carrying the password. The exporter backs off up to a minute
  and drains the backlog when ClickHouse is back. Postgres functions `outbox_pending_tenants`,
  `outbox_backlog` and `outbox_resend` (migration 0018) answer across tenants without reading
  any tenant's rows.
- `GET /api/v1/projects/{project}/stats` and `/api/v1/orgs/{org}/projects/{project}/stats`:
  events by day and action, actors, and created-to-completed times, for anyone who reads the
  board. `devagotchi hub analytics-resend --config ABS_JSON` sends every event again.
- Compose: a `clickhouse` service (25.8, pinned by digest) on the compose network only,
  its password made once by `install.sh` and kept in `.env`; `check.sh` waits for the export
  to be caught up; `backup.sh` says how ClickHouse is refilled after a restore.
- Tests: `warehouse/tests.rs` against a stand-in ClickHouse (up, down, an answer lost) on
  Postgres, and against a real ClickHouse when `DEVAGOTCHI_TEST_CLICKHOUSE_URL` is set (the
  `hub (postgres)` job starts one with `tests/throwaway_clickhouse.sh`);
  `tests/analytics_probe.py` in the Linux e2e job: R1 step 9 against the real binary, a
  ClickHouse stopped and started mid-run, every event of the board in ClickHouse once.

### Organisations, members, teams and roles (increment 114)
- An organisation is a tenant of its own in the hub's store (migration 0017, `orgs.rs`):
  members with a role (owner, admin, member, agent, viewer), teams, per-project roles for a
  subject or a team, project visibility (`org` or `members`) and one-time invites (7 days,
  SHA-256 kept, never the token). Its projects are hosted boards named `<org>/<project>`;
  `board_bind` with that name makes one for a member.
- One resolver, `Hub::board_access`, answers every board tool, the web pages, the issue
  routes and the new API with the caller's role, read from the store on each call: a
  viewer's writes are refused `read_only`, an agent is never a person, a member and above
  decides approvals, an admin configures. A configured board keeps its grants (owner:
  owner, human grant: admin, other grant: agent) and can take more members from the store.
- `/api/v1/orgs/…`, `/api/v1/invites/accept` and `/api/v1/projects/…/members`, for a
  bearer token or a person's session (changes from this hub's own pages only). An AI
  client's token or a seat is refused `people_only` on every change. Nobody grants above
  their own role; only an owner makes an owner; the last owner stays. Every change is on
  the organisation's `tenancy_events` chain and the audit chain.
- Postgres: forced row-level security on every new table; `orgs_of`, `projects_of` and
  `invite_tenant` are `SECURITY DEFINER` functions that answer ids and roles only.
  `whoami` lists `orgs` and the organisation projects in `boards`.
- Tests: `orgs/tests.rs` on SQLite and Postgres (roles, last owner, teams, visibility,
  invites, the tenant chain, two owners demoting each other at once and two people taking
  one invite at once, row-level security); `orgs_tests.rs` end to end over HTTP;
  `tests/orgs_probe.py` in e2e against the real binary on Postgres, which proves a demoted
  member's AI is refused on its next call on the session it already has.

### Mail check and health (increment 113)
- `devagotchi hub check-mail --config ABS_JSON [--to ADDRESS]` (`auth.mode hub`) connects to
  `auth.email`'s mail server as `serve` would, negotiates TLS and signs in as its user,
  sending nothing; with `--to` it sends one email that says this hub's mail works, plainly a
  check and not a sign-in link. It prints the server's refusal and never the password.
  `deploy/compose/install.sh --email-from` runs it once the stack is up and shows the `--to`
  command to read a check email yourself; a refusal does not stop the hub.
- `/healthz` reports `mail`: `configured`, how the connection is protected (`tls`), the
  per-address limit and the last send (`ok`, `at`, and on failure the server's reply code or
  the step that failed, never an address or a body). Reported, not counted, like the issuer:
  a mail outage never marks the hub down.
- Docs: `deploy/compose/README.md` gets the mail walkthrough (env file, `--email-from`, the
  check, example URLs for Google Workspace, Fastmail and Postfix); `docs/auth.md` no longer
  says the hub has no mail sender, which is true of `auth.mode devagotchi` only.
- Tests: `mail::check` against the stub server sends nothing and meets the same refusals;
  the CLI's flags; `check-mail --to` end to end against the stub in `lib.rs`;
  `/healthz` `mail.last_send` after a sign-in link goes out in `provider_tests.rs`.

### Hubs under test run on Postgres (increment 113)
- `hub serve` keeps accounts and boards in Postgres (ADR 0001), so `tests/e2e.py` now
  requires `DEVAGOTCHI_HUB_STORAGE_URL` and says so at once instead of failing at "hub did
  not become ready"; `--no-hub` runs the broker and stdio adapter probes alone. A database
  holds one hub (migration 0007: a second hub's tables in `devagotchi` stop it), so every
  hub CI starts gets an empty database of its own: `tests/throwaway_postgres.sh` makes them
  on Linux (the e2e, host-install and hub Postgres jobs), the runner image's own PostgreSQL
  serves windows-2022 and windows-2025, and `ci-install-check.sh` and `.ps1` take
  `DEVAGOTCHI_HUB_JOIN_STORAGE_URL` and `DEVAGOTCHI_HUB_UPDATE_STORAGE_URL` for the second
  and third hub they start (and `_ROLE_` and `_IDP_` for the Linux installer's two hub
  roles). windows-11-arm
  has no PostgreSQL and runs `--no-hub`, and
  `ci-install-check.ps1` ends before its hub parts when the storage URL is empty. The
  browser scripts print the hub's log when it exits before it is ready.
- `deploy/linux/install-devagotchi.sh --role hub` takes the hub's Postgres from
  `DEVAGOTCHI_HUB_STORAGE_URL` in its environment the first time (`sudo env …`, never the
  command line) and writes it into `hub.json` as `storage.url`; without it the installed
  hub could no longer start. `deploy/linux/README.md` says so. The browser scripts open
  "Use a passkey instead" before pressing the passkey button, as the sign-in page now keeps
  it behind that summary.
- Hosted boards: a unique violation inside a SERIALIZABLE transaction counts as a collision
  and the transaction runs again (`store.rs` `collided`). Two agents writing issue context at
  once both computed the next note `seq` from the snapshot they began with; Postgres reports
  that as `board_notes_pkey`, not as a serialization failure, and the second write came back
  503 instead of as the first's receipt.
- `tests/deploy_scripts.sh` runs on the hub image built from the commit under test, served
  by its local registry as the track `install.sh` follows, not on the image GHCR publishes:
  that image exists only once the commit is on main, and the repository's owner changed
  before its first publish there.
- `rmcp` 3.5.1 to 3.9.0 for RUSTSEC-2026-0457, -0461 and -0462 (its OAuth client's SSRF
  filter, the streamable HTTP server's tool schema cache, the streamable HTTP client's
  response buffering). RUSTSEC-2026-0459, bundled SQLite before 3.54 through
  `libsqlite3-sys` 0.37, has no fix sqlx-sqlite 0.9.0 can take yet and is recorded in
  `deny.toml` with its reason; `cargo deny` is clean again.
- `tests/hub_probe.py` expects the 22 board tools (`board_attach`, `board_issue_context`,
  `board_issue_checkpoint` joined); `board_issue_checkpoint` carries `readOnlyHint` like
  every other tool. `tests/board_probe.py` asserts the hub's tickets are in Postgres and not
  in the configured directory's local board, which the hub never opens.

### Windows upgrade over a logon-started broker (increment 95)
- `deploy/windows/install-devagotchi.ps1` re-run as an upgrade no longer aborts with
  "Clear-Content : The process cannot access the file …\logs\broker.log" (a Windows
  PC, 2026-11-05). Stopping the broker or the link now also stops the `powershell.exe` /
  `pwsh.exe` wrapper the HKCU Run entry starts it with (its command line names this
  root's `current\devagotchi.exe` and the same role), waiting up to 10 s for each.
- Starting the broker or the link never fails on a held log: clearing it is retried for up
  to 10 s, then the start goes to a fresh `<name>-<yyyyMMddHHmmss>.log` beside it, and the
  installer reports that path. The Run entries, install paths and config are unchanged.
- Test: the Windows installer check (PowerShell 7 and 5.1) stops the installed broker,
  starts it with the Run entry's own command line, holds that wrapper as it was held on that PC,
  re-runs the installer as an upgrade and asserts it exits 0, the wrapper is gone and the
  broker answers the registered MCP command.

### Shell scripts on Windows run in Git Bash (increment 94)
- On Windows, a `run` or `operation_start` command line whose first token (unquoted) ends in
  `.sh`, or is `bash`, `sh`, `bash.exe` or `sh.exe`, runs in Git for Windows' bash.exe as
  `-c <line>` instead of PowerShell. A line that starts with a `.sh` path runs that script
  with the same bash (`"$BASH" <path> <rest>`), since Git Bash treats a file without `#!`
  as not executable; an unquoted path with backslashes is single-quoted so bash keeps them.
  Every other line still goes to PowerShell, unchanged. No file association or system
  setting is changed.
- bash.exe is found in this order: `DEVAGOTCHI_BASH` (when it is a file), Git under
  `%ProgramFiles%`, `%ProgramFiles(x86)%`, `%LOCALAPPDATA%\Programs`, then beside the
  `git.exe` on `PATH`. A bash.exe under System32, SysWOW64 or Sysnative (WSL) is never used.
- No Git Bash: the start is refused before anything is spawned, with code
  `shell_unavailable` and "This command runs a shell script, and this Windows machine has no
  Git Bash. Install Git for Windows (winget install --id Git.Git -e) and run it again."
- The `run` tool (hub and stdio adapter) says so in one sentence.
- Tests: detection and lookup order on every OS (`execution::platform::git_bash`), and on the
  Windows runners a real `ok.sh` run through the platform's command path printing `ok`.

### Is the live hub working? (increment 77)
- `tests/live_check.py --hub URL [--site URL]` checks a deployed hub from the outside, as an
  AI app and a person reach it: health and builds, `/mcp` answering 401 with its metadata,
  the OAuth metadata, the Connect page (hosted or owner-only), the join line and the build
  sums, and the public pages with `/llms.txt`, `/robots.txt` and `/sitemap.xml` (including
  whether AI crawlers are blocked). It only reads; it never presses Connect. With `--token`
  it also opens an MCP session and calls whoami, machines and workflow_list.
- `.github/workflows/live.yml` runs it every hour and on demand against the repository
  variables `DEVAGOTCHI_LIVE_HUB` / `DEVAGOTCHI_LIVE_SITE` / `DEVAGOTCHI_LIVE_CLIENT` (skipped
  when unset) and writes the result to the run summary.
- First receipt: `verification/live-check-app-devagotchi-2026-11-04.json`, 12 of 16 passing.
  The four failures are the marketing host redirecting its llms, robots and sitemap files to
  the app host (increment 76 fixes it) and the zone's edge blocking AI crawlers in robots.txt.

### The public pages at the site's marketing domain (increment 76)
- The public pages' canonical links, `og:url`, the landing page's JSON-LD `url`s, the
  sitemap and `/llms.txt`'s page links are at `https://<site.json product.domain>` when the
  site names one (`discovery::site_base`), else at the hub's `public_url` as before. For the
  built-in site that is https://devagotchi.com, so the marketing site is the canonical one
  and app.devagotchi.com stays the app.
- `/llms.txt`, `/llms-full.txt`, `/robots.txt` and `/sitemap.xml` answer on the marketing
  host as on the hub's own, with no redirect, and robots names the sitemap and `/llms.txt`
  of the host it was asked on (`Host`, which only picks between the two configured
  addresses). What only the hub has stays at `public_url`: the MCP address, the join lines,
  the setup links, the poster.
- `site.json` `product.domain` must be a host name (no scheme or path); `check-site` says so.
- Tests: both hosts, a host in another case, any other host (never echoed), a site with no
  domain, and the neutral site at its own domain.

### The Shippin Network: "Yes" in the chat links the account (increment 73)
- `site.json` `offers`: the network a site belongs to and its free offerings, each a name, a
  one-line description and a learn-more URL (either may be empty). The built-in site belongs
  to the Shippin Network and has it on: RROFLOW, wardenmesh, Vaultix, devscif, the
  shippin.cloud free tier, shippin.bot and shippin.app. `"enabled": false`, an empty list or
  no block removes all of it: the landing section (`network`, after the extended services,
  not on a hub that signs in through Nomen), its rail entry and timeline, the tools, the
  instructions' sentence and the `/offers/` page. The neutral site has none.
- MCP tools `offers` (the offerings, the one question to ask, and `not_asked`, `pending` or
  `linked`) and `offers_accept {consent}`. Their descriptions and the instructions say: offer
  once, after the first machine works, never push. The consent is kept verbatim with the time
  on the tenant's chain (`offers.accepted`) and in `tenancy_offers` (migration 0012, add-only,
  both engines, row-level security, `devagotchi.offer_tenant` for the link). Listed and
  served only while the site's offers show, on a hub with its own accounts.
- Linking: with `shippin.provisioning` (a Nomen API origin, an organization, and a service
  user's token from the environment or a 0600 file, never the config) and an email the hub
  verified, the hub finds the Nomen user with it (`POST /v2/users`) or makes one
  (`POST /v2/users/new`, email verified) and links it as the account's Shippin sign-in with
  no click. Otherwise one link, `/offers/<token>`: one tap joins the browser to an unsecured
  account (a secured one signs in first) and goes on to Sign in with Shippin, which links it;
  `offers` then says linked (`offers.linked`). Robots keep out of `/offers/`.
- Tests: consent kept verbatim (and refused when empty, too long or with control
  characters), provisioning against a fake Nomen user API (made, found, found unverified,
  Nomen down, no verified email), the one-tap link (preview, cross-site post, unsecured and
  secured accounts, linked, replaced, expired), on by default, gone completely when off or
  empty, the neutral site, and the offers table under row-level security, on SQLite and
  Postgres.

### The landing page, readable by AI agents and search engines (increment 72)
- The built-in landing page tells one story in plain words: your AI (Claude, ChatGPT, Codex,
  Cursor, Grok) gets your server through one HTTPS address, with an account made the moment it
  connects on a hosted hub and one line or one setup link per machine; then the extended
  services (approvals on your phone, setup links, the agents' board) and the security built
  in. No other product is named anywhere a person or an AI reads: the comparison section is
  gone from the built-in site (`compare` is optional in `content/landing.json`), and the
  README, `llms.txt`, the Windows installer's help and `apps/website` (its `/research` page and
  evidence ledger removed) no longer name one.
- New routes on every hub, made from its site and its `public_url`: `/llms.txt` (llmstxt.org
  format, from the new `content/llms.md`: the steps an AI follows to give its user a server),
  `/llms-full.txt` (that, with every public page inlined as Markdown), `/robots.txt` (every
  crawler may read the public pages; `/account`, `/operator`, `/go/`, `/oauth`, `/api`,
  `/join`, `/dist` and the other private paths are disallowed; names the sitemap) and
  `/sitemap.xml`.
- Every public page has a meta description (a page's own `description:` front matter, else
  the product's), a canonical link, and Open Graph and Twitter cards with the site's poster.
  The landing page carries JSON-LD: `SoftwareApplication` (from `site.json`'s new optional
  `software` block), `HowTo` for its steps and `FAQPage` for its questions, each only where
  the page shows them; a hub nobody owns yet asks not to be indexed. JSON-LD is data, so the
  CSP still has no `script-src`.
- The MCP instructions take `{hub}`, `{docs}` and `{llms}`, and name the product, its docs and
  its `/llms.txt`; the protected-resource metadata gives `resource_name`,
  `resource_documentation`, `resource_policy_uri` and `resource_tos_uri` (RFC 9728).
- Tests: each route and its content type, robots against the private paths, the sitemap,
  the llms.txt shape and its steps at the hub's own address (naming only tools the hub
  serves), the JSON-LD parsing and matching the page, every public page's head, the
  metadata and instructions, the neutral site showing none of the built-in one, and no other
  product named in the site, any served page, the hub's tools or the stdio adapter's.

### Connecting an AI app from a workflow (increment 69)
- Step kind `ai_client {client}` for Claude (claude.ai and the desktop app's custom connector,
  and Claude Code), ChatGPT and Codex, Grok and Cursor; default workflows "Connect Claude",
  "Connect ChatGPT", "Connect Grok" and "Connect Cursor". It is done when an AI client of that
  family (`analytics::funnel::client_family` of the name it registered with) has made a
  successful MCP call with one of the tenant's tokens: kept per tenant and family (migration
  0011, `tenancy_clients`, add-only, both engines, row-level security), written on the first
  call and at most hourly after, waking a `workflow_wait` the first time.
- The page shows that client's exact steps, from `content/messages.json` `workflow.clients`
  (checked by `check-site`): the hub's `/mcp` address to paste, `claude mcp add --scope user
  --transport http <name> <hub>/mcp` then `/mcp` → Authenticate, `codex mcp add <name> --url
  <hub>/mcp`, Cursor's `mcp.json` entry, each with a Copy button. A client marked
  `unavailable` there is offered as unavailable, with that text.
- An account nobody secured connects the new client in the browser that will open its
  sign-in page: "Use this browser for <client>" opens a session of the account there (the link
  is the credential, while it is live; audited), so the client's Connect lands on the same
  account. A secured account signs in on the client's page as usual.
- The phone step shows the link as a QR code (inline SVG from the `qrcode` crate: pure Rust,
  no dependencies of its own, passes `cargo deny`).
- Tests: the family of each client's registered name, the content checks, a step done only
  by a client of its family on this tenant (a wait returns the moment it is), the browser
  button and a secured account, a client the site marks unavailable, the QR code;
  `tests/workflow_browser.py` adds a second AI
  client (ChatGPT) whose sign-in in the person's browser lands on the same account and ticks
  the step in place.

### Setup links the AI hands over, with no sign-in (increment 68)
- MCP tools `workflow_list`, `workflow_start {workflow, machine_name?}` → `{id, link,
  expires_at, steps}`, `workflow_status {id}`, `workflow_wait {id, timeout_secs ≤ 60}`
  (returns the moment a step moves) and `workflow_cancel {id}`. A waiting tenant gets the
  early-access message; a tenant at its plan's machine limit is told so plainly.
- Workflows are content, steps are code: `content/workflows.json` (defaults in
  `site/default/`) lists each workflow's ordered steps by kind, `machine` (`os`: `linux`,
  `windows`, `docker` or `host`), `phone`, `secure_account` (optional, never blocks) and
  `done`; `check-site` refuses unknown kinds. The defaults: "Get started" (a machine with the
  OS picked on the page, the phone, then keeping the account), "Connect a Linux server",
  "Connect a Windows PC or laptop", "Turn on approvals on your phone", and "Connect a Mac",
  which says plainly that a Mac build is not available yet. A hub with no build for an OS
  offers no line for it.
- `<hub>/go/<token>` is the credential, as `machine_add`'s line is: random, stored only as a
  hash, bound to its tenant and workflow, expiring (`workflows.link_ttl_secs`, 30 minutes)
  and granting nothing once done or cancelled. A GET shows the steps and no code; "Get my
  command" is a POST that issues the single-use join code and shows the one-liner with a
  Copy button; the phone turns on from the same link. No sign-in anywhere: the WIP's device
  pairing and its sign-in requirement are gone. Keeping the account is offered after the
  first success, optional, to the browser that did it: Google or GitHub when configured,
  otherwise a passkey.
- The page follows the hub with a same-origin script (`/assets/workflow.js`), ticking steps in
  place and never reloading; without JavaScript, Check again; never `<meta refresh>`; phone
  width. Its top bar has no Sign in.
- Storage: migration 0010 (`tenancy_workflows`, add-only, SQLite and Postgres, row-level
  security). Workflow started, each line handed out, step done, completed and cancelled go
  on the tenant's audit chain; a tenant's first workflow started and first completed are
  analytics milestones beside the others.
- Tests: every kind, expiry, cancelling and replacing, a GET that spends nothing, no sign-in,
  keeping the account, early access, a plan's limit, a wait that returns early, a neutral
  site that shows no brand (SQLite and Postgres); `tests/workflow_browser.py` in Chrome (CI
  `e2e`): an AI starts a workflow, the link opens with no sign-in at phone width, Get my
  command, the runner joins with the page's line as is, the page ticks the step without
  reloading, a passkey keeps the account, and `workflow_status` reports it done.

### Every hub from the image hands out builds (increment 71)
- The hub image carries the Linux and Windows builds of its own commit (x86_64 and ARM64),
  both installers, `SHA256SUMS` and `VERSION` in `/usr/share/devagotchi/downloads`. A hub
  uses that directory when its config names no `downloads`, so on a fresh stack from the
  image `machine_add`'s `curl -fsSL <hub>/join/<code> | sudo sh` and
  `irm <hub>/join/<code>.ps1 | iex` work with no extra step. `downloads` in the config, or
  `DEVAGOTCHI_HUB_DOWNLOADS` over it, still names another directory; anywhere but the image
  nothing changes.
- CI: the image is now built by `release.yml` (`custom-hub-image`, calling `image.yml`) from
  that run's own cargo-dist archives, which `scripts/stage-downloads.sh` checks against their
  `.sha256` and lays down (every target or nothing) and the jobs pass on as an artifact. No
  network fetch at hub runtime. Each arch is brought up as a hosted compose stack with no
  downloads configured, and `tests/compose_join.py` has a person's AI connect, call
  `machine_add`, run the Linux line exactly as given on the runner, and run a command on
  the machine that joined; the Windows script is checked to name both Windows builds as
  served. Only then are main and release tags pushed to GHCR.
- A build from a checkout (`docker compose up --build`) carries no builds; `hub (compose)`
  keeps proving that path.

### The operator's analytics page (increment 67)
- `/operator/analytics` on a hosted hub, linked from `/operator`, for its operator only;
  anyone else, signed in or not, gets the 404 an unknown path gets (the CSV too).
- A range of 7, 30 or 90 days, as plain links (`?days=`; anything else is 30).
- Traffic: visitors and page views per day as a server-rendered inline SVG chart (one hue
  from the site's accent: pale bars for page views, the solid part for visitors; each
  day's numbers in its tooltip), the same numbers in a table, the top pages, referrers and
  UTM campaigns, and the device split.
- Funnel: visitors, then the accounts made in the range and how many of them were secured,
  let in, enrolled their first machine and ran their first command, each with the rate
  from the step before.
- Accounts: made by Claude, ChatGPT or Codex, Grok, Cursor or another app; the sign-ins
  that secured them; how many wait for early access now; how many tenants ran a command in
  the last 7 and 30 days. How long raw visits are kept, and any records dropped.
- `/operator/analytics.csv?days=N`: the daily totals behind the page
  (`day,metric,item,views,visitors`), formula-looking fields written as text.
- Finished days are read from `hub_analytics_daily`, today and any day not rolled up yet
  from the raw rows, as the writer would roll them (`analytics/report.rs`).
- Server-rendered, working without JavaScript, nothing third-party; colours and fonts from
  the site's `tokens.json` through `hub.css`, in light and dark (and forced colours).
  Every word from `content/messages.json` `analytics`, with defaults in `site/default/`.
- Fix to increment 66's writer: a day rolled up before all its visits were written (a
  queue backlog, a slow store, another hub instance) kept the short count forever, and a
  pass that ran while another let a day's visits go could replace that day's totals with
  zeros. Every pass now rolls each day inside the retention again from its raw visits; a
  day past it is rolled once more and its visits deleted in the same transaction; a pass
  that finds a day's visits gone keeps their totals and counts only the milestones again;
  a visit older than the retention is never written. Tests run the daily pass themselves
  (the writer's pass at start is skipped under test), so it no longer races them.
- `tests/analytics_browser.py` (CI, in Chrome): a visitor reads public pages, a person
  connects an AI client, enrolls a machine through `devagotchi link` and runs a command;
  the operator's page shows the counts and the funnel move, and the CSV holds them; anyone
  else gets 404.

### First-party analytics, counted by the hub itself (increment 66)
- A hosted hub (`tenancy.mode multi`) counts visits to its public pages (`/`, `/docs`,
  `/privacy`, `/terms`, `/support`) in its own request handling: no script, no cookie, no
  beacon, nothing third-party. Each `GET` answered `200` keeps the UTC day and hour, the
  path, the link's `utm_source`, `utm_medium` and `utm_campaign` (the rest of the query is
  dropped), the referring host (never the hub's own) and the device class (mobile, tablet,
  desktop). The visitor is an HMAC of the client address (`tenancy.trusted_proxies`
  decides which) and User-Agent under a key held only in memory and replaced each UTC day,
  so ids never link across days; no address or User-Agent is stored.
- Not counted: `Sec-GPC: 1`, `DNT: 1`, robots (a maintained list in
  `src/analytics/bots.txt`) and requests with no User-Agent, assets, `/healthz`, the APIs,
  anything not answered `200`, and the signed-in operator (the web bar marks their
  requests).
- Each tenant's milestones, once each with its tenant id, where each happens: made (with the
  AI client family from the OAuth client's name: claude, chatgpt for ChatGPT and Codex,
  grok, cursor, other), secured (with the sign-in), waiting and admitted, written in the
  account store's own transaction; the first machine enrolled (`link.rs`), the first
  operation (`operation_start` or `run` that started, with its latest kept a day at a
  time) and the first board (`board_bind`) through the queue. Never for the home tenant.
- Migration 0009 on both engines, add-only: `hub_analytics_views` (raw visits),
  `hub_analytics_events` (milestones, keyed by tenant and kind), `hub_analytics_daily`
  (daily totals, kept). Hub-scoped like `hub_secrets`, granted to `devagotchi_hub`.
- Writes never slow or fail a page: a bounded queue, one writer in batches, a full queue
  drops and counts (said in the log). Every hour the writer rolls each finished day into
  daily totals and deletes raw visits older than `analytics.retention_days`.
- Config: `analytics.enabled` (default true) and `analytics.retention_days` (default 90, 1
  to 3650); `DEVAGOTCHI_HUB_ANALYTICS` (`on`/`off`) and
  `DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS` override them, passed through by
  `deploy/compose` and set by `install.sh --analytics`/`--analytics-retention-days` (and
  `hub-up.sh`).
- Pages may hold `::: analytics` and `::: no-analytics` blocks (shown only where the hub
  counts, or does not) and `{retention_days}`. The default privacy page now says exactly
  what is counted (no cookies, no third-party scripts, no address or User-Agent kept, a
  daily-rotating id, GPC and DNT honoured, the retention, each account's milestones) and
  keeps its "no analytics" sentence only for a hub that counts nothing.

### The default privacy page says how people actually sign in (increment 65)
- `site/default/content/privacy.md` no longer says everyone signs in through Shippin
  (id.shippin.cloud). It names every way a hub may offer (passkey, Google, GitHub, an email
  link, Shippin) and what the hub keeps for each: a passkey's public key; the account ID and
  email from Google, GitHub or Shippin, never their tokens; an email link only as a hash; and
  Shippin's tokens, encrypted, only on a hub that uses Shippin for every sign-in.
- It now also covers what the hub keeps since the hosted hub: the account made at first
  connect (temporary until secured, ending after 14 days unused), its plan and early-access
  state, the record of changes to it, the one-hour keyed hash of a network address for rate
  limits, the push address for phone notifications, and that a board belongs to the account
  unless it signs in through an organization. Content only; no code changed.

### The operator page: letting people in (increment 64)
- `/operator` on a hosted hub, for its operator (the hub's owner, signed in) only; anyone
  else, signed in or not, gets the same 404 an unknown path gets.
- A status line: what `site.json` `early_access.mode` is now, and how to change it (edit
  `site.json`, then `hub-up.sh --site DIR --site-only`). The mode stays config.
- Waiting: each tenant's joining date, its sign-ins (provider and verified email), whether
  it is secured, the AI app that made it and its last activity. Check one or many, pick each
  one's plan on its row (the site's plans, the default selected), and one button lets them
  in; their next MCP call works.
- Let in: each tenant's plan with a change-plan control on its row, its use against the
  plan's limits (machines, projects, AI apps), and when and by whom it was let in.
- Server-rendered forms that work without JavaScript, labelled for screen readers, taken only
  from the hub's own page like the other forms; every word from `content/messages.json`
  `operator`. The owner's account page links to it.
- The operator's reads go through `devagotchi.tenants_in` (ids in one state) and then one
  transaction scoped to each tenant (`accounts/operator.rs`); admissions and plan changes go
  through `admit` and `set_plan` (increment 63), on both tenants' chains.
- The hub's pages without JavaScript, in Chrome: page transitions (`@view-transition`) are
  declared only with scripting on, since a page reached by one with JavaScript off kept the
  transition's layer over it and every click landed on that layer; smooth scrolling, meant
  for the landing page, no longer animates every page's scrolling (it made controls in a
  scrolled table move under the pointer). The operator page's tables wrap long ids instead of
  scrolling sideways on a desktop screen.
- Tests: `web/operator_tests.rs` (404 for everyone else, the lists, letting in on a plan,
  the next MCP call working, plan changes, foreign posts refused, SQLite and Postgres; a
  neutral site's operator page names no brand) and `tests/operator_browser.py` (Chrome,
  JavaScript off and a phone's width for the operator page: an operator lets a waiting
  person in, and the person's next MCP call works).

### Early access and plans, enforced by the hub (increment 63)
- `site.json` `early_access.mode` now decides who gets in on a hosted hub
  (`tenancy.mode multi`). `open`: a new tenant is let in when it is made. `early_access`: a
  new person still gets their account on first connect and can secure it as before, but
  their tenant waits until an operator lets them in. While it waits, `whoami` answers
  (`access: waiting`, `waiting_since`, `access_note`) and every other MCP tool answers with
  one message from `content/messages.json` `access.waiting` instead of acting; no machine is
  added or enrolled (`machine_add`, Add a machine, `/api/v1/machines`, `/enroll`, the link)
  and no board is written. `/account` and `/api/v1/me` show the waiting state and when they
  joined.
- Switching `early_access` to `open` lets every waiting tenant in on its next request,
  recorded as `open sign-up`; switching back never puts anyone back. The home tenant and
  every tenant from before this change are in.
- Each tenant has a plan: the plan `site.json` marks `"default": true`, else the first. The
  hub enforces `plans[].limits` per tenant: `projects` (boards bound), `machines` (machines
  added, enrolled or with a live code) and `clients` (AI apps connected at once). Reaching
  one is refused with `plan_limit`, naming the plan, the limit and the count and pointing to
  the plans (`links.plans`, else `/#plans`). `check-site` refuses any other limit name
  (`idle_days` included: the hub does not count it), and more than one default plan. A plan
  id the site no longer lists reads as the default plan, logged once. `price` stays text.
- Storage: migration 0008 (add-only, Postgres and SQLite in step) adds `tenancy_access`
  (state, `waiting_since`, `admitted_at`, `admitted_by`, plan), one row per tenant, under
  forced row-level security like the tenant's other rows. The operator's lists go through
  `devagotchi.tenants_in`, which answers the ids of the tenants in one state and nothing
  else; each tenant's details are read scoped to that tenant.
- Every admission and plan change is recorded in the tenant's chain and the home tenant's,
  the operator as actor. A tenant let in gets the "you're in" email
  (`access.admitted_email`) at its first verified address when `auth.email` is configured;
  otherwise its account page says it.
- Tests: waiting tenants refused on every MCP tool, `/enroll`, `/api/v1/machines`, Add a
  machine and the board, then let in and served; both mode switches; limits at the
  boundary; default and fallback plans; the migration on both engines with row-level
  security; the email; `check-site` refusing unknown limits; the neutral site's new copy
  names no brand.

### Deploying the hub's site directory (increment 62)
- Compose mounts the site directory `DEVAGOTCHI_SITE_DIR` names on the host into the hub,
  read-only, and tells the hub only when it is set (an empty `site/` stands in otherwise,
  and the hub serves its built-in site). The hub follows the directory, so a change is
  served on `docker compose up -d hub` (or on its own, within seconds) with no rebuild.
- `install.sh --site DIR` checks the site with the hub image (`devagotchi hub check-site`)
  before anything goes live, then puts it in `site/` under `--dir` in place and names it in
  `.env`; a re-run keeps it. `--site-only` puts a site alone on a hub already installed;
  `--no-site` goes back to the built-in one.
- `hub-up.sh --site DIR` packs a site on the Proxmox host, pushes it into the container for
  `install.sh` and removes it after; `--site DIR --site-only` pushes a site change alone
  (no `--domain`, no snapshot, no reinstall).
- Tests: `tests/deploy_scripts.sh` (real Docker, CI) puts the neutral site in place, serves a
  change after `docker compose up -d hub`, refuses a broken change while the hub keeps its
  site, refuses a bad `--site` before it is live, keeps the site on a re-run and goes back
  with `--no-site`; `tests/proxmox_hub_up.py` checks the site goes into the container and
  out again, and that `--site-only` touches nothing else.

### Nothing hardcoded: the hub's site is content and tokens, from a directory (increment 61)
- Every word, name, link, colour and picture the hub shows comes from its site instead of the
  code: the landing page, `/docs`, `/privacy`, `/terms`, `/support`, the bar and every page's
  title, the sign-in email, the passkey prompt, the installed app's manifest, icon and
  notifications, the board's getting-started ticket, the terminal's client name, and the MCP
  server's name and instructions. `engine/hub/src` holds no brand, domain or operator; a test
  walks its modules and fails on one (wire names such as `X-Devagotchi-Seat` excepted).
- A site directory (`site.dir` in the config, or `DEVAGOTCHI_SITE_DIR`): `site.json`
  (product, operator, links, sign-in order and labels, the landing page's sections in order
  and on or off, the MCP display, plans, services, early access, which assets are used),
  `tokens.json` (colours light and dark, type, radii, layout, self-hosted fonts, read by the
  stylesheet as custom properties), `content/landing.json` (every section's copy, with a
  little inline markup and placeholders), `content/messages.json`, the public pages in
  Markdown, and `assets/` served from the hub at `/assets/<name>?v=<hash>`, so the CSP stays
  `'self'`. Only `site.json` is required; anything left out is the built-in site's.
- The hub checks the whole directory at start, rendering every page for every kind of hub:
  a bad one stops the start with what is wrong and in which file. No HTML passes through
  copy, an SVG may not script or fetch, a token may not leave its declaration.
- The running hub follows the directory: a change is served within seconds once it checks
  out; one that does not is refused while the site it had stays. `devagotchi hub check-site
  DIR` runs the check alone. The stylesheet and manifest are revalidated (`no-cache`, ETag)
  instead of cached for an hour.
- Today's content is the built-in site (`engine/hub/site/default/`), compiled in: with no
  directory the hub looks and reads as before. New: a Plans section rendered from `plans`
  (the built-in site has the Free plan only, D21, and the section off), a Services section,
  sections of a site's own, and radius tokens. The setup video moved to the built-in site.
- `devagotchi login` and `devagotchi mcp --hub` default to the built-in site's
  `links.hosted_hub` (app.devagotchi.com, as before).
- Tests: a neutral site (`tests/fixtures/neutral-site`) drawn on every page of a running hub,
  the email and the MCP display names nothing of the built-in one; bad directories fail start.

### `devagotchi login` against a hub with its own accounts (increment 53)
- `devagotchi login --hub URL` (and plain `devagotchi login`, app.devagotchi.com) works
  against a hub in `auth.mode hub`: it failed there, since it spoke only the routes of
  `auth.mode devagotchi`. The CLI now finds the endpoints in the hub's RFC 8414 metadata
  (whose `issuer` must be the URL given) and does RFC 8628 device authorization; a hub in
  `auth.mode devagotchi` still opens an agent account at once, as before.
- The hub (`auth.mode hub`) is a device authorization server: `/oauth/device` (advertised as
  `device_authorization_endpoint`, client `devagotchi-cli` built in), the `device_code` grant
  at `/oauth/token`, and `/device`, where a person signed in with their passkey checks the
  code against the terminal and approves or cancels. Codes are 8 consonants, live 10
  minutes, work once and are stored as SHA-256; polls faster than every 5 s get `slow_down`.
  The tokens are the hub's own `dgh_`/`dgr_` pair, as an AI client's. New table
  `oauth_devices` (migration 0004, SQLite and Postgres).
- The CLI learns the account from `/api/v1/me` (hub tokens are opaque), refreshes at the
  metadata's token endpoint and `logout` revokes at its revocation endpoint (it tried
  Nomen's path before, for hub accounts too).
- `tests/device_login_browser.py` (CI, `e2e` on ubuntu-24.04): the real binary signs in
  through Chrome with a virtual passkey, relays an MCP session as the account, refreshes,
  logs out, and is cancelled.

### AI clients connect to a hub-mode hub, proven with real clients (increment 52)
- **Connect worked in no real browser.** The consent page at `/oauth/authorize` carried the
  pages' `Referrer-Policy: no-referrer`, under which a browser sends its form POST with
  `Origin: null`; the hub refused that as "Not from this hub's page", so no AI client could
  be approved on a hub in `auth.mode hub` (app.devagotchi.com included). The page now sends
  `same-origin`: its own POST keeps the true origin, and no other site, the client's
  included, gets a referrer. The origin check is unchanged (`Origin: null` is still refused).
- **`whoami` failed in SDK-based clients.** Its output schema required `provisional_warning`,
  which the hub leaves out when false; the MCP TypeScript SDK (Claude Code, most editors)
  checks `structuredContent` against the schema and refused every `whoami` call. The field is
  now optional in the schema, and a test holds what `whoami` writes to what it advertises.
- `tests/clients_oauth.py` (CI, `e2e` on ubuntu-24.04): a new hub claimed in Chrome with a
  virtual passkey, a recording proxy at its public URL, then the MCP authorization flow
  driven by hand (RFC 9728, 8414, 7591, PKCE, 8707, 9207, refresh rotation, 7009), by the
  official MCP TypeScript SDK and by the Codex CLI (`codex mcp add`, `codex mcp login`, and
  Codex's app server listing tools and calling `whoami`), consent approved in the browser.
  Both clients are locked in `tests/clients/package-lock.json`, and Dependabot brings their
  new releases as PRs. The run is recorded in `verification/clients-oauth.json`.

### hub-up.sh re-runs over its own stack (increment 51)
- `deploy/proxmox/hub-up.sh` refused a second run: the hub it had installed holds the port,
  and it stopped on "something still listens". It now goes on when that port is published
  by its own stack's hub (`docker compose port hub` in `/opt/devagotchi-hub`), so a re-run
  updates the stack in place, as its header says. Anything else on the port still stops it
  before anything is installed. `tests/proxmox_hub_up.py` covers both.

### The hub stack's container names (increment 50)
- `deploy/compose/compose.yaml` names each container for its service alone:
  `devagotchi-hub`, `devagotchi-postgres`, `devagotchi-caddy`, no `-1`. The prefix is the
  Compose project name, so `docker compose -p NAME` still runs a second stack beside it.
  The next `docker compose up` recreates the containers under the new names; the volumes,
  and so the database and the hub's state, stay.

### Dependencies (increment 43)
- base64 0.23.1, getrandom 0.4.3, tokio-tungstenite 0.30 (the link's WebSocket), rusqlite
  0.39 (libsqlite3-sys 0.37), aws-lc-rs 1.19 (aws-lc-sys 0.47), tokio 1.54.1, uuid 1.29,
  tauri-build 2.7.4, and actions/checkout v7.0.1, actions/setup-python v7.1.0 and a newer
  taiki-e/install-action v2 in CI.
- rusqlite 0.38 moved its u64 and usize conversions behind the `fallible_uint` feature; it is
  on, so they behave as before: values up to i64::MAX are stored, and larger ones are refused.
- rusqlite stays at 0.39. 0.40 and later need libsqlite3-sys 0.38, and sqlx 0.9 accepts only
  versions below 0.38, which both link to the same SQLite.

### The landing page (increment 45)
- `/` signed out is Devagotchi's product page on every hub (`engine/hub/src/site/web/landing/mod.rs`):
  the hero with a diagram of AI apps, the hub, the phone and machines dialing out; how it
  works in three steps; Desktop Commander side by side, each of its facts cited to a section
  of `docs/desktop-commander-teardown.md` (commit c2b8795) or the plan's §14; features; this
  hub's own MCP address and the connector steps; self-hosting with Docker Compose; what is
  coming (the Iroh mesh, secrets and devspaces), labelled as not built; questions; a closing
  call to action. A hub nobody owns shares the hero and still offers only the claim.
- Static HTML and inline SVG under the plain pages' CSP (no script, no inline style, nothing
  from another origin), light and dark, phone to desktop. The top bar carries the app icon's
  pet inline. `hub.css` gains the landing styles; the shared colors move a little cooler.

### Two account modes side by side (increment 42: PR #79 merged beside hub mode)
- `auth.mode hub` (passkeys, the hub's own OAuth for AI clients, the browser claim, SQLite or
  Postgres) and `auth.mode devagotchi` (PR #79: provisional AI accounts, upstream sign-in,
  `identity.rs` and `oauth.rs`) both parse and serve. Each mounts its own `/claim`,
  `/.well-known/oauth-authorization-server` and OAuth routes, so the router builds in every
  mode (a test builds it for each). `auth.mode hub` keeps its claim, owner link, OAuth for
  AI clients, SQLite and Postgres storage and `/healthz` as they were: `/healthz` reports
  `auth`, and `/api/v1/admin/settings` is served, only in devagotchi mode.
- Shared by every mode, as PR #79 made them: the `machine_add` MCP tool, `POST /enroll`,
  `/join/<code>.compose.yml` and `.host.sh`, and `/dist/SHA256SUMS`.

### Claim a new hub in the browser (increment 41, plan 16c)
- A hub with its own accounts whose config names no owner, and whose owner has no passkey,
  prints a claim link to its log at each start (`/claim#XXXX-…`, 120 random bits, only its hash stored, a day by default:
  `auth.tokens.claim_secs`; only the newest works). `/claim` takes the code, names the owner
  and makes their passkey in one step, and signs them in; the first passkey ends the code.
  `devagotchi hub owner` on the host still works, and also ends it.
- The landing page (`/`) of an unclaimed hub offers only the claim; once claimed, sign-in
  and this hub's own MCP address. `/docs` gives this hub's address and, on a hub with its
  own accounts, the connector steps with no client ID (the AI registers itself).
- Store migration `0003_claim` (SQLite and Postgres): the `claim_codes` table.
- CI runs the browser tests (`tests/claim_browser.py`, `tests/passkey_browser.py`) in the
  runner's Chrome with a virtual passkey on ubuntu-24.04, Playwright pinned by hash.
- `/docs` no longer names the hosted hub's Nomen client ID on other hubs.

### Promote a hub, and its downloads (PR #79)
- `promote-hub.sh --artifact` installs a local or CI tarball on the live hub:
  it copies `install-devagotchi.sh` into the container, stages `/dist` before
  the hub starts, rolls a snapshot back with `pct rollback --start`, and
  passes `--ssh-key`, `--ssh-opts`, and `SSH_OPTS`. `--dry-run` prints the plan.
- `/dist/SHA256SUMS` is the checksum list the hub checked. `devagotchi hub
  setup-code --config` prints the `dg_` owner id and the claim URL when an
  owner already exists. An upstream's sign-in button uses `display_name`, or
  the name with its first letter capitalized.

### Devagotchi accounts, and the hub as the authorization server
- The hub can be its own OAuth 2.1 authorization server (`auth.mode` `devagotchi`).
  Accounts, personal workspaces, and linked sign-ins live in the hub state directory.
  A verified email links a second provider to an existing account. An unverified email
  does not. Claude, ChatGPT, and Cursor register a public client here (dynamic client
  registration), use PKCE S256, and receive a JWT the hub signs and checks locally.
  Nomen is an optional upstream provider, not a requirement. `auth.mode` `nomen` is
  unchanged.
- `owner` and grants that still name an identity-provider subject are adopted once
  (`auth.legacy.issuer`, or `issuer|sub`) and stay stable. Machines enrolled to that
  subject move with the account. The config file is not rewritten.
- `devagotchi login` uses device authorization against the hub (`https://app.devagotchi.com`
  by default). `--issuer` still signs in directly with an upstream issuer.
- `/healthz` `auth` reports the identity store, the signing key, and each upstream
  provider's discovery. `docs/auth.md` is the operator page. `docs/deploy.md` and
  `deploy/linux/promote-hub.sh` describe staging, smoke, production, and rollback.
  Nothing in this change deploys.
- A devagotchi.com profile links to a Devagotchi account only when a hub token carries
  the same verified email (`apps/website/lib/hub-account.ts`).
- An AI can open a provisional account and add the person's machine before anyone
  finishes a sign-in. A remote connector's one Allow, or `POST /auth/agent/start`
  (`devagotchi login`), mints the account and tokens. `machine_add` returns the
  join line; the enrolled machine belongs to that account. A later claim attaches
  a sign-in to the same account, or merges it when the verified email already
  belongs to one. Unclaimed accounts expire. Creation is rate limited.
- Unclaimed accounts last 14 days by default (`auth.provisional` in `hub.json`).
  The owner, or a grant with `operator: true`, can change that lifetime, the
  per-IP rate, and the unclaimed cap at runtime with `GET`/`PUT
  /api/v1/admin/settings`. The saved row wins over `hub.json` on the next start.
  `whoami` warns from the live lifetime. Denied calls and changes are audited.
  Nothing in this change deploys. Staging for the promote script is a second
  instance on the operator's server, beside the first.

## 0.1.0 - 2026-10-31

The first release, at the operator's word (30 Oct 2026; tagged once the tool surface of
increments 34a and 34b had merged, 31 Oct). Devagotchi's local server serves 16 tools, the
hub the same file and command tools for every linked machine.

### Images the AI can see (increment 34b-3)
- `read_image` returns a PNG, JPEG, GIF or WebP file up to 3.75 MB (so its base64 stays under
  the 5 MB an AI client takes per image) as an MCP image block, with a line naming its type
  and size. The type comes from the file's first bytes, never its name; anything else is
  refused with `not_an_image`, a larger file with `too_large` at the first page. The image is
  read in the broker's ordinary 24 KiB pages (no contract change), so it works on any broker
  this release talks to. Local server and hub; the hub audits the path.
- It refuses an image over 8000 pixels on a side (`too_large`, read from the PNG, GIF, JPEG or
  WebP header): the Claude API refuses one, and a refused image stays in the conversation and
  fails every later request. Pages must join exactly and the file must keep its size and
  time, so pages of two files are never joined and a machine that misreports is refused, not
  followed; a text page that starts a byte late (an image's text metadata) is read again
  from its character's first byte. Some clients (ChatGPT, as of October 2026) do not show
  tool images to the model; the tool's description says so.

### Read by lines (increment 34b-2)
- `read_file` reads by lines, as Desktop Commander's does: `start_line` (1-based, or negative
  for the last lines) and `line_count` (default 1000, at most 5000; never more than the page's
  bytes). The answer says `start_line`, `next_line` and `total_lines`: exact for files up to
  8 MiB, and once a read from a known line number reaches the end. To read on, pass
  `next_line` as `start_line` and `next_offset` as `offset`: nothing is scanned again, so
  paging through a large file costs one page a call. A line longer than the page goes on by
  bytes. Local server and hub.
- The broker finds a start by scanning at most 256 MiB in 64 KiB chunks (`too_far` past that,
  pointing to `offset` or a tail), reads only up to the size the file had when the call
  began (a log growing meanwhile is read as it was; one that shrank answers
  `changed_while_reading`), and refuses a file that is not text with `not_text`. Escape
  counts as text now, so a coloured log reads as text by lines and by bytes.
- Every file request runs on the broker's blocking pool, so a large file never stalls jobs,
  waits or other callers.
- Contracts: `FileReadInput.start_line`/`line_count`, `FileContent.start_line`/`next_line`/
  `total_lines`; a broker from before this refuses them with `invalid_request`.

### The rest of Desktop Commander's file tools (increment 34b)
- `read_multiple_files` (up to 20 files in one call, each answered or its error reported),
  `get_file_info` (kind, size, modified and created times, read-only, Unix mode, a link's
  target, a text file's line count), `create_directory` (with missing parents; an existing
  directory is not an error) and `move_file` (same filesystem; refuses an existing
  destination unless `overwrite`, never replaces a directory, moves a link as itself), on the
  local server and on the hub for every machine.
- Contracts: `FileInfo`, `FileMkdir` and `FileMove` requests and the `Info` response; a broker
  from before this answers them with `invalid_request`.
- Under `granted`, directories are made one plain name at a time below a part that exists and
  is inside the workspace (a `..` in the part to make is refused, for `write_file`'s
  `create_dirs` too); a link is judged by where it lands, from where it is or would be after a
  move, and from its text when its target is missing (`write_file` no longer writes through a
  dangling link out of the workspace); a directory moves only when none of its links climbs
  with `..` or points outside. Moving a file onto another name of itself (a hard link, or a
  change of case where the filesystem ignores case) moves rather than reporting a
  replacement. The hub audits a move's destination, every path `read_multiple_files` asked
  for, and a refused route for `run` and `read_multiple_files`.

### The local server has the hub's tools, and runs as you (increment 34a)
- `devagotchi mcp` serves `run`, `read_file`, `list_directory`, `write_file` and `edit_file`
  (the hub's tools, names and inputs, without the machine's name) and `operation_list`
  beside the operation tools. An AI runs a command, or reads, writes or edits a file, in one
  call. The server is named `devagotchi` (was `desktop-bridge`), its instructions steer an AI
  to `run` and the file tools, and every tool has a title and read-only/destructive hints.
- A first `devagotchi start` (and so `setup` and an AI's first `devagotchi mcp`) writes
  `exec_policy: account`: the broker runs what the person's account can, shell lines included,
  as Desktop Commander does (trust by default, ruled 30 Oct 2026). An existing `broker.json`
  is kept; `"exec_policy": "granted"` narrows it again. Server installers keep their own default.
- `run`'s composition (start, one held wait, read) lives in `devagotchi-mcp` and serves both
  the local server and the hub. On the way, for both:
  - the cursor `run` gives for a command still running points past the output it already
    returned (it named the start of the last page, so following it repeated that page);
  - it reads only the output written by its first read, so a command still writing fast is
    not chased past the wait it was given, and stopping the call stops the reading too;
  - a broker that runs only granted programs refuses `run` with what works instead
    (`operation_start` with an executable, or `exec_policy` `account`), not with a field
    `run` does not have.

### Install in one line, for a person or their AI (increment 33b)
- README "Install": one line per system that installs `devagotchi` for the user from the
  latest release (cargo-dist's installers, `~/.local/bin`, no administrator rights) and runs
  `devagotchi setup`. Each line stops before `setup` when the download or the install fails
  (`bash -o pipefail`; PowerShell `try … catch { throw }`). The Windows line works the same
  from PowerShell, Command Prompt and Git Bash (the shell Claude Code uses there), and under a
  PowerShell 7 session, whose module path otherwise stops Windows PowerShell loading the
  installer's cmdlets. What it changes, said plainly for an AI to tell the person first (the
  binary, the PATH lines the installer adds, client configs, a background broker whose granted
  tools can do whatever the account can); how to update and to undo, in order; another MCP
  client's config; and which installer checks a checksum. `llms.txt` says the same. Marked
  unpublished until v0.1.0 exists.
- `devagotchi setup`/`connect` print the server's absolute command before saying they found
  no client, so another MCP client can be given it.
- The release gate (`.github/workflows/install-check.yml`, which `host` needs): on
  ubuntu-22.04, ubuntu-22.04-arm, ubuntu-24.04, ubuntu-24.04-arm, windows-2022, windows-2025
  and windows-11-arm, the README's own line, run from every shell there, installs from the
  very installers and archives `host` publishes, served on 127.0.0.1. Each shell must fetch
  its system's own archive (Git Bash on ARM64 Windows gets the x64 build, as documented), a
  failed download must stop the line before `setup`, `setup` sets up Claude Code (a stub
  records the call), Codex and Claude Desktop and its check passes, the broker is killed as a
  reboot would, and the command Codex was given starts it again and runs `git --version` to
  the end (`tests/install_check.py`, which runs only on a GitHub-hosted runner or a declared
  throwaway home, and stops only processes of its own install). A target dist builds with no
  runner fails it. `host` publishes a release only when every runner passed; pull requests
  run it too.

### One step for an AI client, no account (increment 33a)
- `devagotchi mcp` with no broker answering starts this user's broker in the background
  (`devagotchi start --background`) and uses it, so an AI client's whole config is
  `devagotchi mcp`, as Desktop Commander's is one `npx` line. The broker
  (`devagotchi_core::execution::detached`, native code in the platform modules):
  - has a session of its own (Linux), or no console, a process group of its own and is out of
    the caller's job where the job allows it (Windows), so a client closing its whole process
    tree leaves it running;
  - inherits nothing but the null device and its log: every other descriptor is closed on
    exec (Linux), and Windows gets an explicit inherited-handle list, so an AI client's pipes
    are never held open;
  - runs in its state directory with a pared-down environment: what programs need to find
    home, temp and tools, plus the SSH agent, proxies, extra CA certificates and toolchain
    homes jobs need; an AI client's own variables, tokens in an MCP `env` block among them and
    who it acts as (`DEVAGOTCHI_ACTOR`), do not reach it or its jobs (a broker started in a
    terminal keeps that terminal's whole environment);
  - writes to `<state>/broker.log` (0600); a broker that stops at once is reported at once with
    what it wrote (not an earlier start's lines), and one that holds the state but does not
    answer is reported as such.
  The state directory is made by the IPC layer that checks it, which also fixes `devagotchi
  start` on Windows for administrators (a directory they make is owned by Administrators and
  was refused). Two starts racing meet at the broker's instance lock; a broker is found by
  asking its endpoint, never by a remembered PID.
- `devagotchi start --background`: the same start, detached; returns once the broker answers.
- `devagotchi setup`: `connect` for every AI client found, with this machine's broker when no
  account is on file instead of asking to sign in first; an account whose sign-in ran out keeps
  its hub. Codex gets `startup_timeout_sec = 30`, since a first start may start the broker.
- `DEVAGOTCHI_BROKER_CONFIG` names the broker's config file alone. The Windows installer sets
  it and `DEVAGOTCHI_STATE_DIR` for the user, so plain `devagotchi mcp` and `setup` find its
  broker on D: instead of starting a second one, while the sign-in stays in `%APPDATA%`; it
  stops a broker started either way before replacing binaries.
- `devagotchi start` writes a first config through a temporary file of its own process.
- Windows: a broker started by an elevated administrator can be started again by the same user
  unelevated or from Git Bash. Its lock and journal, owned by the Administrators group when made
  elevated, were refused (`lock_permissions`) where the token's owner is the user. A private
  file may now be owned by that group too; its DACL must still grant the user alone.

### devagotchi.com sign-ins reach the hub (increment 31)
- `trusted_issuers: [{ "issuer", "audiences" }]` in the hub config: more OpenID Connect
  issuers whose signed JWTs the hub accepts next to `auth` (Nomen stays the primary). A token
  is checked by the issuer its `iss` names, with that issuer's keys; every other token goes to
  `auth`. https only, no duplicates, never beside `auth.mode dev`. Discovery runs at start.
- `POST /api/v1/machines` `{ "name" }`, bearer only: the same one-time owned code "Add a
  machine" issues, plus the hub's `/join` lines when it serves downloads, `Cache-Control:
  no-store`. The hub's cookie is not accepted there, so another site cannot mint codes.
- Verified: `cargo test -p devagotchi-hub` (121, including ES256 routing, a forged-key token
  refused, config rules, bearer-only issuing and the code joining for that account only).

### The hub speaks Nomen's own names (increment 31)
- Every scope the hub and `devagotchi` ask Nomen for, and the org claim the hub reads, use
  Nomen's spelling: `urn:nomen:iam:user:resourceowner` (claim
  `urn:nomen:iam:user:resourceowner:id`), `urn:nomen:iam:org:project:id:<project>:aud`, and
  `urn:nomen:iam:org:project:id:nomen:aud` for Nomen's own APIs in `connect-nomen`. RFC 9728
  `scopes_supported` follows, so MCP clients ask in the same spelling. The upstream
  `urn:zitadel:` names were accepted only through Nomen's compatibility layer; the hub no
  longer depends on it, and no longer reads the org from an identity provider that sends
  only the upstream claim.

### The hub connects itself to a Nomen (increment 30)
- `devagotchi hub connect-nomen --state-dir … --config … --client-id ID --project ID
  [--issuer URL]` joins the hub to a Nomen with its owner's approval and nothing else: it
  shows a code to confirm on any device through the `devagotchi-cli` app of the Devagotchi
  project (made by Nomen's deploy), then adds the hub's API app and browser app to that
  project with the approver's token. The API app's key is generated by Nomen, handed back to
  this process only and written to the state directory (0600); it never travels anywhere
  else. The config gets `auth` (mode `nomen`, the project as audience, the CLI and web apps
  as clients), `owner` (whoever approved) and `web`, is checked as a hub config before it
  replaces the old one (written whole, 0600) and the old one is kept beside it.
- It also makes `devagotchi-ai-connectors`, a public PKCE app with the claude.ai and
  claude.com MCP callbacks (no secret), lists it as a client and prints its id: the OAuth
  client id a claude.ai or claude.com custom connector to `<public_url>/mcp` takes.
- Again on the same project: the apps are reused, a fresh key is added and the clients
  already listed stay. Someone other than the owner approving is refused and changes nothing;
  so is a declined code.
- `account::Issuer::login_with_scope`: the device sign-in with a caller's scope.

### One line joins a machine (increment 29b)
- With `downloads` in the hub config (a directory of `VERSION`, `SHA256SUMS` and the build the
  hub runs), "Add a machine" shows one line per OS: `curl -fsSL <hub>/join/<code> | sudo sh` on
  Linux and `irm <hub>/join/<code>.ps1 | iex` on Windows. The script `/join/<code>` serves
  downloads that build from the hub's `/dist`, checks every file against the SHA-256 written
  into it, installs, makes the machine's key, enrolls (the code on stdin or in the
  environment, never an argument), sets `exec_policy: account` and starts the broker and the
  link at boot. Fetching it does not spend the code; enrolling does; a dead code's script only
  says so. The hub hashes the listed files at start and leaves `/join` off, reported in
  `/healthz`, when one does not match.
- `scripts/lay-down-dist.sh COMMIT DIR` lays down that directory from GitHub's build of a main
  commit: the four archives through `fetch-main-build.sh` (checksum and attestation), the
  commit's installers, `VERSION` and `SHA256SUMS`.
- `install-devagotchi.sh --exec-policy granted|account` and `install-devagotchi.ps1
  -ExecPolicy`; the Windows installer also takes the code from `DEVAGOTCHI_ENROLL_CODE`.
- CI: the Linux host-install job joins a bare account with the one line from a hub serving the
  runner's own build and runs a real operation through it.

### Add a machine from the browser (increment 29a)
- The Machines page (`/account`) has **Add a machine**: a signed-in person names a machine
  and gets a one-time code for it, shown once, valid 15 minutes, with the installer line for
  Linux and Windows. The machine that enrolls with it belongs to that account: only it sees
  and reaches the machine (`machines`, `whoami`, every routed tool) without anyone editing
  the hub's config, and only it can **Revoke** it. Names the hub config uses, names another
  account holds (or holds a live code for), and more than 16 machines per account are
  refused. The owner's phones are told when the machine joins, with its key's fingerprint.
- The link admits a machine the config does not name only with an account's code or as an
  account's enrolled machine; an operator's code still joins only a configured broker.

### Sign-ins survive a hub restart during a Nomen outage (increment 27b)
- The sign-ins Nomen confirmed are kept in `signins.sqlite3` in the hub's state directory:
  the token's SHA-256 (never the token), the account, and until when it may be honoured
  (the token's expiry, at most 12 hours after Nomen last confirmed it). A hub restarted
  while Nomen is down takes them back and honours them exactly as before the restart;
  while Nomen answers, Nomen decides, and its answer that a token is no longer good
  deletes the row. A store that cannot be written is logged once and never fails a
  sign-in.

### `devagotchi connect`: Claude Code, Codex and Claude Desktop in one command (increment 28a)
- Each client found on the machine (or named) gets an MCP server `devagotchi` running this
  binary: `mcp --hub` (the hosted hub as the signed-in account; the default once
  `devagotchi login` ran) or `mcp` with `--local`. Claude Code through its own
  `claude mcp add --scope user`; Codex as `[mcp_servers.devagotchi]` in config.toml
  (`CODEX_HOME` honoured, `tool_timeout_sec = 120` because a wait is held up to 50 s);
  Claude Desktop as `mcpServers.devagotchi`. Every file is backed up and written whole;
  running it again replaces Devagotchi's entry and nothing else.
- Then the server is started once and asked for its tools: the answer is whether it works.
- The hosted hub's default URL is `https://app.devagotchi.com` (was devagotchi.com, which
  now redirects there; the relay never follows redirects, so `mcp --hub` and
  `board bind --hub` without a URL failed).

### The hub keeps working while Nomen is down (increment 27a)
- 26 Oct 14:45 UTC: the edge in front of Nomen stopped answering, so Nomen did too, and every
  call to the hub on the operator's server waited 10 s on it and then failed; Claude's connector timed out. Now a token
  Nomen confirmed keeps working through such an outage, until the token's own expiry and
  never more than 12 hours after Nomen last confirmed it. A token Nomen never confirmed
  gets 503 with Retry-After at once instead of after a 10 s wait.
- After one failure the hub stops making every caller wait on Nomen: one request at a time
  tries again, after 2 s doubling to 30 s. Nomen gets 3 s to connect and 5 s to answer
  (was 5 and 10).
- The outage is logged once when it starts and once when it ends, with how long it lasted
  and how many requests were honoured meanwhile; per request, at most one line every
  30 s. `/healthz` gains `issuer`: reachable, down since, last answer, last error.

### Board waits wake on the change itself (increment 26b)
- Every board write that records an event advances the board's change signal after it
  commits. `board_wait` and `approval_wait` sleep on it instead of re-reading the store
  every 500 ms, so a note, a claim or a person's decision on the phone reaches the waiting
  agent the moment it lands. A write that records nothing (an empty reap) wakes nobody.
- Lapsed leases are expired when they lapse: the reaper sleeps until the first lease on
  any open board ends, or until a board changes, instead of sweeping every 60 s.

### The inspector waits instead of polling (increment 26e)
- New broker request `operations_changed {after_revision?, timeout_ms}`: answered when an
  operation is admitted or retired or changes state (output alone does not count), or at
  the timeout with the same revision; a revision the broker does not have (it restarted)
  answers at once.
- The desktop inspector re-lists only when that answer changes, instead of every 3 s,
  and follows the selected command's output with `operation_wait` (output past its
  cursor, or settlement) instead of reading every second; draining pages no longer
  pauses 100 ms between them. After an error it retries in 3 s.
- The desktop crate builds against the current contracts again: its response-kind match
  lacked the file responses added in 24d and 24e.

### Process exits are events on Windows (increment 26d)
- The root's exit is the wait on its process handle (registered with the system thread
  pool by the runtime), not a 20 ms look. Each Job Object gets its own I/O completion
  port, associated before the root is assigned; a listener thread advances a signal on
  every member-exit and active-process-zero notice, and the broker queries the job only
  then. Windows documents job notices as not guaranteed to arrive, so while members
  outlive the root the job is also queried once a second (never while the root runs).
- Termination waits for the job's notice instead of looking every 20 ms.

### Process exits are events on Linux (increment 26c)
- The broker no longer wakes every 20 ms while a command runs. On Linux it holds a pidfd
  for the unreaped root (readable when it exits, Linux 5.3+) and sleeps until the root
  ends, a stop is requested or the deadline passes. Members that outlive the root are
  waited for the same way: /proc is read once, every member found gets a pidfd (checked
  to still be a member after it is opened; 64 at a time), and /proc is read again only
  after they have all exited.
- Cancellation sends SIGTERM and moves to SIGKILL as soon as the group has left, instead
  of always waiting 200 ms; settlement after SIGKILL is the same event wait, bounded by
  one second as before.
- A kernel or sandbox without pidfd_open keeps the previous 20 ms look. Windows keeps it
  until increment 26d.

### Waiting, not polling: `operation_wait` (increment 26a)
- The broker answers `operation_wait` the moment an operation settles (or, with
  `output_after`, has output past that sequence), or after `timeout_ms` (at most 50 s)
  unchanged. It sleeps on one change signal that every state change, output frame and
  cancellation advances; nothing is re-read on a timer. At most 16 waits are held at once
  (`wait_busy` beyond), so ordinary requests always get a connection.
- Local IPC and the machine link allow a held request its wait on top of their usual
  timeouts; the link keeps waits in their own pool of 8 so they never crowd out calls.
- The hub's `run` makes one held request instead of asking every 50–500 ms, and both the
  hub and the stdio adapter offer `operation_wait`, so an AI waits in one call instead of
  calling `operation_get` again and again. The broker's own tests and the protocol and
  end-to-end harnesses settle operations through it.

### Our servers run GitHub's builds (increment 25a)
- The release workflow also runs on every push to `main`: it builds, attests and keeps the
  archives for each target as workflow artifacts, without publishing a release (a version
  tag still does that). `scripts/fetch-main-build.sh COMMIT` downloads a commit's build,
  checks every archive's SHA-256 and verifies its GitHub attestation, and hands the
  directory to `install-devagotchi.sh --version main-<short> --artifact-dir`.

### Changing files: `write_file`, `edit_file` (increment 24e)
- `write_file` overwrites (the default: written beside the file and renamed into place, so
  a reader never sees half of it; permissions carry over), creates (refused when it exists)
  or appends, up to 32 KiB per call, from text or base64, optionally creating parent
  directories (under `granted`, only below an ancestor inside the workspace). With
  `expected_sha256` it refuses (`changed_since_read`) when the file changed since.
- `edit_file` replaces exact text in a UTF-8 file (up to 8 MiB) only when it occurs the
  expected number of times (default once); otherwise nothing changes and the answer says
  how many times it occurs. Both return the file's new size and SHA-256.

### Files in one call: `read_file`, `list_directory` (increment 24d)
- The broker answers `file_read` and `file_list` directly (no operation, nothing
  journaled), under the same reach as execution: inside the workspace under `granted`,
  wherever its account can read under `account`. A read returns up to 24 KiB from an
  offset (negative: from the end), as text when it is UTF-8 text (never splitting a
  character) and as base64 otherwise, with `next_offset` and `eof`. A listing goes up to 3
  levels and 1000 entries, directories first, symbolic links listed and never followed.
- The hub's `read_file` and `list_directory` tools route them by machine name, audited
  per call with the path.

### `run`: a command and its output in one call (increment 24c)
- The hub's `run` tool takes a machine, a command line and optional `cwd`, `wait_seconds`
  (1–50, default 30) and `timeout_seconds` (1–300, default 300). It starts the command as a
  broker operation, waits, and returns its state, exit code and output (stdout and stderr in
  order, the last 32 KiB). A command still running when the wait ends keeps running and
  comes back with its `operation_id` and how to follow it. One audit entry per `run`. It
  needs a machine whose broker runs under the `account` policy; a `granted` one refuses it
  with `command_not_allowed`. The hub's instructions now send an AI to `run` first.

### Commands as the account (increment 24b, ruled 25 Oct)
- A broker's `exec_policy` (in `broker.json`) is `granted`, the default and the old
  behaviour, or `account`: the broker runs anything its OS account can, in any directory,
  with that account's environment, and takes a `command` line for the machine's shell
  (`$SHELL` when it is bash, zsh, sh, dash or ksh, else bash, else `/bin/sh`; Windows
  PowerShell with `-EncodedCommand`). `operation_start` carries `command` or `executable` with
  `args`, never both; a `granted` broker refuses `command` with `command_not_allowed`.
  The account's permissions are the boundary: a broker that takes commands runs as an
  unprivileged account. Approvals for risky steps and the installers' default follow.

### Bounded history, not a lifetime quota (increment 24a)
- A broker kept every operation it ever admitted and refused all new work once it held
  `max_operations` (64 by default), so a machine stopped taking commands after its 64th.
  Now the operation that finished longest ago is retired to make room; admission is refused
  only while every held operation is still running. A retired operation's ID answers
  `not_found`, and its idempotency key is remembered (the newest 4096) and refused with
  `idempotency_key_retired`, so a late retry never runs the work twice.

### One binary (increment 13a)
- `devagotchi`: one organised command tree over the same libraries — `devagotchi start`
  (this user's broker; the first run writes `broker.json` with the workspace and the
  toolchains on PATH), `devagotchi mcp` (the adapter an agent runs; finds that broker through
  `<state>/endpoint`), `devagotchi board …`, `devagotchi broker run …`, `devagotchi hub
  serve|enroll|revoke|devices`, `devagotchi link enroll|run`, `devagotchi version`.
- The clean cut (13b): `devagotchi` is the only binary the release ships and the installers,
  harnesses, CI and docs call (`bridge-broker`, `bridge-mcp`, `devagotchi-link` and
  `devagotchi-hub` are gone; their crates are libraries). The installers' units run
  `devagotchi broker run`, `devagotchi link run` and `devagotchi hub serve`; Claude Desktop
  and Claude Code are registered with `devagotchi mcp`.

### The account (increment 14a, D22)
- `devagotchi login`: sign in with a Shippin account from a terminal with no browser —
  OAuth device authorization (RFC 8628) against Nomen; the code and URL are shown, the
  tokens land in `account.json` under the config directory, owner-only. `devagotchi whoami`
  (`--json`) names the account and refreshes a token that is due; `devagotchi logout`
  revokes both tokens and forgets the account; `devagotchi login --local` records the
  accountless choice. `devagotchi start` says which it is until one is on file. The hub
  accepts the token `login` lands when the CLI's client id is in `auth.clients`.

### Sign in and out from anywhere (increment 22)
- Every hub page has a top bar: signed in, Approvals, Machines and a one-tap Sign out;
  signed out, one Sign in that returns to the same page. `/` explains Devagotchi and offers
  Sign in with Shippin instead of bouncing a stranger to the identity provider.

### Org boards (increment 21a, B13)
- A project's board belongs to the org the identity provider proves the account belongs to
  (Nomen's `urn:zitadel:iam:user:resourceowner:id`): `board_bind` by any member makes or
  finds it, every member and their agents work it, another org never sees it. Seats are
  `<account>/<seat>` on an org's board; the free limit counts the org's projects; `whoami`
  says the org. Accounts with no org keep boards of their own.
- Web sign-in, `devagotchi login` and the RFC 9728 metadata (`scopes_supported`, and `scope`
  in the 401 challenge) ask for exactly `openid profile offline_access
  urn:zitadel:iam:user:resourceowner` and the hub's audience.

### The command line bound to the hub (increment 15b, B11)
- `devagotchi board bind [--hub URL] [--project NAME]`: the hub makes (or finds) the account's
  board and `.devagotchi/config.json` remembers the hub; every `board` command and hook here
  then runs on the hub as the account on file, the agent's name as its seat; `board unbind`
  goes back to the local store. The hub's refusals keep their codes; `not_signed_in`,
  `signed_out` and `hub_unreachable` say what to run. `devagotchi mcp --hub` sends the seat
  (`DEVAGOTCHI_ACTOR`). `board_list` takes `@me`.
- `devagotchi hub board …` is gone; `devagotchi board …` is the one command line.

### Account boards on the hub (increment 15a, D23)
- `account_boards` in the hub config: `board_bind {project}` makes the calling account's own
  board (one per account-project under `dir/<account>/`), listed first in `whoami.boards`; a
  free account binds one project (`plan_limit`; the owner and `unlimited` accounts have no
  limit); a shared board's name cannot be bound (`name_taken`); a hub without the section
  answers `not_offered`.
- Seats: `X-Devagotchi-Seat: <name>` makes one account's agents distinct actors on its own
  board, and `<account>/<seat>` on a shared one; never a person; fences kept per seat.

### The account in the agent's session (increment 14c)
- `devagotchi mcp --hub [URL]`: the stdio MCP server an agent already runs, relaying the
  session to the hosted hub's `/mcp` (default https://devagotchi.com) as the account on
  file — the token stays on this machine and rotates underneath the agent; a refused,
  expired or missing account is answered on the request's id with what to run.

### Dev tokens are for tests (increment 14b, D21)
- The hub accepts `auth.mode dev` only when `public_url` is loopback http; at an address
  people reach it refuses to start and names the alternatives (`nomen`, `oidc`).
- `install-devagotchi.sh --role hub --auth-config FILE`: the `auth` object (and `owner`) from
  FILE, the identity provider's key installed as the hub account's own 0600 file, no tokens
  minted; `--person`/`--agent` are account IDs. A reachable `--public-url` without it is
  refused before anything is written.

### The agents' board (increments 7–8)
- `devagotchi-hub board …`: a per-project ticket board in `<project>/.devagotchi/board.sqlite3`
  — hash ids `<prefix>-xxxx` with hierarchical children, workflow lanes (ready → in_progress →
  review → reviewing → done; the reviewer is never the author), claims with leases, fences,
  heartbeats, expiry and a reaper, append-only notes, a sha256 event chain, `export`/`verify`.
- The command line for agents: `init --agents-md`, `prime`, `claim`, `beat`, `note`, `done`,
  `handoff`, `release`, `force` (people only), `set`, `dep`, `held`, `hooks`; JSON off a pipe,
  exit codes by failure class, a `next` hint on every error, a claim cache so fences are never
  copied by hand.
- The board over MCP: seventeen `board_*` tools on the hub's `/mcp`, `boards` in the hub
  config, grants with `boards` and `human`, `whoami` reporting both, the fence remembered per
  subject, every call on the audit chain, lapsed leases reaped every minute.
- The hook pack: `board hooks` writes `.devagotchi/hooks/{session-start,beat,stop}.sh` and
  prints the Claude Code and Codex hook configuration — prime at session start, heartbeat
  after tool calls, no stopping while holding a ticket.
- Contract and decisions: `docs/agent-board.md` (B01–B09; B02 per-project store and B06 ACP
  for all five seats ruled in chat, ADRs pending through the component).

### Deployment (increments 7, 8, 10)
- ARM64: release builds, installers and CI on aarch64 Linux and Arm64 Windows.
- Release hardening: fat-LTO, single-codegen-unit, stripped `dist` profile; every GitHub
  Action pinned to a commit SHA; Dependabot for crates and actions.
- `install-devagotchi.sh --role hub`: the hub on a server as a user service on loopback,
  `hub.json` written once, project boards initialised, bearer tokens minted and shown once,
  Caddy in front with automatic TLS (`--caddy`). CI runs it on a real systemd host behind Caddy.

### Absorbing the Go hub (increment 9)
- `docs/devagotchi/README.md`: the ledger of what the Go hub's own repository (private; name redacted 2026-12-23) had, what is ported,
  partial or pending, plan row D19, and the one-command import of its design documents.
