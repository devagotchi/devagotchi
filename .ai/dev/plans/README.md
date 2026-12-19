# Plan registry

**The work order: [the POA&M](poam.md)** (2026-12-19): every known weakness with what closes it,
in sprints; only the active sprint is worked, and each sprint ends at the operator's review on
the preview server.

Current source-consolidation work follows [complete preserved-source absorption](absorb-preserved-sources.md)
and its [execution packets](absorption/implementation.md). Author all five sources locally,
oldest first, before starting CI or CI-triggering pushes. Earlier increment schedules below
do not override that operator instruction; planning rows are not implementation evidence.

Use [TEMPLATE.md](TEMPLATE.md) for new task/PR plans. Keep each plan linked to its issue
and actual PR once created; use `not_created` before a PR exists, never invent a URL.
Plans are requested deliverables here, not a general permission to litter the repository
with scratch notes. Private logs/evidence stay outside Git.

Start with [the roadmap](roadmap.md): every capability of the platform by domain, across the solo, commercial and internal builds, with its state, its evidence and what is next (2026-12-08). Then [the program](program.md): every operator instruction in one place, the target structure, the order of the work and its status (2026-11-25). It replaces the order of the plans below. Then [the path](path.md): every feature asked for, in order, each proven on the operator's own server and
the phone before the next phase; the cloud waits until it is all proven. The work that gets
the one-user edition there is ordered in [the one-user edition](one-user-edition.md)
(increments 208 onward). Then the
[roadmap](roadmap.md): AgenticFF ([factory](agenticff-factory.md)), the
[phone](mobile-experience.md), the [browser](browser-experience.md), the
[plugins](plugins.md) and the [cloud edition](cloud-edition.md).

Active: [staff roles](staff-roles.md), one account and the roles it holds on a hosted hub (2026-12-10); [the operator console](operator-console.md), the app's navigation and the console in Svelte; [home](home-dashboard.md), the person's dashboard, guided; [its overview](operator-overview.md); [launch](launch-ui.md), the Devagotchi look, claim in the UI, machines through the plugin, the chat overlay.

Active: [One account, one list of its sessions, one stream of what happened](sessions-and-events.md) ([ADR 0008](../../../docs/adr/0008-one-account-one-session-list-one-event-stream.md), proposed 2026-12-14): every surface (dashboard, phone app, AI plugin, email) a view of the same stream, in the same words.

Active: [Claude works on the first try: an AI identity at connect](ai-identity-at-connect.md) (session lengths, an identity per AI, templates; A5 done by #384).

Active: [Identity: one Shippin ID for every app, and every app its own sign-in](identity.md)
([ADR 0006](../../../docs/adr/0006-one-shippin-id-every-app-its-own-sign-in.md), proposed 2026-12-07);
[the rewrite: every major area on its golden pattern](rewrite.md), batch by batch
([B1](desktop-commander-b1.md) and [B2](link-and-join-b2.md) merged;
[B2a: main builds again](main-builds.md) merged;
[B3: AgenticFF board operations](board-operations-b3.md) merged;
[B4: the rest of the hub MCP surface](hub-mcp-surface-b4.md) merged);
[The standalone build: what is left, in order, and where each piece lives](standalone-build.md)
(the order across every plan below, the target tree and the naming rules);
[AI development contracts and local capture](ai-development-capture.md);
[Make alpha = pre-release obvious](alpha-stage-obvious.md);
[Server baseline: installed the way a public customer would](server-baseline.md);
[The landing page: layman interactives from the real product](landing.md);
[Dormant machines and signing back in by a link](dormancy-and-reauth.md);
[Knowledge beside the product: Terms, KnowledgeDrops and DidYouKnow](knowledge.md);
[Connecting an AI: checkable permissions, and moving a guest account into yours](connect-scopes-and-guest-merge.md);
[Agentic Factory Flow: the visual factory, and one set of actions the person and any AI share](agenticff-factory-flow.md);
[Telemetry and feedback: Desktop Commander's last two capabilities, done honestly](telemetry-and-feedback.md);
[Root steps: the AI asks, the person approves with a passkey, it runs once as root](root-steps.md);
[Structure cleanup](structure-cleanup.md); [The kernel](kernel.md);
[Documents on a machine: PDF, Excel and Word](documents.md); [Token economy: every answer worth its tokens](token-economy.md); [macOS machines](macos.md); [The solo release, built on one branch](solo-release.md); [PDF: write_pdf, read_pdf and the shared font pack (spec, approved 2026-11-30)](write-pdf.md); [dev build on the phone, dev stats and diagnostics export (spec, in review)](dev-build-and-diagnostics.md);
[v0.1.0 release readiness](v0.1-release-readiness.md);
[Comped plans and usage: friends and family on a paid plan, and what everyone uses](comped-plans-and-usage.md);
[The authoring framework: one canonical shape, checked, scaffolded and mapped](authoring-framework.md);
[Tenancy to the cloud repository: ADR 0007 M2, slice by slice](tenancy-to-cloud.md).
Broader product delivery remains in the [canonical release plan](../../../docs/implementation-and-release-plan.md).
- [components.md](components.md): components first. One shell, one tested component set (Bits UI behaviour, ColdLight's look, maintained libraries for charts, code, terminal, markdown, forms and passkeys), every screen and chat card built from them, each checked by screenshots (proposed 2026-12-15).
