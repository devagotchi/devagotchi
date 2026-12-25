# The domain template

A domain of the hub as a new one starts: `apps/hub/src/__domain__/`. Every domain has the
same files, and only the roles it has exist ([layout](../../patterns/layout.md) rules 2, 3, 7 and 8, N5;
[the typed API](../../patterns/api.md)). `__domain__` is the domain's name (snake_case, one word where one
will do) and `__prefix__` its table prefix (layout rule 8). The authoring framework
([plan](../../plans/authoring-framework.md)) checks the shape (bebop `shape.*` rules), and
`bebop new domain` writes these files (F3).

| File | Holds | Never holds |
|---|---|---|
| `mod.rs` | the front door: the module docs with *Owns*, *Serves*, *Settings*, *Depends on* (bebop `shape.front-door`), the `mod` lines, and the names the rest of the crate uses (`pub use`) | logic |
| `model.rs` | the domain's types and its rules, and its wire types (`Serialize`, `Deserialize`, `JsonSchema`, `specta::Type` under `typescript`) | IO of any kind |
| `store.rs` | its Postgres: its `__prefix__*` tables, read and written inside the caller's transaction | decisions |
| `service.rs` | its operations: the one owner every interface calls, pure where it can be | HTTP, MCP or SQL |
| `http.rs` | its typed endpoints: one `pub const <VERB_NOUN>: Endpoint` each, `ENDPOINTS`, the handlers, `routes()` mounting each at its declared `path` | business rules |
| `mcp.rs` | its MCP tools, each calling `service` | a second way to do what `service` does |
| `cli.rs` | its command-line verbs | |
| `web/` | its server-rendered pages, until the UI replaces them | |
| `tests/` | its tests, a file per subject (`tests/mod.rs` lists them) | a single growing `tests.rs` |

`bebop new domain __domain__ --prefix __prefix__` writes these files and adds the domain's
`mod` line and its prefix to layout rule 8 and its test. Its first `bebop new endpoint` adds
`("__domain__", crate::__domain__::http::ENDPOINTS)` to `apps/hub/src/engine/api/mod.rs`, its model
to `api::models`, its registry line to `devtool/api-codegen/src/domains.rs`, and its routes to
`apps/hub/src/ui/web/http.rs`.
