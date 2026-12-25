---
status: accepted
categories: [commercial, product]
decides: One organisation (devagotchi) holds two repositories: the public core, and the private enterprise one where all multi-tenancy code lives and nowhere public; Shippin hosts it from outside.
---

# ADR 0007: Devagotchi core and enterprise, two repositories in the devagotchi organisation, Shippin as the host

Status: accepted. Date: 2026-12-07. Saved by the operator through the review component on
2026-12-10. M3 and M6 wait for the working alpha (operator, 2026-12-10).

## Authority and scope

The operator stated on 2026-12-07:

- "devagotchi was made clear to be powered by postgres and its own product powered by shippin."
- "I need to see it exist as a true stand alone commercial product so I can keep its code separated clean while having it appear as one to the user."
- "That meant that shippin or the separate enterprise repo was supposed to be under the devagotchi org."
- "It is not already made clear."

This ADR records that boundary. It supersedes cloud-edition plan D1 ("organisation: shippinAI, decided 2026-11-14", `.ai/areas/product/cloud-edition.md:111`), the Cloud row and the 2026-11-14 repository line of `.ai/areas/product/editions.md` (`:9`, `:50`), and the repository named in ADR 0003 (`.ai/decisions/0003-hosting-pooled-free-per-instance-paid.md:7-8`). It does not change ADR 0001, 0004 or 0005 (Postgres, ClickHouse, the optional cache, AgenticFF on Postgres).

## What the code says today (read 2026-12-07)

Read at devagotchi/devagotchi `97200a1`, devagotchi/agenthub `main`, shippinAI/devagotchi-cloud `4ddaf7a` (core submodule at `d171936`).

1. The private commercial repository is `shippinAI/devagotchi-cloud`, not in the devagotchi organisation. Recorded in `.ai/areas/product/editions.md:9`, `:50`, `.ai/areas/product/cloud-edition.md:111`, `:208`, `:232`, `:247`, `docs/adr/0003…:7-8`, `.ai/archive/product/one-user-edition.md:29`. The devagotchi organisation holds two repositories: `devagotchi` (public) and `agenthub` (public).
2. Multi-tenancy is in the public core's default build. `apps/hub/src/commercial/tenancy` and `apps/hub/src/site/offers` are 50 files, 11,840 lines, declared at `engine/hub/src/lib.rs:28`, `:34` with no feature gate. Tenant host routing (cloud plan C12) was added to core on 2026-12-06 in `97200a1` (+1,153 lines, `apps/hub/src/commercial/tenancy/hosts/`). The plan that moves it out (free edition R4, `.ai/archive/product/free-edition.md:169`) is "not started", and it keeps tenancy in the public repository as a crate outside the default build (`.ai/areas/product/editions.md:8`).
3. Core calls Shippin directly. `apps/hub/src/engine/config/shippin.rs` (provisioning API, Nomen organisation id, token), wired at `engine/hub/src/config/mod.rs:29`, `:49`, `:159`, `:270`, `engine/hub/src/offers/nomen.rs:19`, `engine/hub/src/serve/mod.rs:175`. No Cargo dependency on a Shippin or Nomen crate exists.
4. The hub's store is Postgres only, schema `devagotchi` (`platform/store/src/lib.rs:1-5`; `sqlx` with the `postgres` feature only, `Cargo.toml:85`). `README.md:152` describes the store wrongly.
5. `.ai/areas/product/editions.md:78` says the Shippin build's basis is "today's multi-tenant `main`", and `:87-90` leaves ADR 0003's "no tenancy code" in a paid instance unreconciled.
6. No check enforces the split. `deny.toml` has a `[bans]` section (`deny.toml:100`, `:116`) with no entry for cloud or Shippin crates. The cloud crate is 158 lines (`crates/cloud/src/main.rs`) and depends on `devagotchi-hub` by path (`crates/cloud/Cargo.toml`).
7. Licences differ: core `FSL-1.1-ALv2` (`Cargo.toml:50`, `LICENSE`), AgentHub `BUSL-1.1` (agenthub `Cargo.toml:9`). The licence choice is parked by the operator; this ADR does not decide it.

## Decision

1. **Devagotchi is its own commercial product, on Postgres.** Its record is Postgres in every build, schema `devagotchi`, as ADR 0001 and 0005 say. Shippin powers it from outside its code.
2. **Two repositories, one organisation (devagotchi):**
   - **Core, public:** `devagotchi/devagotchi`. One environment: its owner, local users and their grants, the hub, the broker, the machine link, AgenticFF (`devagotchi/agenthub` as a submodule), connectors, plugins, self-hosting. It installs and runs with no Shippin service up.
   - **Enterprise, private:** `devagotchi/devagotchi-cloud`, in the devagotchi organisation. All multi-tenancy code lives here and nowhere public. Multi-tenancy (tenant organisations, public sign-up, `tenancy.mode multi`, `/operator`, tenant addresses and names), pooled and dedicated cells and instances, managed hosting, the free hosted tier, billing and plans, organisation admin and audit across tenants, enterprise chat. It holds core as a git submodule pinned to a commit (a release tag once releases exist) and never edits it.
3. **Shippin is a host.** It reaches Devagotchi only through:
   - the hub's versioned HTTP and MCP API, and the enterprise control plane's versioned API;
   - adapters that core defines as traits with a default that does nothing: sign-in issuer (Nomen is one OIDC issuer among others), secrets (Vaultix), network (Wardenclyffe, Tailscale, Cloudflare), account provisioning.
   No Shippin crate is in either Devagotchi repository's dependency graph. No Shippin hostname or endpoint is a default in code, scripts or examples.
4. **One product to the user.** One sign-in (through the issuer adapter; central sign-in, cloud plan C14), one ColdLight shell (core's UI build; enterprise adds routes through `devagotchi_hub::extensions`), and links between the two. The user never sees the repository split.
5. **Enforced by CI, not by convention, once the working alpha exists (M6):**
   - core: `cargo deny` bans every enterprise and Shippin crate; a check fails on any git dependency outside the devagotchi organisation and on any Shippin hostname in source; a test proves the default build cannot provision a second tenant through web, API, CLI or MCP;
   - enterprise: a check fails when `core/` differs from its pinned upstream commit, and when enterprise code uses a `devagotchi_hub` path outside its public extension API.

## Proposed, not decided (advice to the operator)

Estate-specific code stays in `shippinAI`: Shippin's billing of its own services, provisioning on Gold and the operator's own servers, Nomen and Vaultix deployment wiring. Shippin consumes the Devagotchi enterprise edition the way any host would. Mark this accepted or strike it in review.

## Consequences (code moves)

- M1. Transfer `shippinAI/devagotchi-cloud` into the devagotchi organisation as `devagotchi/devagotchi-cloud`, same name (a GitHub transfer keeps history, issues and PRs). Update the references in finding 1 and the cloud README. Done 2026-12-10: the operator transferred it, and #373 updated the references.
- M2. Move `apps/hub/src/commercial/tenancy` (hosts included) and the tenant parts of `offers` and migrations `0007`, `0008`, `0012`, `0017` to `devagotchi/devagotchi-cloud` behind the extension API. Free edition R4's public crate (`.ai/areas/product/editions.md:8`, `.ai/archive/product/free-edition.md:169`) is dropped. Tenant row-level security and local-user scope keys stay in core's store (`.ai/areas/product/editions.md:28-30`).
- M3. Replace `apps/hub/src/engine/config/shippin.rs` and `offers/nomen.rs` with a provisioning adapter trait in core; the Shippin implementation lives outside core. After the working alpha.
- M4. Correct `README.md:152` to say the store is Postgres.
- M5. Rewrite `.ai/areas/product/editions.md` and `.ai/areas/product/cloud-edition.md` D1 against this ADR, and reconcile `.ai/areas/product/editions.md:78`, `:87-90`.
- M6. Add the CI checks in decision 5. After the working alpha.

*Redacted on 2026-12-23, as the repository is public: two of the operator's server names replaced by generic words. Nothing decided changed.*
