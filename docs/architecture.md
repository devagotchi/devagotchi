# Architecture

The shape of the system for a person or an AI about to change it: the parts, how a request
reaches a machine, the layers, and the rules that hold them, each linked to the record that
decides it. It holds no fact of its own beyond the shape: [the platform](platform.md) says what
each module does and whether it stands, [the product](product.md) what is being built and why,
[the hub's map](map.md) every hub domain, and [`.ai/README.md`](../.ai/README.md) every decision.

## The parts

One binary, `devagotchi` ([`runtime/devagotchi`](../runtime/devagotchi/src/main.rs)), starts and
supervises the rest ([operator rules](../.ai/operator-rules.md), "What is being built" 4):

- **The hub** ([`engine/hub`](../engine/hub/src/lib.rs), `devagotchi hub serve`), on a server:
  identity and sign-in, roles, flags and plans, the MCP server and OAuth at `mcp.<domain>` and
  `auth.<domain>`, the app's API, the site, Cloud Admin, and the routing of requests to machines.
  It owns coordination. Its data is Postgres. The app (`ui/`) is built into it.
- **The broker** ([`engine/machine-engine`](../engine/machine-engine/src/lib.rs)), on each
  machine, running as its account: commands, files, processes, search and documents (PDF, Word,
  Excel through [`engine/documents`](../engine/documents/src/lib.rs)). It owns execution: admission,
  validation and every job's lifetime. There is no second scheduler.
- **The link** ([`runtime/link`](../runtime/link/src/lib.rs)), beside each broker: it dials out to
  its hub over a WebSocket, proves the machine's Ed25519 key, and hands each routed request to the
  broker over local IPC. The machine opens no port.
- **The MCP adapter** ([`interfaces/mcp`](../interfaces/mcp/src/lib.rs), `devagotchi mcp`): the
  tools an AI client on this machine calls over stdio, passed to the broker over local IPC.
  `devagotchi mcp --deploy` serves the setup run's tools and its view
  ([`engine/deploy`](../engine/deploy/src/lib.rs)).
- **AgenticFF** ([`agenticff/`](../agenticff/README.md)), its own repository: the board agents
  share, served through the hub.
- **The root helper** ([`runtime/root-helper`](../runtime/root-helper/src/lib.rs)): the few
  steps that need root, each one named.

## How a request travels

```text
On the machine:   AI client --stdio--> devagotchi mcp --IPC--> broker
From anywhere:    AI client, the app or the phone --HTTPS (OAuth)--> hub
                  hub --WebSocket the link opened--> link --IPC--> broker
Outside services: hub --> the provider's own API (DNS, mail, payments, sign-in, Connections)
```

Only the hub and the link touch the network. The adapter links no HTTP client; the broker
fetches a URL only for `read_url`, and only for an account that allows it
([`deny.toml`](../deny.toml) lists which crates may link an HTTP client, and why). An outside
service's key is kept by the hub and never reaches an AI or a machine.

## The layers

Each layer may use only what its row names ([ADR 0021](../.ai/engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md),
[the layout pattern](../.ai/engine/patterns/layout.md)):

| Layer | Holds | May depend on |
|---|---|---|
| `platform/` | wire contracts, the Postgres store, local IPC, diagnostics | `platform/` |
| `engine/` | what the product does | `platform/`, another engine crate's public surface |
| `interfaces/` | an interface that is a crate of its own | `engine/`, `platform/` |
| `runtime/` | the binary and the processes it starts | all of the above, `agenticff/` |
| `agenticff/` | the board | `platform/` |
| `apps/` | the desktop inspector, the website | `platform/` |
| `ui/` | the app and ColdLight | the generated client only |
| `devtool/` | bebop and the code generator, never shipped | anything, to read it |

Inside a crate, a domain is a folder with the same role files: `model.rs` (no IO), `store.rs`
(its SQL, and the only place for SQL), `service.rs` (the one owner every interface calls), then
`http.rs`, `mcp.rs`, `cli.rs`, `web/`. Every document lives in the category of the code it is
about ([the taxonomy](../.ai/taxonomy.toml), [ADR 0034](../.ai/process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md)).

## The rules that hold the shape

| Rule | Held by |
|---|---|
| The broker owns execution and the hub owns coordination | [AGENTS.md](../AGENTS.md), "Implementation" |
| Only the hub and the link reach the network | [`deny.toml`](../deny.toml) |
| Unsafe code only in the execution backends and `platform/ipc` | [AGENTS.md](../AGENTS.md), "Implementation" |
| Postgres through one store, new queries in SeaQuery, row-level security as the wall | [ADR 0023](../.ai/engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md) |
| One name, one shape, one refusal from the engine to the UI and the AI; generated, never edited | [ADR 0024](../.ai/engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md) |
| Configuration belongs to its domain | [ADR 0022](../.ai/engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md) |
| Who may, what is on, what the plan includes: three gates, one answer | [ADR 0027](../.ai/ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md) |
| Paths are the boundaries, names are aliases | [ADR 0011](../.ai/deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md) |
| One account, one session list, one event stream | [ADR 0008](../.ai/engine/decisions/0008-one-account-one-session-list-one-event-stream.md) |
| A folder per domain, tests with it, at most 500 lines a file | [the layout pattern](../.ai/engine/patterns/layout.md), bebop's `layout.*` rules |
| No brand, domain or operator name in the hub's code: the site supplies every name | `engine/hub/src/site/brand_tests.rs` |
| Code that moves leaves no re-export, alias or shim behind | [the layout pattern](../.ai/engine/patterns/layout.md), its opening and rule 5 |

## The crates

Each crate of the workspace, by layer: its front door, the first sentence that door says of it,
and the category whose documents govern it (its card lists its decisions and plans).

<!-- bebop:generated begin: from the workspace's Cargo.toml and each crate's front door; do not edit by hand -->

### `platform/`

| Crate | What it is | Category |
|---|---|---|
| [`platform/contracts`](../platform/contracts/src/lib.rs) | Canonical wire types. | [Engine](../.ai/engine/README.md) |
| [`platform/diagnostics`](../platform/diagnostics/src/lib.rs) | Diagnostics every Devagotchi process shares (`.ai/ops/archive/dev-build-and-diagnostics.md`). | [Ops](../.ai/ops/README.md) |
| [`platform/ipc`](../platform/ipc/src/lib.rs) | Private per-user local IPC. | [Machines](../.ai/machines/README.md) |
| [`platform/store`](../platform/store/src/lib.rs) | The Devagotchi store (`devagotchi-store`): the Postgres engine the hub and AgenticFF share (ADR 0001). | [Engine](../.ai/engine/README.md) |

### `engine/`

| Crate | What it is | Category |
|---|---|---|
| [`engine/connectors`](../engine/connectors/src/lib.rs) | How each AI client connects to a Devagotchi hub, as data. | [Clients](../.ai/clients/README.md) |
| [`engine/deploy`](../engine/deploy/src/lib.rs) | A server's deployment, run step by step from the runbook's data and shown live to the person it is for, whichever AI drives it. | [Deployment](../.ai/deployment/README.md) |
| [`engine/documents`](../engine/documents/src/lib.rs) | Devagotchi's document formats: PDF, Excel and Word read, written and edited as bytes in and bytes out (`.ai/machines/patterns/documents.md`). | [Machines](../.ai/machines/README.md) |
| [`engine/hub`](../engine/hub/src/lib.rs) | `devagotchi hub`: the bastion. | by folder: [Site](../.ai/site/README.md), [Deployment](../.ai/deployment/README.md), [Ops](../.ai/ops/README.md), [Identity](../.ai/identity/README.md), [Commercial](../.ai/commercial/README.md), [Engine](../.ai/engine/README.md), [Machines](../.ai/machines/README.md), [Clients](../.ai/clients/README.md), [Connections](../.ai/connections/README.md), [UI](../.ai/ui/README.md), [AgenticFF](../.ai/agenticff/README.md) |
| [`engine/kernel`](../engine/kernel/src/lib.rs) | The Devagotchi kernel: the one home for Devagotchi's own AI-specific code. | [Engine](../.ai/engine/README.md) |
| [`engine/machine-engine`](../engine/machine-engine/src/lib.rs) | The Devagotchi machine engine: admission and operation lifecycle (`broker`), native process supervision (`execution`), the durable SQLite journal, the running per-user service (`service`: `devagotchi start`, `devagotchi broker run`). | [Machines](../.ai/machines/README.md) |
| [`engine/providers`](../engine/providers/src/lib.rs) | The services a Devagotchi deployment runs on, as data: one catalog per kind (DNS, email, text messages, sign-in, payments, telemetry), one JSON file per provider under `catalog/<kind>/<id>.json`, one schema generated from the types here (`schemas/provider.v1.schema.json`). | [Ops](../.ai/ops/README.md) |
| [`engine/vault`](../engine/vault/src/lib.rs) | Secrets by reference on the person's own computer: what their AI must use but never see before they have Vaultix (the setup's SSH password, a key's passphrase). | [Security](../.ai/security/README.md) |

### `interfaces/`

| Crate | What it is | Category |
|---|---|---|
| [`interfaces/mcp`](../interfaces/mcp/src/lib.rs) | Thin MCP stdio adapter. | [Clients](../.ai/clients/README.md) |

### `runtime/`

| Crate | What it is | Category |
|---|---|---|
| [`runtime/devagotchi`](../runtime/devagotchi/src/main.rs) | `devagotchi`: the one binary. | [Deployment](../.ai/deployment/README.md) |
| [`runtime/link`](../runtime/link/src/lib.rs) | `devagotchi link`: lets a Devagotchi hub reach the broker on this machine without opening any port here. | [Machines](../.ai/machines/README.md) |
| [`runtime/root-helper`](../runtime/root-helper/src/lib.rs) | The root helper (root steps, C6; plan `.ai/machines/archive/root-steps.md`). | [Machines](../.ai/machines/README.md) |

### `agenticff/`

| Crate | What it is | Category |
|---|---|---|
| [`agenticff`](../agenticff/src/lib.rs) | AgenticFF, the Agentic Factory Flow (`devagotchi-agenticff`, formerly AgentHub): the agents' board. | [AgenticFF](../.ai/agenticff/README.md) |

### `apps/`

| Crate | What it is | Category |
|---|---|---|
| [`apps/desktop/src-tauri`](../apps/desktop/src-tauri/src/lib.rs) | A small native inspector. | [Machines](../.ai/machines/README.md) |

### `devtool/`

| Crate | What it is | Category |
|---|---|---|
| [`devtool/api-codegen`](../devtool/api-codegen/src/lib.rs) | The UI's typed API client, generated from the hub's Rust: for each domain in `devagotchi_hub::api::domains()`, one file `ui/src/api/generated/<domain>.ts` with the domain's wire types (from its model, through specta) and one typed constant per endpoint (from its `http::ENDPOINTS`), carrying how an AI may call it and, for an endpoint that is also an MCP tool, who fills each field of its input (`ai.rs`). | [Engine](../.ai/engine/README.md) |
| [`devtool/bebop`](../devtool/bebop/src/lib.rs) | bebop, the rules devtool (`.ai/product/archive/program.md`, §6), phase B0. | [Engine](../.ai/engine/README.md) |

<!-- bebop:generated end -->
