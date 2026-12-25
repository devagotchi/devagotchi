---
status: active
category: commercial
type: decision
updated: 2026-12-23
---

# Editions: what is core and what is cloud

This is the boundary. Check it before adding anything that only a hosted service would need.

| Lives in | What belongs there |
|---|---|
| **Core** (`devagotchi/devagotchi`, this repository, source-available under [FSL-1.1-ALv2](../../../LICENSE)) | One environment with its owner and local users and permissions: the hub, AgenticFF boards, notes and approvals, the phone app, self-hosting, connectors for third-party AI clients, API keys, sign-in providers, signals, statistics, and environment settings |
| **Multi-tenant** (moving to the private `devagotchi/devagotchi-cloud` under [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md); until its M2 lands, the `tenancy` domain in this repository) | Multiple customer environments on one service: customer provisioning, tenant organisations, public sign-up and its limits, `tenancy.mode multi`, `/operator`, tenant plans. Only the enterprise build carries it; no multi-tenancy code stays in this public repository once M2 lands. Local accounts and permissions remain in core |
| **Cloud** (the private repository `devagotchi/devagotchi-cloud`) | Hosted-service operations: billing, plan enforcement for a paid service, tenant provisioning at scale, hosted deployment configuration and secrets, and enterprise chat |

Rules:

1. A self-hoster gets every feature that works on one hub. Cloud adds running it for many.
2. Cloud reuses this core unchanged: its private repository holds this one as a git submodule
   pinned to a release tag, and moves by bumping that pin ([cloud edition plan](../../commercial/plans/cloud-edition.md)). It is never a fork, since a
   GitHub fork of a public repository stays public and drifts from upstream.
3. Enterprise code, secrets and hosted-service deployment configuration never go in this repository.
4. The license (FSL-1.1-ALv2) allows self-hosting for one's own and one's organization's use
   and forbids offering the core to others in a commercial service that competes with it; that
   is what the cloud sells. Each version becomes Apache-2.0 two years after it is published.
5. **Identity** ([ADR 0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md)): the
   Shippin ID (Nomen) is the one identity across every app of the suite, and Nomen is the only
   identity provider. Every app keeps its own sign-in (core) in one of three postures:
   standalone (its own accounts, the self-hosted default), joined ("Continue with Shippin"
   added) or Shippin-managed (the Shippin ID only, activated per app). No app becomes an
   identity provider for another.
6. Every setting a person changes has a guided page, grouped by what it is for. A setting that only
   exists as a file or an environment variable is unfinished.

## How each edition is claimed and run (2026-12-14)

The operator, 2026-12-14: a self-hosted iteration a solo founder runs alone, or the free tier
where devagotchi.com runs the instance with its staff and support, and the plugin telling which
from the hub it is pointed at.

Updated 2026-12-19 (the operator: "the solo/founder and then the commercially hosted enterprise
version … a true competitor to desktop commander and allow those solo founder enthusiast to contact an
expert or manage their own instance"). The offers, as open-core products offer them (GitLab: CE
self-managed, GitLab.com, professional services; Grafana: OSS, Cloud, Enterprise):

| | Solo founder (self-hosted core) | devagotchi.com (hosted) | Managed, or an expert |
|---|---|---|---|
| What it is | the more limited release, on the founder's own server: one owner and the people they add; their machines, AI apps, documents, board, phone; Postgres, ClickHouse optional | the same product run by Devagotchi: a free space for anyone, paid tiers, a dedicated hub as a paid option (ADR 0003) | Devagotchi runs the founder's own instance on infrastructure they name, or an expert helps them run theirs |
| Who installs it | the founder: one line on a fresh VM (`install.sh`) | Devagotchi, on the service's servers (`--tenancy multi`) | Devagotchi, from the operations panel or by hand |
| Who runs it | its owner: whoever claims it with the setup link the install prints, then their own account; no built-in account | whoever claims it with its setup link runs the service; email operators named at install join once verified | the customer owns it; Devagotchi's access is granted by them, timed and audited (ADR 0003, decision 5) |
| Their panel | the app, and its Settings, grouped by domain (ui.md U21) | the operations panel on `ops.` (Cloud Admin) apart from the customers' `app.` (docs/platform.md, "The addresses") | the operations panel, per instance |
| Everyone else | the people the owner adds | customers: a space when they sign up or their AI connects | the people the customer adds |
| Getting help | "Talk to an expert" in the app, which reaches Devagotchi's support with the founder's consent (POA&M 59) | support from staff (consent-based access) | the expert or the managed service |
| Starting over | `install.sh --reset DOMAIN` (a backup first) | the same, only when it is truly needed | from the panel |

**How the plugin tells them apart.** Every hub answers `/.well-known/devagotchi.json` with:
- `edition` (`cloud` or `self-hosted`);
- its MCP address;
- where to sign in;
- whether anyone may sign up;
- where it is claimed, only while it can be.

The plugin's connect skill reads it before anything else and guides the person by it: one
plugin for both editions, set by its hub address.

**Who each is for** (the operator, 2026-11-18: "devagotchi and wardenmesh for the indie/solo the
enterprise the small/med business"; recovered 2026-12-22):
- **Indie and solo:** the self-hosted core, or a free space on devagotchi.com.
- **Small and medium business:** devagotchi.com's paid tiers and teams (commercial-launch 9.5).
- **Enterprise:** managed deployments and the white-label offer
  ([cloud edition](../../commercial/plans/cloud-edition.md) decision 6, C11; POA&M 90).

The hosted tiers and their addresses are cloud-edition decisions 3 and 6.

**AgenticFF in the self-hosted release** (recovered 2026-12-22). The operator's words:
- 2026-11-17: "the agenthub is limited".
- 2026-11-18: "the agenthub is suppose to be a basic version not the full".
- 2026-12-05: "solo/founder release will just have a basic version of the pipeline driven
  agenticFactoryFlow".
- 2026-12-09: the solo release "provides full capabilities from desktop commander and agent-hub".
- 2026-12-19: the solo self-hosted release "is acknowledged a more limited version".

Read together: the self-hosted release carries AgenticFF in its basic, pipeline-driven form, and
the hosted service carries the whole factory. **For the operator to decide:** which of AgenticFF's
parts stay out of the self-hosted release. Rule 1 above ("a self-hoster gets every feature that
works on one hub") holds until he names them.

## Current clarification: 2026-11-20

The first GitHub release is self-hosted / indie: one installation, one environment, an owner
and users of that environment. It has no multi-tenant hosting. Account creation must not
provision another customer tenant. Local users, their access grants and revocation stay in
core when R4 separates commercial tenancy. Existing internal scope keys and database access
controls are not removed merely because their names contain `tenant`.

Development runs this same self-hosted configuration in Docker. The requested owner login
is applied only to that deployment, through the existing account/password flow; no known
credential ships in the image, Compose defaults, repository or release assets. Login after
restart and an ordinary user's denied admin actions must be verified on the deployed build.

The commercial public offering follows the accepted GitHub release and includes a free
tier. Hosting, billing and public-service optimizations remain separate from local-user
management. See [release readiness](../../deployment/archive/v0.1-release-readiness.md#self-hosted-baseline-2026-11-20).

This clarification supersedes the one-account/no-local-user restrictions in the historical
2026-11-18 decision below. The historical decisions are retained with that qualification.

Decided by the operator on 2026-11-14, and recorded so this repository does not invent them:

- The free edition is one developer's hub on their own VM. Multi-tenancy (`tenancy.mode multi`,
  `/operator`, plan limits) stays in this repository but as its own crate, outside the default
  build ([free edition plan](../../product/archive/free-edition.md), R4).
- The commercial cloud is a marketing site and a hosted service at devagotchi.com, with a free
  tier. Its repository is `devagotchi/devagotchi-cloud` (private, made 2026-11-14); none of its
  deployment belongs in this repository.
- Sign in with Shippin (Nomen) has a card on `/admin` -> Sign-in from a hub's first start. The
  switch on that card offers it, on once the issuer is saved, and turns it off without deleting
  the issuer. The issuer, client id and secret are settings: type them, or pass
  `install.sh --nomen ISSUER` with `DEVAGOTCHI_NOMEN_CLIENT_ID`. Nothing in this repository
  fills in an issuer. A hub with no issuer shows no Shippin button, so Google still needs the
  owner's own client until an issuer is set. Signing in with no client registered at all is
  S0 (Nomen accepts Client ID Metadata Documents). That change is in Nomen, not this
  repository, and has not landed ([free edition plan](../../product/archive/free-edition.md)).
- Billing, when the cloud repository has code, is Stripe. Plugin submission comes later.
- A self-hosted install names its own hub. No hostname or address is a default in code,
  scripts, or examples.
- Decided 2026-11-15 ([ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md)):
  free sign-ups run in pooled cells (the tenancy crate); paid, managed and consulting customers
  each get their own instance of the same release a solo developer installs from GitHub,
  deployed by the private panel to Shippin, AWS, Google Cloud, Oracle or a customer's host.
  Staff reach inside a customer's hub only through access its owner grants.
- Decided 2026-11-15: Dragonfly is an optional cache, off unless configured
  ([ADR 0004](../../engine/decisions/0004-optional-cache-dragonfly.md)); AgenticFF is Postgres in every
  form, a library in Devagotchi and Shippin and a binary or container on its own
  ([ADR 0005](../../agenticff/decisions/0005-agenticff-postgres-everywhere.md)).
- What the cloud replaces is `apps/hub/src/commercial/extensions/mod.rs`: extra routes, plan limits, tenant
  lifecycle, and an in-process event hook. Each default is what a self-hosted hub already does.

Decided by the operator on 2026-11-18:

- **Three builds, one licence (FSL-1.1-ALv2 stays):**
  - *The Shippin build*: commercial and multi-tenant. Today's multi-tenant `main` is its basis; [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) moves its tenancy code to `devagotchi/devagotchi-cloud`.
  - *The standalone GitHub release* (historical; local-user restriction superseded above): free, and tailored to **one** user. It does not offer
    managing other users or customers. The owner manages their own projects and their
    startup's systems. The Core row above was corrected to match: organisations and roles were
    listed there and now sit on the multi-tenant side. The standalone release gets there through
    [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) M2 (tenancy moves to the
    private repository). Until M2 lands, `/admin` shows a People section (sign-up limits and
    organisations, `apps/hub/src/ops/settings/web/admin.rs:224`, `:231`, `:251-255`) even on a
    single-owner hub; M2 removes it from core.
  - *Managed deployments*: offer multi-tenancy (how a client's hub is made, tagged, listed and updated from Cloud Admin: decided 2026-12-23 by [ADR 0032](../../deployment/decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md)). [ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md)
    describes a paid instance as running "no tenancy code"; [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md)
    settles it: a managed instance runs the enterprise build from `devagotchi/devagotchi-cloud`,
    and runs core alone when its customer wants no accounts of their own.
- **AgenticFF is provided either by Devagotchi** (the library inside the hub, as today) **or by
  a separate service hosted by Shippin.** Both are the same AgenticFF on Postgres
  ([ADR 0005](../../agenticff/decisions/0005-agenticff-postgres-everywhere.md)).
- **What Devagotchi is for:** the central point for a solo builder working across tools and
  customers (Replit, VS Code, Base44, Codex CLI, Figma) and services (Infisical, Qdrant,
  SurrealDB Cloud, HydraDB). Integrations are set up once, not per project
  ([connections](../../connections/plans/connections-gateway.md)). It follows behaviour, state, intent and
  history, and when the user starts a new project it asks whether that should be a Devagotchi
  project (with AgenticFF), which they can undo later from the project's settings
  ([factory](../../agenticff/archive/agenticff-factory.md) F23).
- **Plugins** for VS Code, Codex, Claude Code, the terminal/CLI, Claude Desktop and ChatGPT
  Desktop, with their UI on the user's machine, deterministic first: [plugins](../../clients/plans/plugins.md)
  G11 to G15.

Open, not a commitment (operator, 2026-11-18): **LiftOffDB.** A planned fork of Turso (Turso
joined Supabase, announced 2026-10-02, as the operator states it) built for concurrent writes.
Tiers starter, then managed, then advanced, with no capability lost from one tier to the next;
the starter tier accepts single points of failure in exchange for quick recovery, backups and
virtualization. The plugin's dynamic components (plugins G12) are its first consumer. Postgres
stays for the multi-tenant builds (the Shippin build and managed deployments). Whether the
standalone release uses an embedded engine is undecided until a test port proves it; until
then the standalone release stays on Postgres like every other build.
