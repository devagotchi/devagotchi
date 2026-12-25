---
status: accepted
categories: [every]
decides: Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
date: 2026-12-22
---

# ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). The third of five backend decisions (0021 to
0025). Answers [the organization audit](../research/2026-12-22-organization-audit.md) finding
5 (SQL outside `store.rs`, role-like stores) and the migration and prefix lines of finding 8. Builds
on [ADR 0001](../../agenticff/decisions/0001-hosted-board-postgres-and-clickhouse.md) and [ADR 0005](../../agenticff/decisions/0005-agenticff-postgres-everywhere.md)
(Postgres everywhere), [persistence](../patterns/persistence.md) rules 1 to 23,
[platform-foundations](../../ops/plans/platform-foundations.md) D4 (permissions in Postgres)
and D7 (SeaQuery), G1, G8 and G9 of [the shared rules](../patterns/shared-rules.md), and
[ADR 0021](0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md)
(one concept, one domain).

## Context and problem statement

The operator, 2026-12-22: "sqlx/seaquery/clear signals and types that work with existing plumbing
already established so we truly build and work with proven patterns not against".

The plumbing that exists (main at acf9519b), and is kept:

- **One store.** `platform/store` (`devagotchi-store`) owns connections, the hub's role
  (`devagotchi_hub`), `search_path`, the tenant scope and `transaction!`: SERIALIZABLE, the block run
  again on 40001, 40P01 and 23505 up to `RETRIES = 8` with a growing, jittered wait.
- **Tenants behind forced row-level security** (`tenant_only`), and `devagotchi.authz_can(permission)`
  built in Postgres beside `Authz::can` (platform-foundations R2); row-level security by permission
  on the staff-read tables is not built yet (R3's rest).
- **SeaQuery** 1.0 and `sea-query-sqlx` 0.9 in the workspace, used by two stores
  (`authz/store.rs`, `providers/store.rs`): one `#[derive(Iden)]` enum per table, statements as
  values, every value bound through `SqlxBinder::build_sqlx`, the builder's text wrapped in
  `AssertSqlSafe`.

What drifts:

- **SQL in 99 non-test files of the hub outside a `store.rs`** (20 `store.rs`; the audit counted 96
  and 19 at bbfa7ab4), and stores under other names (`catalog/stored.rs`, `catalog/mutations.rs`,
  `catalog/schema.rs`).
- **The Any driver.** The store runs sqlx's `Any` pool on a database that is only ever Postgres:
  no JSON, UUID or `TIMESTAMPTZ` types, no `QueryBuilder` (its `?` placeholders), no `query!`.
  Persistence's own table of deviations calls it "no longer justified now that the SQLite twin is gone".
- **Migration names say what, not whose.** Of the hub's 65 files, some carry their domain
  (`0063_providers.sql`, `0064_authz.sql`, `0069_content.sql`) and some do not (`0054_names.sql`,
  `0058_usernames.sql`, `0062_builtin_account.sql`, `0065_recovery_codes.sql`).
- **`naming.table-prefix` is proposed, not enforced**, and its list covers 17 domains.

## Decision drivers

- One owner for SQL, transactions and tenant scope (G1); a tenant's rows walled by the database too,
  so one missed `WHERE` in Rust cannot leak them (D4).
- Values never in the SQL text; table and column names written once.
- PostgreSQL's own rule for serialization failures: "retry the complete transaction, including all
  logic that decides which SQL to issue and/or which values to use".
- Work with what is installed: sqlx for the driver, pool, migrations and transactions; SeaQuery for
  building statements (D7).

## Decision

1. **One engine, one owner.** Postgres, through sqlx, opened and scoped only by `platform/store`:
   connections, the role, `search_path`, `devagotchi.tenant` and `devagotchi.account`, transactions.
   No domain opens a pool, a connection or a transaction of its own. ClickHouse is an export for
   statistics (ADR 0001); the cache is optional and never an authority (ADR 0004).

2. **SQL only in `store.rs`, the domain's or the sub-domain's own** (`identity/passkeys/store.rs`).
   A store holds no decision: it reads and writes its own prefix's tables and maps rows to its
   `model.rs` types; `service.rs` decides. A store never queries another domain's tables: it calls
   that domain's `service`, or a view or `SECURITY DEFINER` function the owning domain's migration
   publishes for that question.

3. **New queries are built with SeaQuery.** Every new statement is a SeaQuery value over the store's
   `#[derive(Iden)]` enum for each table, bound through `SqlxBinder::build_sqlx` so every value is a
   parameter, and wrapped in `AssertSqlSafe` only as builder output (as `providers/store.rs`'s
   `built` does). SeaQuery's `to_string`, which writes the values into the text, is for a test's
   expected SQL only. Today's `&'static str` queries keep persistence rules 17 and 18 until their
   domain's pull request (program step 7) rewrites its store; nothing is converted in bulk.
   Migrations, policies and functions stay SQL.

4. **Checked against the real schema by tests.** Neither the Any pool nor SeaQuery checks a query
   against the schema when it compiles, so every store method has a test that runs it on Postgres
   (the store fixture, G13), and CI's `hub-postgres` runs them all with
   `DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1`. A misspelt column or a wrong type fails there, before main.

5. **A migration is named for the domain whose tables it changes.** `NNNN_<prefix><what>.sql` in the
   crate that owns the tables, `<prefix>` the domain's table prefix from `naming.table-prefix`
   (`0070_authz_grant_ends.sql`). One migration changes one domain's tables; LF only; never edited
   or renamed once applied (sqlx checks each applied file's checksum). The migrations made before
   this keep their names. Program §5's table renames are one migration per domain, with no shim.

6. **Row-level security is the tenant and permission wall.** A tenant's table leads its key with
   `tenant_id`, has row-level security enabled and forced, and the `tenant_only` policy `USING` and
   `WITH CHECK` (persistence 8). A table staff may read adds a policy on
   `devagotchi.authz_can('<domain>:<action>')` (D4). A hub-wide table says why in its header. The
   hub works as `devagotchi_hub`, never as the tables' owner, who would bypass the policies, and every
   statement still names `tenant_id = $n` as a second wall (G8). A question across tenants goes only
   through a `SECURITY DEFINER` function answering the narrowest thing (persistence 10).

7. **Transactions and retries in one helper.** `transaction!` is the only way a domain writes, or
   reads a tenant's rows. Its block may run again whole, so ids and `now` are taken before it and
   nothing outside the store (HTTP, mail, push, a vendor's call) runs inside it (G9); a step shared by
   transactions is `<verb>_in(connection, …)` and opens none. A unique violation that outlasts the
   retries is answered as the domain's own conflict refusal, never as `unavailable`. No domain calls
   `begin()`, `BEGIN`, `SET ROLE` or `set_config`.

## Considered options

- **sqlx's `query!` and `query_as!` for every query.** Compile-time checked, the sqlx README's
  headline; it needs `DATABASE_URL` at build time or a checked-in `.sqlx` from `cargo sqlx prepare`,
  and a concrete Postgres connection, which the Any pool is not. Rejected now; with the move to a
  Postgres pool (below) it would still be a second way beside SeaQuery's dynamic statements.
- **`sqlx::QueryBuilder`.** On the Any pool its placeholders are `?`, which Postgres refuses
  (persistence 17). Rejected.
- **An ORM** (SeaORM, Diesel). A second model of each table beside `model.rs`, and transactions G9
  wants explicit behind its API; "SQLx is not an ORM" by design, and SeaQuery is SeaORM's builder
  without the entity layer. Rejected.
- **String SQL for new code too.** Plain to read, but every dynamic list numbers `$n` by hand and
  every column is spelt in several strings. Rejected for new queries (D7).
- **Tenant isolation in Rust only.** One missed condition shows another tenant's rows. Rejected (D4).

## Consequences

- The SQL outside `store.rs` moves into stores domain by domain, with ADR 0021's sub-domains;
  `catalog/stored.rs`, `mutations.rs` and `schema.rs` become the `store.rs` of `catalog`'s parts.
- New domains write SeaQuery from their first line (as `authz` and `providers` do); old stores keep
  their strings until their pull request.
- R3's rest (row-level security by permission on the measurement tables and plans) follows point 6.
- Moving the store from the Any pool to a Postgres pool is a store-wide change of its own (every
  `*_in` signature and `transaction!`), and the operator's to order.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `naming.table-prefix` | proposed; to enforce, its list extended to every domain | points 5, 6 |
| `every_table_in_the_hub_schema_carries_its_domain_prefix` (`apps/hub/src/engine/store/tests.rs`, hub-postgres) | in place | point 5 |
| `assert_line_endings` in each crate with migrations | in place | point 5 |
| The store tests' REQUIRE guard (`platform/store/src/testing.rs`) | in place | point 4 |
| Catalog test: row-level security, grants and lookup-function locks on every table (persistence's check 1) | planned (B6); to build | point 6 |
| `shape.sql-only-in-store` | new, for POA&M 111 ("SQL only in `store.rs`"): `sqlx::query*` calls and SQL text only in `**/store.rs` and `platform/store`; baseline today's files | point 2 |
| `naming.migration-names` | new, for POA&M 111: a new migration is `NNNN_<prefix>…` with a prefix from `naming.table-prefix`; baseline today's | point 5 |
| `boundary.transactions-through-the-store` | new, for POA&M 111: `.begin()`, `BEGIN`, `SET ROLE` and `set_config` only in `platform/store` (the `forbidden_text` engine) | points 1, 7 |

## The work it creates

Closes with POA&M **111** ("SQL only in `store.rs`"). Proposed new items, numbered in
[the POA&M](../../poam.md) on 2026-12-22 and open until this decision is accepted (first labelled
0023-a to 0023-c):

- **139** Every hub domain's SQL in its `store.rs` (or a sub-domain's), with ADR 0021's
  sub-domains, domain by domain.
- **140** The schema checks: the catalog test of row-level security and grants, `naming.table-prefix`
  and `naming.migration-names` enforced.
- **141** If the operator orders it: the store on a Postgres pool in place of the Any pool, with
  Postgres's own types (JSONB, `TIMESTAMPTZ`, UUID) for new columns.

## For the operator to decide

- Whether the store moves from the Any pool to a Postgres pool (recommended, as its own plan:
  item 141), and when in the order.
- Migration names by prefix from the next number on, with today's names kept as they are.

## Accepted with

- The store moves from the Any pool to a Postgres pool (recommended), as its own plan (item 141), after milestone M1.
- Migrations take their domain's prefix from the next number on; today's names stay.

## Sources

Read 2026-12-22:

- sqlx, README ("compile-time checked queries without a DSL"; the `Any` driver; "SQLx is not an
  ORM"; `migrate!`): https://github.com/launchbadge/sqlx
- sqlx, `query!` (`DATABASE_URL` at build time or `.sqlx`, `cargo sqlx prepare`):
  https://docs.rs/sqlx/latest/sqlx/macro.query.html
- SeaQuery, README (queries as syntax trees; `build` returns SQL and values passed "through the
  binary protocol"; `to_string` for testing and debugging): https://github.com/SeaQL/sea-query
- sea-query-sqlx (`SqlxBinder::build_sqlx` into `query_with`): https://docs.rs/sea-query-sqlx/latest/sea_query_sqlx/
- PostgreSQL, Serialization Failure Handling (40001, 40P01, 23505; retry the whole transaction):
  https://www.postgresql.org/docs/current/mvcc-serialization-failure-handling.html
- PostgreSQL, Row Security Policies (owners bypass unless `FORCE`; default deny; `USING`,
  `WITH CHECK`): https://www.postgresql.org/docs/current/ddl-rowsecurity.html
