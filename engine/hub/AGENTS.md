# The hub: where to look before you change it

Root [AGENTS.md](../../AGENTS.md) holds; this file only routes you inside `engine/hub/`.

- **Read the category card first.** Working in `src/<domain>/`: find the domain's category in
  [.ai/taxonomy.toml](../../.ai/taxonomy.toml) (each category's `code` names its domains:
  `src/identity/` is `.ai/identity/`, `src/tenancy/` is `.ai/commercial/`) and read
  `.ai/<category>/README.md`. It lists the category's live plans, patterns and decisions. The
  work order ([.ai/poam.md](../../.ai/poam.md)) says what is next.
- **A domain is its role files** (`mod.rs` front door, `model.rs`, `http.rs`, `service.rs`,
  `store.rs`, `mcp.rs`, `web/`, `cli.rs`, `tests/`); a sub-domain is a folder with the same. No
  other file names, at most 500 lines a file, no re-exports beyond the front door
  ([layout](../../.ai/engine/patterns/layout.md)). `cargo run -p devagotchi-bebop -- check` says what
  breaks the rules and how to fix it.
- **A typed endpoint** is declared beside its handler, its types in `model.rs`, registered for the
  generated client ([api pattern](../../.ai/engine/patterns/api.md)); then
  `cargo run -p devagotchi-api-codegen` and commit what it writes.
- **White-label:** no product name or domain in running code; the site (`site/`, `site.json`)
  names the product. The brand test fails on a literal.
- **Migrations are checksummed:** never edit one that exists, comments included.

Checks for a change here, in order:

1. `cargo fmt --all`
2. The domain's tests: `cargo test -p devagotchi-hub --lib -- <domain>` with
   `DEVAGOTCHI_TEST_POSTGRES_URL` set to a throwaway Postgres and
   `DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1` ([tests and CI](../../.ai/testing/patterns/tests-and-ci.md)).
3. `cargo run -p devagotchi-bebop -- map`, then `-- check`.
4. Before a push that touches the hub: the whole suite (`cargo test -p devagotchi-hub --lib`), run
   alone; a timing test that fails under load is rerun alone before anything is concluded.
