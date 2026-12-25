---
status: accepted
categories: [every]
decides: Each domain owns its configuration and registers its live settings; `config/` only loads.
date: 2026-12-22
---

# ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads

Status: accepted on 2026-12-22 (the operator, 2026-12-22, answering "accept them, or tell me what to change": "acceptd"). The second of five backend decisions (0021 to
0025). Answers [the organization audit](../research/2026-12-22-organization-audit.md) finding
10 and the settings row of finding 4. Builds on
[ADR 0021](0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md)
(one concept, one domain), [identity-and-config](../../identity/patterns/identity-and-config.md) Part A (C1 to
C8), G2, G3 and G8 of [the shared rules](../patterns/shared-rules.md), [platform-foundations](../../ops/plans/platform-foundations.md)
D3 (one vault for providers' keys) and [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) (Shippin's
pieces leave core).

## Context and problem statement

The operator, 2026-12-22: "real world rust best practices that would ensure that our configuration
files are truly separate". On 2026-11-25 (the program §1): "Nothing hardcoded. Everything is
configurable."

What the hub has (main at acf9519b):

- **One struct for every domain.** `HubConfig` (`apps/hub/src/engine/config/mod.rs`) has 26 public
  fields, and `config/` holds the section types of other domains in 12 files of its own
  (`analytics.rs`, `machines.rs`, `tenancy.rs`, `workflows.rs`, `shippin.rs` …) plus `hosts/`,
  `telemetry/` and `live/`. 88 files outside `config/` import `crate::config`, so any domain can read
  any other's section, and a change to one section's type touches the struct every domain holds.
- **Two homes for live settings.** `config/live` (the `SETTINGS` catalog, `LiveSettings` with one
  field per setting of several domains, `DEPLOY_TIME`, `SPLIT_SECTIONS`, `PAGE_ONLY`) and
  `settings/` (the page, the save path, the `hub_settings` table) both claim `hub_settings`.
- **The environment is read in 10 non-test files** of the hub; five of them are not among C1's
  entry points (`agenticff/issue_lifecycle`, `dns/cli.rs`, `identity/web/email.rs`,
  `identity/web/providers.rs`, `offers/nomen.rs`).
- **Secrets are sealed in five domains' code**, 12 non-test files across `connections`,
  `extensions`, `identity`, `providers` and `settings`, in six tables of their own (platform-foundations,
  "What exists"); D3 made one vault for providers only.
- **What is right already, and kept:** every section is `deny_unknown_fields` and fails closed at
  start with the dotted key (C2); a secret in config is only a `*_env` name or a 0600 `*_file` (C3);
  every key is a live setting or a deploy-time line saying why (C4, C8); the file wins (C5); a
  live value is read at the moment of the decision (C6).

## Decision drivers

- Config is "everything that is likely to vary between deploys", kept strictly apart from code, so
  the code "could be made open source at any moment, without compromising any credentials"
  (the twelve-factor app).
- A component reads only its own section; established Rust loaders do exactly this (figment's
  `focus` and `extract_inner`: "Deserializes the value at the `key` path ... into `T`").
- One registry, one save path and one audit event for every live setting.

## Decision

1. **Each domain owns its deploy-time section, in its `model.rs`.** `<Domain>Config` derives
   `Deserialize` with `#[serde(deny_unknown_fields, default)]`, implements `Default`, `check()`
   (each message names its dotted key: "analytics.retention_days is 1 to 3650") and
   `from_env(env)` for its own variables. Its key in `hub.json` is the domain's name and its
   variables start with it (`"machines": {…}`, `DEVAGOTCHI_HUB_MACHINES_*`: N2, one prefix names a
   thing everywhere). Even the process's basics are a domain's: `listen` is `serve`'s, the public
   names are `hosts`' (ADR 0011).

2. **What is config, and what is a constant.** A value is configuration when it varies between
   deploys or a person may want to change it: then it is a section key or a live setting, with its
   default and its range. A bound or a word that two sides compare, or that a released wire carries,
   is a `pub const` in its domain's `model.rs` (G3), not a setting: changing it per deploy would
   break the peers that read it. "Nothing hardcoded" is met by every tunable value being one of the
   first kind, never by a literal.

3. **Each domain registers its live settings with the one registry.** A domain declares its live
   settings as data, `pub const SETTINGS: &[Setting]` in its `model.rs` (key `<domain>.<key>`, kind,
   default, the range from the same `const` its `check()` uses, the card it is shown on), and
   `settings::registry()` lists each domain on one line, as `api::domains()` lists endpoints.
   `settings/` owns the table (`hub_settings`, `settings_` after program §5), the save path (origin,
   permission, a pinned value refused, the audit event), the pinning (C5) and the handle a domain reads
   its value through at the decision (C6). `config/live` moves into `settings/`; `LiveSettings`'
   per-field struct gives way to each domain's own typed view of its keys.

4. **`config/` is the loader only** (program §5's `deploy_config`). It reads `hub.json`, takes the
   environment once from its entry point, hands each domain its own section and runs that section's
   `check()`, runs the few checks that span sections, and composes `HubConfig` as one field per
   domain, each typed by its domain. It defines no section type.

5. **No domain reads another's configuration.** A domain is built with its own section and the
   handle to its own live settings. What it needs from another domain's settings it asks that
   domain's `service` (the public names from `hosts`, never `config.hosts`). Only the wiring (`serve`,
   `cli`) holds `HubConfig` whole.

6. **The environment is read at entry points only** (C1, G8): `config`'s file loader, `serve`'s start
   and the command line's start, and passed on as `&dyn Fn(&str) -> Option<String>`. Tests pass a
   closure and never set the process's environment.

7. **Secrets only through the secret store.** In configuration a secret is only a `*_env` name or an
   absolute 0600 `*_file`, filled at deploy from the deploy's secret store (Vaultix, or the
   operator's own), never a value in the file or a password in a URL (C3). At run time a secret a
   person enters is sealed (`Sealer::seal(name, secret)`, AES-256-GCM bound to its name) and kept in
   one vault, by the name `<domain>:<record>:<field>`, opened only to make the call that needs it
   (integration rule 5), and never answered, logged, audited or put in an event. A domain asks the
   vault; it does not seal or keep a secret column of its own. The six tables that seal their own
   move into the vault, domain by domain.

8. **The front door says it.** Each domain's *Settings* section names its config key, its variables
   and its registered live settings, and the C4 test runs per domain: every key is in exactly one
   place, a registered setting or a deploy-time line saying why.

## Considered options

- **Keep one `HubConfig` with every section beside it** (today). One file to read, but 88 files reach
  into it and every domain can depend on any other's section. Rejected.
- **A layered configuration library** (figment's `merge`, `join`, `focus`; config-rs). Per-section
  extraction and the source of each value are good; it is a second loader beside serde, and the hub
  already names the dotted key and its source in every message. Rejected for now; taken if a fourth
  source joins the file, the environment and the settings page.
- **A settings table per domain.** Several save paths, audit events and pages for one kind of thing.
  Rejected; one registry and one table, rows keyed `<domain>.<key>`.
- **The environment only, as twelve-factor writes it.** Brokers, grants and boards are nested lists
  that variables carry badly. Its point is kept: the structure in the file, each key overridable by
  its own variable, secrets as references, nothing grouped into named "environments".
- **`#[serde(flatten)]` of each domain's section into one struct.** serde does not support `flatten`
  with `deny_unknown_fields`, which every section keeps (G2). Rejected.

## Consequences

- `config/` shrinks to the loader, the file reader and the URL checks; its section files move into
  their domains' `model.rs`, and `config/shippin.rs` into the private repository (ADR 0007).
- `hub.json` keys and variable names follow their domains, so program §5's renames change them in
  the same commit as `deploy/`, its `.env` templates and `deploy/SETUP.md`, with no alias.
- A new live setting is one line in its domain's `SETTINGS`; the page, the row and the event follow.
- `boundary.hosting-through-the-seam`'s exclusion of `config/` narrows once `config/` only loads.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| C7 test, `apps/hub/src/engine/config/live/tests.rs` (`SETTINGS` ranges equal `check()`'s) | in place; moves to `settings/tests/` | point 3 |
| C4 test, every config key a setting or deploy-time | in place; runs per domain | point 8 |
| `boundary.hosting-through-the-seam` | enforced | the hosting seam stays the one question asked of config |
| `boundary.config-sections-in-their-domain` | new, for POA&M 111: no `pub struct <X>Config` under `config/` but `HubConfig`; baseline today's | points 1, 4 |
| `boundary.own-config-only` | new, for POA&M 111: a domain names no other domain's `<X>Config` type (the engine of ADR 0021's `boundary.other-domains-through-their-service`) | point 5 |
| `boundary.environment-at-entry-points` | new, for POA&M 111: `std::env::var` and `std::env::vars` only in the entry points (the `forbidden_text` engine); baseline the five other files | point 6 |
| `boundary.sealing-through-the-vault` | new, for POA&M 111: `Sealer::seal` and `open` called only by the vault (identity-and-config K2's planned check, as a bebop rule) | point 7 |

## The work it creates

Closes with POA&M **113** ("`config/` the loader only"). Proposed new items, numbered in
[the POA&M](../../poam.md) on 2026-12-22 and open until this decision is accepted (first labelled
0022-a to 0022-c):

- **136** The settings registry: `config/live` into `settings/`, `SETTINGS` declared per domain,
  `settings::registry()`.
- **137** Each section type into its domain's `model.rs`, `HubConfig` composed from them, the
  environment read only at the entry points.
- **138** One vault for every run-time secret, by name, the six sealed tables moved into it.

## For the operator to decide

- Where the one vault for run-time secrets lives (point 7): a `secrets` domain of its own (prefix
  `secrets_`), the providers' vault of D3 widened to every domain, or identity's sealer kept with a
  sealed column per table as today.
- Config keys and variables named for their domains (point 1), which changes the `.env` of every
  server already set up, in the same commit and with no alias.
- Point 2's line between a setting and a constant, beside the program's "Nothing hardcoded".

## Accepted with

- Point 7, no recommendation in the draft, chosen by the architect: the one vault is the providers' vault of D3 widened to every domain (extending an existing owner, not a new one).
- Point 1: config keys and variables are named for their domains, with no alias, each server's `.env` changed in the same commit (pre-release: no shims).
- Point 2: the line between a setting and a constant as point 2 draws it.

## Sources

Read 2026-12-22:

- The twelve-factor app, III. Config: https://12factor.net/config
- serde, container attributes (`deny_unknown_fields` "not supported in combination with flatten";
  `default`): https://serde.rs/container-attrs.html
- figment (`merge`, `join`, `extract`): https://docs.rs/figment/latest/figment/ and `Figment::focus`,
  `extract_inner`: https://docs.rs/figment/latest/figment/struct.Figment.html
- Rust API Guidelines, C-GOOD-ERR (a check's error is meaningful and well-behaved):
  https://rust-lang.github.io/api-guidelines/interoperability.html
