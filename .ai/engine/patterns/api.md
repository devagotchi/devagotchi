# Pattern: a typed API, from Rust to the dumb UI

Rust owns every shape the UI sees. A domain writes its wire types and its endpoints once, in
Rust; the UI's types and its calls are generated from them, so the UI can call only what the
hub serves, with exactly the shapes it answers, and a change to the Rust that is not
regenerated fails CI. The rules G1 to G14 in [README.md](shared-rules.md) hold here too. The
exemplar is the client catalog: `services/clients/connectors/src/model.rs` (`ConnectorsAnswer`),
`apps/hub/src/clients/catalog/`, `apps/web/src/routes/(access)/connect/`.

## The shape, the same in every domain

| Layer | Path | What it holds |
|---|---|---|
| Domain | `<domain>/mod.rs` | The front door: Owns, Serves, Settings, Depends on (G10). |
| | `<domain>/model.rs` | The wire types. `Serialize`/`Deserialize` and `JsonSchema` always; `specta::Type` under the crate's `typescript` feature. Inputs `deny_unknown_fields` (G2). |
| | `<domain>/service.rs` | The one owner of the domain's decisions (G1). |
| | `<domain>/store.rs` | Its persistence ([persistence.md](persistence.md)). |
| | `<domain>/http.rs` | One `pub const <VERB_NOUN>: Endpoint` per endpoint, each with its `ai` (below), `pub const ENDPOINTS: &[Endpoint]`, the handlers, and `routes()`, which mounts each handler at its endpoint's `path`, so a path is written once. |
| | `<domain>/mcp.rs` | Its MCP tools ([mcp-tools.md](../../clients/patterns/mcp-tools.md)). |
| | `<domain>/tests/` | A file per subject: one per endpoint over HTTP, as a client calls it. |
| Hub | `apps/hub/src/engine/api/mod.rs` | `domains()`: a module's endpoints from its `MODULE` ([ADR 0046](../decisions/0046-a-capability-is-a-module-declared-in-its-own-front-door.md)), and one line per domain that is not a module yet. |
| Platform | `platform/contracts/src/api/` | `Endpoint` and `HttpMethod`: what an endpoint is, as plain data. `Ai`, `AiFacet`, `Effect` (`ai.rs`): how an AI may call it. `FieldClass` and `field_classes` (`fields.rs`): who fills each field of a tool's input. |
| Devtool | `devtool/api-codegen/` | Writes `apps/web/src/api/generated/<domain>.ts`; `src/domains.rs` registers each domain's types, for their TypeScript and their JSON Schema. |
| UI | `apps/web/src/api/call.ts` | The one fetch: `call(endpoint, input)` returns the typed answer or throws `ApiError {code, message, next}`. The `Endpoint`, `Ai` and `FieldClass` types. |
| | `apps/web/src/api/stream.ts` | The same call, watched as it runs: `stream(endpoint, input, onstep)` asks for `text/event-stream`, hands each `step` event on as it comes, and returns the answer or throws the refusal as `call` does ([integration.md](../../ops/patterns/integration.md) rule 8; the DNS fix). |
| | `apps/web/src/api/generated/<domain>.ts` | Generated, never edited: the types, one `Endpoint<Input, Output>` per endpoint with its `ai`, and `<endpoint>Fields` for each endpoint that is also a tool. |
| | `apps/web/src/routes/<path>/` | `+page.svelte` (loads through `call`, holds the state), `<Name>View.svelte` (renders each state, no fetch), `content.ts` (every word), `fixtures.ts` (states typed against the generated types), `<Name>View.stories.svelte`, `<Name>View.test.ts`, `+page.ts`. |

## Names

- An endpoint is `<domain>_<verb>` in snake_case (`connectors_list`); its constant is the same
  in SCREAMING_CASE (`CONNECTORS_LIST`); the UI's is camelCase (`connectorsList`).
- Paths are `/api/v1/<domain>/…`; a `{field}` segment is filled from the input's field of that
  name. Every endpoint's `refusals` lists the codes it answers with, each with a `next` (G4).
- A domain's generated file is its name in kebab-case (`client-catalog.ts`).
- A 64-bit integer does not cross to the UI as a number by accident: specta refuses it, and a
  field that is safe as one says so with `#[specta(type = specta_typescript::Number)]`.

## Gates after the permission

An endpoint behind a feature flag or an entitlement says so on its declaration (`flag:
Some(<domain>::model::<FLAG>.key)`, `entitlement`; `None` otherwise; ADR 0027 point 1). Its
handler checks the permission first, then the flag (`crate::flags::http::gate`, after the
caller is known), so a caller who may not learns nothing of what is on. Off, it answers the
gate's refusal declared once in `devagotchi_contracts::GateRefusal` (`not_available` 404 for a
release flag, `turned_off` 503 for an ops flag; `not_in_plan` and `plan_limit` 403 for an
entitlement), and lists it in its `refusals`. The access matrix (`authz/matrix/model.rs`) carries
the same flag and entitlement for review, and its proof calls each flagged endpoint with its flag
off too. The UI tells a gate's refusal from a failure with `apps/web/src/api/gate.ts` (codes generated
into `generated/gates.ts`) and shows it as a plain state in the engine's words.

## The one answer and what a page declares

A new endpoint gets its row in the access matrix (`authz/matrix/model.rs`) in the same change:
the generator writes each endpoint's decision into the client as `needs` (`anyone`, `account`,
`key`, or a permission) and refuses an endpoint without one. The UI never asks who the browser is
on its own: `identity_session_get` is the one answer (ADR 0027 point 2), read once by the root
layout (`apps/web/src/routes/access.svelte.ts`), again when the account's stream says `access.changed`,
and given to every shell and page. Its keys are generated (`generated/access.ts`: `PERMISSIONS`,
`FLAGS`, `ENTITLEMENTS`; the `Permission` type is identity's), never typed by hand. A page's
`meta.ts` declares what it needs (`access`, `flag`), and `apps/web/src/routes/pages.test.ts` holds each
declaration to the `needs` and `flag` of the endpoints the page imports. A grant, a role's
change, a plan or a flag's rule announces `access.changed` (`crate::events`, live on
`events_list` as `text/event-stream`).

## How an AI may call it

Every `Endpoint` says, in its `ai` ([agenticff-factory-flow.md](../../agenticff/plans/agenticff-factory-flow.md) §3):

| `ai` | Means | Example |
|---|---|---|
| `Ai::Tool(AiFacet { tool, scope, effect, anchor })` | It is also the MCP tool `tool`: the person's button and the AI's tool are one call. `scope` is the API-key scope the hub's scope map gives that tool, `Some("machines.manage")`, or `None` when no API key may call it, so only a person's own signed-in AI client does; `effect` is `Read`, `Write` or `Irreversible` (the person is to be asked first, §3.4); `anchor` is where it lives on screen, `<domain>.<screen>.<control>`. | `machines_add`, the tool `machine_add`; `connections_add`, the tool `connection_add` (`scope: None`) |
| `Ai::PersonOnly("<why>")` | Only a person may call it: sign-in, passkeys, consent, account security, a secret field. | `identity_consent_get` |
| `Ai::Later("<plan>.md <row>: <why>")` | An AI may call it, but no tool does yet. The text starts with the plan row that adds the tool, a live plan in `.ai/<category>/plans/`. | `machines_ready_get` |

A tool's input classes every field, as a JSON Schema annotation on the field:
`#[schemars(extend("x-field-class" = "ai"))]`, with `known` (the hub fills it from the token
and context), `ai` (the AI, from the conversation), `ask` (the person, when asked) or `secret`
(the person only, on the hub's own page). The codegen writes them for the UI as
`<endpoint>Fields`. The tool takes the same input without its `known` and `secret` fields.

When the AI calls the tool without what only the person can give, the tool answers
`needs_input` (`devagotchi_contracts::NeedsInput`: the needs, each `ask` or `secret` with its
question, the request's id and `next`, the hub's page `/input?request=<id>`). The request is
kept in the `input` domain (`apps/hub/src/agenticff/input/`), bound to the tenant and the account that
called. The person answers on that page (`apps/web/src/routes/(space)/input/`, through `input_get` and
`input_submit`, both person only), signed in as that account; any other account is refused. A
secret goes from the page to the action's sealed store, and the AI, calling the tool again with
the request's id, sees it only as `{field, set: true, label, set_at}`. The first such action
is adding a connection (`connection_add`).

A tool's endpoint and its tool write one audit line. The handler records under
`Endpoint::audit_name()`, which is the tool's name for a tool, and the tool under its own name:
same name, place and target, with the caller each driver knows (the browser's session or the
AI's token). The endpoint's own name is not written as well: no alias.

## Adding an endpoint, in order

`bebop new endpoint <domain> <domain>_<verb> --plan <file.md> --row <id> [--post] [--path <path>]`
writes steps 1 to 3 (empty types for you to fill), mounts a domain without pages from
`apps/hub/src/ui/web/http.rs` (a domain with pages merges its routes in its own `web/`), formats
the code and rewrites the map; then do 4 and 5.

1. Its types in the domain's `model.rs`, with the derives above; for a tool, each input field's
   class.
2. Its `Endpoint` constant with its `ai`, its handler and its `routes()` line in `http.rs`; the
   domain's line in `api::domains()` if it is the domain's first and the domain is no module (a
   module lists its endpoints in its `MODULE`).
3. Its types registered in `devtool/api-codegen/src/domains.rs`.
4. `cargo run -p devagotchi-api-codegen`, and commit what it writes.
5. Its HTTP test in the domain's `tests/`; the page or component that calls it with `call`.

## The checks

- `devagotchi-api-codegen`'s `the_generated_client_is_the_one_the_rust_makes`: the generated
  files on disk are what the Rust makes now (`cargo run -p devagotchi-api-codegen -- --check`
  says the same from the command line).
- `apps/hub/src/engine/api/tests.rs`: names are `<domain>_<verb>`, unique, under `/api/v1/`, and no
  method and path is declared twice. Each `ai` holds: a tool is one the hub serves, with the
  scope its scope map gives that tool (`None` on both sides for a tool closed to API keys) and
  an anchor in its domain; a `PersonOnly` reason is not empty; a `Later` reason starts with a
  plan row that exists.
- The codegen refuses an endpoint whose `input` or `output` names a type its domain does not
  register, and a tool whose input has a field without a class (`field_classes`).
- `devagotchi-api-codegen`'s `every_tool_takes_its_endpoints_input_minus_known_and_secret`:
  for each tool endpoint, the tool the hub serves (`devagotchi_hub::api::tool_inputs`, as
  `tools/list` sends it) takes the endpoint's input minus its `known` and `secret` fields, each
  field the same and required alike; and no tool the hub serves takes a `secret` field.
- Each action has a test that its button and its tool write the same audit line
  (`the_button_and_the_tool_write_the_same_audit_line`, `apps/hub/src/machines/tests/add.rs`;
  for an action finished on the page, `connections/tests/ask.rs`, which also searches every
  answer, audit line, event and stored request for the key the person typed).
- ESLint refuses `fetch` outside `apps/web/src/api/` (ui.md U2); the UI's types make a call with the
  wrong shape fail `npm run check`.

## Why specta, pinned and behind a feature

specta derives TypeScript from the Rust types themselves, with serde's renames, tagged enums
and `Option` kept, instead of through JSON Schema. Its 2.0 line is a release candidate, so it
is pinned exactly in the workspace (`=2.0.0-rc.28`) and compiled only by the code generator,
through each crate's `typescript` feature: the hub that ships (`cargo build -p devagotchi`)
does not build it, and an upgrade is one contained change. `schemars` stays for what needs a
JSON Schema at run time: MCP tool inputs, and the minimum requirements a form is drawn from.
