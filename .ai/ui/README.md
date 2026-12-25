# UI

The rules every screen follows are [ui.md](patterns/ui.md) (U1 to U23) and the UI decisions 0012 to 0019 below.

- **Owns:** every screen of Devagotchi (the hub's pages, the website and the desktop inspector
  as each converts) and ColdLight, its design system: the tokens, primitives, blocks, templates
  and patterns, their stories, their tests and the catalog. A domain's own screens, in
  `apps/web/src/routes/(space)/<domain>/`, are also its category's (the taxonomy names them).
- **Depends on:** the engine's JSON interfaces only, through `apps/web/src/api/` (U2). Nothing in the
  Rust workspace depends on it.
- **Intake:** components from other projects come in only by being rewritten here to ui.md;
  nothing is shared until its reuse is confirmed.

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Holds: The app and the phone: ColdLight, the shells, the screens, the server-drawn pages still in Rust and the knowledge shown beside them.

Governs: [`apps/web`](../../apps/web), [`apps/hub/src/ui`](../../apps/hub/src/ui).

## Decisions

- [ADR 0012: The operator's original ColdLight is absorbed into Devagotchi's, layer by layer, not re-invented](decisions/0012-the-original-coldlight-is-absorbed-not-reinvented.md): accepted. The operator's original ColdLight is absorbed into Devagotchi's, layer by layer, in four batches, not re-invented.
- [ADR 0013: One UI fabric: tokens, recipes, components, sections, templates and pages, each with one home](decisions/0013-one-ui-fabric-tokens-recipes-components-sections-templates-pages.md): accepted. One UI fabric: tokens, recipes, components, sections, templates and pages, each with one home, and a page only places what the fabric gives it.
- [ADR 0014: Visual families and backdrops are chosen by scope, as token data](decisions/0014-visual-families-and-backdrops-are-chosen-by-scope-as-token-data.md): accepted. Visual families and backdrops are chosen per section as token data, with contrast checked in every scheme.
- [ADR 0015: Depth, motion and effects are tokens, chosen by an effects tier, and held to a budget](decisions/0015-depth-motion-and-effects-are-tokens-held-to-a-budget.md): accepted. Depth, motion and effects are tokens, chosen by an effects tier and held to a budget per page.
- [ADR 0016: Every control answers a hand, and delight is earned and rationed](decisions/0016-every-control-answers-a-hand-and-delight-is-rationed.md): accepted. Every control answers a hand, and delight (quests, milestones, celebrations) is earned and rationed.
- [ADR 0017: The UI takes three typed signals only: actions, events and intents](decisions/0017-the-ui-takes-actions-events-and-intents-as-typed-signals-only.md): accepted. The UI and the engine exchange three typed signals only: actions, events and intents.
- [ADR 0018: Stories first: every state is a story, and the stories are the look and accessibility baseline](decisions/0018-stories-first-are-the-look-and-accessibility-baseline.md): accepted. Every state is a story, and the stories run in CI as the look and accessibility baseline.
- [ADR 0019: One phone shell: the portal to every service and AI, with the assistant as one surface](decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md): accepted. One phone shell: the portal to every service and AI, with the assistant as one surface.

Recorded in other categories, and governing this one too:

- [ADR 0009: Plans, decisions and agent context live in `.ai/`, by area](../process/decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md): accepted. One work order, one decision log, and plans kept by area (one per code boundary), all in `.ai/`, answer context rot; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0020: The built-in account returns, beside the person's own master account](../identity/decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted. The built-in account returns beside the person's own master account, with a one-hour single-use claim link and invite codes, and a commercial install starts with sign-ups closed; amended 2026-12-23, the claim page mails a fresh link to the owner address the install names; amended 2026-12-25, the claim makes the operator's sign-in, asks no customer field and lands in Cloud Admin.
- [ADR 0021: Layers and domains: what each layer may use, one concept in one domain, sub-domains nested with the same role files](../engine/decisions/0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md): accepted. Layers say what each may use, one concept lives in one domain, and sub-domains nest with the same role files; point 8's area cards amended by ADR 0034 (proposed, enforced pending the operator's word); the code grouped by service, ADR 0034's categories, by the amendment of 2026-12-25.
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../engine/decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted. Each domain owns its configuration and registers its live settings; `config/` only loads.
- [ADR 0023: Data access: Postgres through sqlx and the one store, new queries built with SeaQuery, SQL only in `store.rs`, row-level security as the wall](../engine/decisions/0023-data-access-postgres-through-sqlx-seaquery-sql-only-in-store-rls-as-the-wall.md): accepted. Data goes through sqlx and the one Postgres store, new queries in SeaQuery, SQL only in `store.rs`, with row-level security as the wall.
- [ADR 0024: Typed contracts from the engine to the UI and the AI: one name, one shape, one refusal, one live channel](../engine/decisions/0024-typed-contracts-from-the-engine-to-the-ui-and-the-ai.md): accepted. One name, one shape and one refusal per act, from the engine to the UI and the AI, over one live channel.
- [ADR 0025: Context that does not rot: a router per boundary, a generated card per domain, one home per fact, one reading order](../process/decisions/0025-context-that-does-not-rot-a-router-per-boundary-a-generated-card-per-domain.md): accepted. Context that does not rot: one home per kind of document, a router per boundary, a generated card per domain, one home per fact and one reading order; amended in part by ADR 0034 (proposed, enforced pending the operator's word).
- [ADR 0027: Who may, what is on, what the plan includes, and what we learn](../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md): accepted. Roles say who may, flags whether something is on, and the plan what is included, all decided in the engine; product analytics are pseudonymous.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](../commercial/decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
- [ADR 0034: One taxonomy for `.ai/`: category first, then kind](../process/decisions/0034-one-taxonomy-for-ai-category-then-kind.md): accepted. Every document in `.ai/` lives at `.ai/<category>/<kind>/`, organized as one taxonomy with standardized, self-describing names and links, as the operator asked on 2026-12-23; the specific choices, and the points of earlier ADRs it replaces, are proposed and enforced pending his word.
- [ADR 0035: Every document stays in its category and says its state; nothing is archived](../process/decisions/0035-every-document-stays-in-its-category-and-says-its-state-nothing-is-archived.md): accepted. Every document stays in its category's kind for good and says its state in its front matter; there is no archive, and a note's content is folded into its category's live pattern, plan or decision with its source named.
- [ADR 0036: The plugin carries the UI, and lightweight signals trigger it locally](../clients/decisions/0036-the-plugin-carries-the-ui-and-lightweight-signals-trigger-it-locally.md): accepted. The plugin carries ColdLight and every view on the person's machine; the hub, the AI, hooks and local code send typed signals that name what to show and carry its data, never the UI itself.
- [ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout](../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md): proposed. Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
- [ADR 0038: Work goes straight to main, organized before it is compiled, and checked by hand until there is a product](../process/decisions/0038-work-goes-straight-to-main-organized-before-compiled-and-checked-by-hand-until-there-is-a-product.md): accepted. Work goes straight to `main` the same day; it is organized before it is compiled; and no CI runs until the operator says there is a real product, so the checks are run by hand and reported.
- [ADR 0040: A business value is an input in Cloud Admin, never a file or a question](../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md): accepted. A price, a limit, a discount's length, a word on a page: each is an input in Cloud Admin with a sensible default, kept in Postgres, and never a file to edit or a question in chat.
- [ADR 0041: The public site shows the real product, is made to be found, and is run from Cloud Admin](../site/decisions/0041-the-public-site-shows-the-real-product-and-is-run-from-cloud-admin.md): accepted. The public site shows the product as it really looks, with recorded examples in plain words; it is made to be found by search; and its pages, posts and search settings are run from Cloud Admin.

## Plans

- [The full browser experience](plans/browser-experience.md): plan, superseded, updated 2026-12-25
- [Components first: one shell, one component set, every screen built from them](plans/components.md): plan, active, updated 2026-12-24
- [Home: the person's dashboard, guided](plans/home-dashboard.md): plan, implemented, updated 2026-12-25
- [Knowledge beside the product: Terms, KnowledgeDrops and DidYouKnow](plans/knowledge-beside-the-screens.md): plan, active, updated 2026-12-04
- [Launch: the Devagotchi look, claim in the UI, machines through the plugin, the chat overlay](plans/launch-ui.md): plan, active, updated 2026-12-19
- [The phone: the tailored mobile experience](plans/mobile-experience.md): plan, active, updated 2026-12-24
- [The phone app's navigation: swipe between tabs, a Go to sheet](plans/mobile-navigation.md): plan, implemented, updated 2026-12-25
- [Plan: the phone app, and tickets from what machines and AIs already emit](plans/plan-phone-and-signals.md): plan, active, updated 2026-12-25
- [Spec P1: the phone control app](plans/spec-phone-app.md): plan, superseded, updated 2026-12-25

## Research

- [ui/: the UI boundary](research/2026-11-29-ui-boundary-card.md): research, superseded, updated 2026-12-25
- [Launch, second wave: the research behind L14, L15 and L17](research/2026-12-12-launch-ui.md): research, active, updated 2026-12-12
- [The UI against the operator's requirements of 2026-12-22: what is built, what reaches a page, what the original had](research/2026-12-22-ui-audit.md): research, active, updated 2026-12-22

## Patterns

- [Pattern: a hub page and its form](patterns/hub-pages.md)
- [Pattern: knowledge beside the product, grouped as the code is](patterns/knowledge.md)
- [Pattern: the UI, Svelte on ColdLight](patterns/ui.md)

<!-- bebop:generated end -->
