# Pattern: a typed API, from Rust to the dumb UI

Rust owns every shape the UI sees. A domain writes its wire types and its endpoints once, in
Rust; the UI's types and its calls are generated from them, so the UI can call only what the
hub serves, with exactly the shapes it answers, and a change to the Rust that is not
regenerated fails CI. The rules G1 to G14 in [README.md](README.md) hold here too. The
exemplar is the client catalog: `engine/connectors/src/model.rs` (`ConnectorsAnswer`),
`engine/hub/src/client_catalog/`, `ui/src/routes/connect/`.

## The shape, the same in every domain

| Layer | Path | What it holds |
|---|---|---|
| Domain | `<domain>/mod.rs` | The front door: Owns, Serves, Settings, Depends on (G10). |
| | `<domain>/model.rs` | The wire types. `Serialize`/`Deserialize` and `JsonSchema` always; `specta::Type` under the crate's `typescript` feature. Inputs `deny_unknown_fields` (G2). |
| | `<domain>/service.rs` | The one owner of the domain's decisions (G1). |
| | `<domain>/store.rs` | Its persistence ([persistence.md](persistence.md)). |
| | `<domain>/http.rs` | One `pub const <VERB_NOUN>: Endpoint` per endpoint, `pub const ENDPOINTS: &[Endpoint]`, the handlers, and `routes()`, which mounts each handler at its endpoint's `path`, so a path is written once. |
| | `<domain>/mcp.rs` | Its MCP tools ([mcp-tools.md](mcp-tools.md)). |
| | `<domain>/tests/` | A file per subject: one per endpoint over HTTP, as a client calls it. |
| Hub | `engine/hub/src/api/mod.rs` | `domains()`: one line per domain with a typed API. |
| Platform | `platform/contracts/src/api/` | `Endpoint` and `HttpMethod`: what an endpoint is, as plain data. |
| Devtool | `devtool/api-codegen/` | Writes `ui/src/api/generated/<domain>.ts`; `src/domains.rs` registers each domain's types. |
| UI | `ui/src/api/call.ts` | The one fetch: `call(endpoint, input)` returns the typed answer or throws `ApiError {code, message, next}`. |
| | `ui/src/api/generated/<domain>.ts` | Generated, never edited: the types and one `Endpoint<Input, Output>` per endpoint. |
| | `ui/src/routes/<path>/` | `+page.svelte` (loads through `call`, holds the state), `<Name>View.svelte` (renders each state, no fetch), `content.ts` (every word), `fixtures.ts` (states typed against the generated types), `<Name>View.stories.svelte`, `<Name>View.test.ts`, `+page.ts`. |

## Names

- An endpoint is `<domain>_<verb>` in snake_case (`connectors_list`); its constant is the same
  in SCREAMING_CASE (`CONNECTORS_LIST`); the UI's is camelCase (`connectorsList`).
- Paths are `/api/v1/<domain>/…`; a `{field}` segment is filled from the input's field of that
  name. Every endpoint's `refusals` lists the codes it answers with, each with a `next` (G4).
- A domain's generated file is its name in kebab-case (`client-catalog.ts`).
- A 64-bit integer does not cross to the UI as a number by accident: specta refuses it, and a
  field that is safe as one says so with `#[specta(type = specta_typescript::Number)]`.

## Adding an endpoint, in order

1. Its types in the domain's `model.rs`, with the derives above.
2. Its `Endpoint` constant, its handler and its `routes()` line in `http.rs`; the domain's line
   in `api::domains()` if it is the domain's first.
3. Its types registered in `devtool/api-codegen/src/domains.rs`.
4. `cargo run -p devagotchi-api-codegen`, and commit what it writes.
5. Its HTTP test in the domain's `tests/`; the page or component that calls it with `call`.

## The checks

- `devagotchi-api-codegen`'s `the_generated_client_is_the_one_the_rust_makes`: the generated
  files on disk are what the Rust makes now (`cargo run -p devagotchi-api-codegen -- --check`
  says the same from the command line).
- `engine/hub/src/api/tests.rs`: names are `<domain>_<verb>`, unique, under `/api/v1/`, and no
  method and path is declared twice.
- The codegen refuses an endpoint whose `input` or `output` names a type its domain does not
  register.
- ESLint refuses `fetch` outside `ui/src/api/` (ui.md U2); the UI's types make a call with the
  wrong shape fail `npm run check`.

## Why specta, pinned and behind a feature

specta derives TypeScript from the Rust types themselves, with serde's renames, tagged enums
and `Option` kept, instead of through JSON Schema. Its 2.0 line is a release candidate, so it
is pinned exactly in the workspace (`=2.0.0-rc.28`) and compiled only by the code generator,
through each crate's `typescript` feature: the hub that ships (`cargo build -p devagotchi`)
does not build it, and an upgrade is one contained change. `schemars` stays for what needs a
JSON Schema at run time: MCP tool inputs, and the minimum requirements a form is drawn from.
