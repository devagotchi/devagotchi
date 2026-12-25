---
status: accepted
categories: [clients, ui]
decides: The plugin carries ColdLight and every view on the person's machine; the hub, the AI, hooks and local code send typed signals that name what to show and carry its data, never the UI itself.
date: 2026-12-24
---

# ADR 0036: The plugin carries the UI, and lightweight signals trigger it locally

## Context and problem statement

The plugins plan's G3 (`.ai/clients/plans/plugins.md`) has the hub serve every view, `ui://devagotchi/board`,
`ui://devagotchi/ticket` and `ui://devagotchi/approval`, as MCP Apps resources over the network. One view
works the other way today: the setup run's view (`ui://devagotchi/deploy`, POA&M 253) is built from
`apps/web/src/views/deploy` into one self-contained file by `vite.views.config.ts`, carried inside the
`devagotchi` binary, and served by the local `devagotchi mcp --deploy` that the `devagotchi-deploy`
plugin starts; tool results carry the run's state as data. ColdLight lives inside the app
(`apps/web/src/coldlight`), not yet a package (POA&M 103), and `npm run catalog` already writes
`apps/web/catalog.json`: every component with its props and variants, for an AI to choose from. ADR 0017
lets the UI take three typed signals only (actions, events, intents), and ADR 0024 types them from
the engine to the UI and the AI.

The operator, 2026-12-24: "the frontier AI plugin for the marketplace was always suppose to have UI
bundled with it for a2ui/devagotchi to easily trigger and have local code that can trigger so we are
not wasting bandwidth sendingf that UI server side over and over why not just have the lightweight
signal then trigger the UI now locally efficiently stored? It also allows the user to easily evolve
so we start to have our core services get offered clean so it can appear integrated as one for the
user with clean UI that allows one reliable place for all of their dev services even third party
ones so we can make it truly your devagotchi"; earlier the same day, "the plugin is suppose to be a
UI library of components we can trigger or the frontierAI can trigger or will have fabric and hooks
and functions that can also trigger".

## Decision drivers

- The operator's words: the UI is stored locally; only signals travel.
- Proven plumbing, adapted: MCP Apps (stable 2026-01-26) and A2UI 1.0 already define views drawn
  from local resources and declarative messages drawn from a local component catalog.
- One look and one component set on every surface: the app, the phone, the plugin's views, the
  setup page (ADR 0013).
- Only the hub and the link touch the network (`docs/architecture.md`, `deny.toml`).

## Decision

1. **The plugin carries the UI.** ColdLight's components and every view are stored on the person's
   machine, in the plugin; what reaches it from the hub, the AI, a hook or local code is a signal
   that names what to show and carries its data, never HTML or a component's code. (Accepted, the
   operator's words of 2026-12-24.)
2. **One bundle, versioned.** `ui/` builds ColdLight and every view into one bundle named by its
   content's hash. The `devagotchi` binary carries it, as it carries the setup view today, and so
   does every plugin that starts the binary. (Proposed, for the operator to confirm or reverse.)
3. **Views are MCP Apps served locally.** The local `devagotchi mcp` serves each view as
   `ui://devagotchi/<view>` (`text/html;profile=mcp-app`), linked from its tools by
   `_meta.ui.resourceUri`; a tool result carries data only, and the view and host speak MCP Apps'
   JSON-RPC over `postMessage`. The view's HTML is read once per bundle version. (Proposed.)
4. **The signals are typed.** A fixed view takes ADR 0017's actions, events and intents, in the
   types ADR 0024 generates. A surface an AI composes is an A2UI 1.0 message drawn only from
   ColdLight's components, through a catalog generated from `apps/web/catalog.json`; A2UI runs inside an
   MCP App as A2UI's own guide shows. (Proposed.)
5. **Data reaches a local view through the link.** The local adapter asks the hub for a view's data
   over local IPC to the link, which already holds the machine's connection to its hub, so the
   adapter still opens no network connection and links no HTTP client. (Proposed; the open choice
   below.)
6. **Clients with no local MCP** (a chat on the web, the phone app) get the same bundle from the
   hub once per version, cached, and the same signals; a person's views look and act the same on
   every surface. (Proposed.)
7. **One place for every service.** A service the person connects, the product's own or a third
   party's, shows in the same views through the same components, so their dev services read as one
   Devagotchi. (Accepted, the operator's words.)

## Considered options

1. **The hub serves every view (G3 as written).** Works in every MCP Apps host, but the UI crosses
   the network to each client, the hub carries every view's code, and local code cannot trigger a
   view without the hub.
2. **The hub serves versioned views and hosts cache them.** Less traffic, but MCP Apps says only
   that a host "MAY prefetch and cache", so the saving depends on each host; the UI still lives on
   the hub.
3. **The plugin carries the UI; signals travel (chosen).** The pattern MCP Apps and A2UI define:
   MCP Apps keeps a view in a `ui://` resource read apart from each tool's result, and A2UI's agent
   sends JSON messages that the client draws with components it registered ("Agents place only
   components you registered"). It needs the binary on the machine for the local path, which is
   what point 6 covers.

## Consequences

- Good: a signal is small; a view opens from local files; local code and hooks can open one with
  no hub round trip; the person's views evolve with their plugin.
- Good: one bundle on every surface, so a fix to a component reaches the app, the phone and every
  plugin view at once.
- Bad: the bundle's version and the hub's version must agree on the signals' types; a plugin
  older than its hub gets the hub's bundle (point 6) until it updates.
- G3 changes: the hub stops serving `board`, `ticket` and `approval`; they move into the bundle.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| a tool result of any view-linked tool carries no HTML (`services/clients/mcp` tests) | new | points 1, 3 |
| the bundle holds every registered view, named by its hash (`ui` build test) | new | point 2 |
| a test host reads each view's resource once per bundle version | new | point 3 |
| every A2UI component in a signal is in the generated catalog (contract test) | new | point 4 |
| `deny.toml`: the adapter links no HTTP client | exists | point 5 |

## The work it creates

Proposed as POA&M items:

- ColdLight packaged and the views bundled by hash (with POA&M 103).
- The local view server in `devagotchi mcp`, every view registered, results data only.
- The link's local IPC for a view's data.
- The A2UI catalog generated from `apps/web/catalog.json`, and A2UI drawn inside an MCP App.
- G3's `board`, `ticket` and `approval` moved into the bundle; the hub's copy served once per
  version for clients with no local MCP.
- A plugin for each marketplace client (Claude, Codex, the others in the client catalog) that
  starts the binary and carries the bundle.

## For the operator to decide

1. The local view's data path (point 5). Recommended: through the link, so only the hub and the
   link touch the network. The alternative is a view whose data comes from the hub's tools through
   the client's own connection, which keeps the local adapter out of it but needs the view's tools
   on the hub.
2. A2UI as the format of a surface an AI composes (point 4). Recommended: yes; it is Apache-2.0,
   at 1.0, and names MCP as a transport.
3. A size budget for the bundle. Recommended: the budget of `.ai/engine/plans/performance-and-experience.md`
   for the app's first load.

## Accepted with

The operator's words of 2026-12-24, quoted in the context, accept points 1 and 7: the UI bundled
with the plugin and stored locally, lightweight signals that trigger it, and one place for all of a
person's dev services, third-party ones included. Points 2 to 6 are proposed, for the operator to
confirm or reverse.

## Sources

Read 2026-12-24:

- MCP Apps (SEP-1865), stable 2026-01-26: `_meta.ui.resourceUri`, `resources/read`, "Host MAY prefetch
  and cache", the sandbox and CSP rules:
  https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx
- MCP Apps overview: https://modelcontextprotocol.io/docs/extensions/apps
- A2UI 1.0, its messages, catalog and transport bindings (MCP among them):
  https://a2ui.org/specification/v1.0-a2ui/
- A2UI inside an MCP App: https://a2ui.org/guides/a2ui-in-mcp-apps/
- A2UI, "Agents place only components you registered": https://a2ui.org/
