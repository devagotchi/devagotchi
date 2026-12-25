---
status: active
category: connections
type: plan
updated: 2026-12-22
---

# Connections: the hub as the one place agents and apps reach outside services

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: operator, 2026-11-14: "start to incorporate connectors so this can be the hub
  for them to use with lovable to connect to resend or secrets for vaultix and nomen and the big
  known out there".
- PR: not_created (X3, X4, X5, X7 keys and the Svelte screen: local branch
  `increment-337/connections-gateway`, from `main` at 5b880c9b, for the operator to review,
  push and run CI)
- Branch / baseline: one `increment-N/<topic>` branch per milestone, from `main`; increment 337
  carried X3, X4, X5, the keys part of X7 and the screen on one branch, a commit each, as the
  operator asked
- Objective: a person connects a service once (Resend, Stripe, GitHub, Slack, Vercel, Supabase,
  Linear, OpenAI, Anthropic …) with its secret held by the hub or by their Vaultix. Their agents
  (MCP) and their apps (a Lovable app, over HTTP with a Devagotchi API key) call that service
  through the hub. Neither ever holds the secret; every call is audited per agent.
- Non-goals: a marketplace of our own; reading secret values back out (write-only, as Lovable,
  Vaultix and agent-hub's secret box all do); acting as an end user's OAuth app for every SaaS in
  the first milestones (API keys first, OAuth providers after).
- Canonical architecture / related plan: [roadmap](../../product/archive/roadmap.md), [factory](../../agenticff/archive/agenticff-factory.md),
  [hub settings](../../ops/archive/hub-settings.md) (sealed secrets, `crate::sealed`), [API keys](../../identity/archive/api-keys.md)
  (`KeyLimits`: a key that may call only what it was made for). Code: the hub's
  `apps/hub/src/connections/` (front door `mod.rs`; sub-domains `catalog/`, `apps/`, `email/`,
  `vaultix/`), its screen `apps/web/src/routes/(space)/connections/`, the Vaultix card
  `apps/hub/src/ops/settings/web/vaultix.rs`.

## Why this shape (research of 2026-11-14, primary sources in the factory plan)

- Lovable's own connectors are a gateway: the app holds one `LOVABLE_API_KEY` and an opaque
  connection key; provider tokens stay in an encrypted store nobody can read back; the gateway
  refreshes them (docs.lovable.dev/integrations/security). Lovable's custom MCP servers are chat
  context only, not the app's runtime, so a Lovable app reaches the hub over HTTP.
- Rechecked 2026-11-15 (docs.lovable.dev/integrations/mcp-servers, /any-api, /security): custom MCP
  servers in chat on every plan (a static IP is Enterprise); shared connectors are used by the
  deployed app at runtime; keys go in project secrets, never readable back; apps made from
  2026-05-13 on run on TanStack Start with server functions, older ones on Edge Functions. Lovable
  documents no general REST API, so a project comes home through the GitHub repo Lovable syncs
  it to, not through Lovable.
- Credential brokering at egress is where Infisical (Agent Proxy, Agent Vault), Composio, Arcade
  and Cloudflare MCP portals converge: the agent holds a handle, the broker attaches the real
  credential per host, and transcripts never carry it.
- The operator's own Vaultix (an Infisical fork, in the operator's own checkout) already has "proxied
  services" with 36 templates (resend, stripe, slack, github, vercel, supabase, linear, openai,
  anthropic …), placeholders swapped per host, and an MCP that returns references, never values.
  Machine sign-in: `POST /api/v1/auth/universal-auth/login`; a secret:
  `GET /api/v4/secrets/:name?projectId&environment&secretPath`, `Authorization: Bearer`.
- Nomen (its source, in the operator's own checkout) issues `client_credentials` and RFC 8693 token exchange
  (`act` delegation): the hub can call a Nomen-protected service as itself, or on a person's
  behalf with a token scoped to that call.
- OWASP Top 10 for Agentic Applications (ASI01–10): least privilege per tool, no secrets in the
  model's context, audit of every tool call.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| X1 | Catalog and connections: a template per service (host, auth placement, a test call), stored connections per tenant with the secret sealed (`settings.key`), a Connections page in the app (desktop and phone) to add, check and remove one | none | store tests on Postgres; page tests | done (increment 140): 11 services (Resend, Stripe, GitHub, Slack, Vercel, Supabase, Linear, OpenAI, Anthropic, Postmark, Notion), API keys first |
| X2 | Agents call through the hub: MCP `connection_call {connection, method, path, body}` restricted to the template's host and allowed paths; the hub attaches the credential, strips it from anything echoed back, audits per agent seat; `connections` lists what an agent may use (names only) | X1 | MCP tests against stand-ins; a secret never appears in a result | done (increment 140) |
| X3 | Apps call through the hub: one typed endpoint, `POST /api/v1/connections/call` with `connection_call`'s input (`CallIn`), and a Devagotchi API key limited to named connections (`KeyLimits.connections`, migration 0048; empty means none), for a Lovable or any other app's server code; CORS closed (server-to-server): a session cookie is never a credential and no preflight is answered | X2, API keys | HTTP tests; a key for one connection cannot use another | built (increment 337): `connections/apps/`, `/app/keys` names a key's connections; stand-in tests below. Not yet called by a real app |
| X4 | Resend first, end to end: template, `email_send` as a typed tool over X2, a guide on the page for a Lovable app (its edge function calls the hub with its key) | X3 | stand-in test; operator receipt with a real Resend key | built (increment 337): `email_send` (`connections/email/`), a sending-only Resend key accepted, the guide (server function and Edge Function snippets) on the Svelte screen; stand-in test below. Operator receipt with a real Resend key: not yet |
| X5 | Vaultix as the secret source: a connection's secret may be a Vaultix reference (`vaultix://<project id>/<environment>/<path>#<secret name>`: Vaultix reads a secret by project id, and the organisation is the machine identity's own); the hub signs in to Vaultix with a machine identity (universal auth) set on `/admin`, reads the value at call time, never stores it; only the hub's own environment (home tenant) reads through it | X2 | stand-in Vaultix test; operator receipt against their Vaultix | built (increment 337): `connections/vaultix/`, `/admin` → Vaultix, migration 0049; stand-in test below. Operator receipt against their Vaultix: not yet |
| X6 | Nomen: the hub as a Nomen client (`client_credentials`) for services that accept Nomen tokens, and token exchange so a call can carry the person's delegated identity (`act`) | X2 | stand-in token endpoint test | not started |
| X7 | The big ones as key templates: Stripe, GitHub, Slack, Vercel, Supabase, Linear, OpenAI, Anthropic, Postmark, Notion (the same 36 Vaultix ships, where they apply) | X2 | template tests | keys part built (increment 337): the plan's ten were already in; 16 more from Vaultix's templates with one fixed origin, one key and a read-only check (SendGrid, GitLab, Cloudflare, npm, Sentry, PagerDuty, Gemini, Mistral, Cohere, Groq, OpenRouter, DeepSeek, xAI, Together, Fireworks, Perplexity), 27 in all, each checked against its own API docs (cited in `connections/catalog/model.rs`); left out and why, in the same file. No live call to any of them |
| X7b | OAuth connections: GitHub, Slack, Linear (and any service that needs a person's own account) connected through the service's OAuth, the token held and refreshed by the hub | X7 | stand-in OAuth provider test; a real connection on the operator's account | not started |
| X8 | **Lovable, both ways**: (a) the hub as a custom MCP server in Lovable's chat, so a person's Lovable builder reaches their boards, machines and connections; (b) a Lovable app calls through the hub with its own limited key (X3), from a server function or an Edge Function, with the snippet for each; (c) **import from Lovable**: a project's GitHub repo cloned onto the person's machine or devspace, a board started from its README and TODOs (factory F5), and its secrets' *names* listed for the person to fill into Vaultix or the hub, never their values | X3, X5, factory F5 | a real Lovable project on the operator's account: chat reaches the hub, the app sends through Resend via the hub, the import makes the board and the secret list | not started |
| X9 | **Shippin.ai**: Sign in with Shippin (free-edition S0, D1) and a person's Shippin devspace as one of their machines, joined without a line (the devspace is provisioned already). The devspace is a client of the person's hub, never a hub of its own; Shippin's access to the devspace and the hub's machine grant are separate (agent-hub `34b15b9`, absorbed 2026-11-18) | free-edition S0, D2; cloud C10 | a devspace appears in `machines` after sign-in and runs `echo ok` | not started |
| X10 | **A person's own endpoint as a connection** (agent-hub `3ca781f`, `docs/devagotchi/26-connectivity.md` "Hosted resource attachment contract"; absorbed 2026-11-18): an HTTPS model API or MCP server the person runs (a Spark, a GPU box) is added like a catalog service: exact origin and allowed paths, its key sealed or a Vaultix reference (X5); no redirect followed; a hostname is not a grant; on a multi-tenant hub the resolved address is checked at call time against private, loopback, link-local and metadata ranges, with the address check AgenticFF uses for webhooks (`services/agenticff/src/wake.rs:80-143`, `is_public`), exported from that crate or mirrored in the hub (the hub has none of its own); an endpoint that is down stays registered and shows offline, distinct from permission denied and TLS failed; a management page and a model API are separate connections; revoking one closes its open streams | X2 | stand-in tests: a redirect to another host reaches nothing; a name resolving to 169.254.169.254 refused on a multi-tenant hub; offline, denied and TLS failure are three states; another tenant can neither list nor call it | not started |
| X11 | **Porta, the AI gateway** (the operator, 2026-12-03 and 2026-12-04, recovered 2026-12-22): one place that routes a person's model calls across their own subscriptions and API keys, with shared context (an agent's wording, confirmed by the operator on 2026-12-03). It is "its entire own crate that eventually will be part of rrflow": fully separate in code from AgenticFF, but one with it in the UI. "Yes I have bifrost getting setup as porta for us while we get the rust bersion established" (2026-12-04): Bifrost stands in today, so Devagotchi is built against a contract Bifrost meets, and the Rust Porta replaces it behind that contract. Until the alpha a person imports their own gateway, as a connection (X10's endpoint, or one of the hub catalog's routers, `catalog/presets/routers.json`: LiteLLM on loopback, OpenRouter). The Go agent-hub's `modules/gateway` (virtual keys, budgets, ordered fallbacks; POA&M 84) is what the gateway's behaviour is read from. The chat space's routes that call a vendor ([chat space](../../product/plans/chat-space.md) D6, D8) go through it once it exists | X10; the alpha; AgenticFF (program step 7b) | a call through Bifrost today and through Porta later answers the same, under one contract test; a person's own gateway imported as a connection | not started: waits for the alpha (the operator, 2026-12-04: "we need to stay focused on devagotchi first getting done") |
| X12 | **Vaultix offered from Devagotchi** (the operator, 2026-12-14, recovered 2026-12-22): "eventually we will have vaultix offered via through devagotchi so when a user has secrets we will ask would you like to activate your free tier of Vaultix. Then they can save UI to the local plugin for vaultix which will bi-directional sync and import from lovable.dev if possible, infisical, and google drive, and allow imports/ comma separated values". In this plan's terms: where a person adds a secret (X5, factory F4's page), the hub offers to activate Vaultix's free tier, which is Shippin-managed activation (ADR 0006 point 3) and never a default service in code (ADR 0007 decision 3). Vaultix's own views then come with the plugin's local UI ([plugins](../../clients/plans/plugins.md) G12). Imports from Lovable (X8's secret names), Infisical, Google Drive and CSV are Vaultix's | X5, ADR 0006 I4, plugins G12 | a person with no Vaultix is offered it once where they add a secret, activates it and sees the secret land there; an import from a CSV file | not started |

## Risks and approved decisions

- Increment 337 (2026-12-03), decisions the rows above did not settle, for the operator's
  review: X3 is one typed endpoint, not a pass-through proxy (`/{name}/{*path}`), because
  api.md declares an endpoint as one method and one path with typed input and output; an app
  cannot point a vendor SDK at the hub, it posts the call. A key that names connections may
  hold no scope (it calls no MCP tool then); over MCP the connection tools stay closed to keys.
  The app call's audit line keeps the account as its subject and puts the key's id first in
  the target (`<key id>: <METHOD> <path> <status>`), so the account's own history shows it.
  `email_send` grew the hub's tool-list budget by 977 bytes (its own cost, after the
  connection tools were cut by 236). Vaultix is read at every call, with a sign-in each time
  (no token cache). A Vaultix reference is the home tenant's only.

- Agentic factory flow F4 (2026-12-05, [plan](../../agenticff/plans/agenticff-factory-flow.md)): adding a connection
  is one action an AI can start and only the person can finish. `connections_add` is also the
  MCP tool `connection_add`, which takes the service, a name, a Vaultix reference (asked of the
  person) and a request's id, never the key. Without a key or a reference it answers
  `needs_input` with the hub's page `/input?request=<id>`; the person, signed in as the account
  the AI acts for, types the key there, and the hub adds the connection exactly as the screen
  does (checked with the service, then sealed as `connection:<tenant>:<name>`); the AI's next
  call sees the connection and the key only as set. Like the other connection tools it is
  closed to API keys (its facet's scope is `None`): only a person's signed-in AI client calls
  it. The screen's button, the tool and the page write one audit line, `connection_add`.
- A connection is a tenant's: never shared across tenants; its secret is sealed with the hub's
  key and never shown again (write-only), as sign-in secrets are.
- An agent can only reach a template's host: no open proxy (SSRF), private addresses refused
  unless the hub is single-tenant and the person allows it, as webhooks are (`wake.rs`).
- Every call is audited with the agent's seat, the connection and the path, never the body.
- A person's own compute and subscriptions are used first when set; the hub never falls back
  on its own to a paid API key, a new subscription or another person's quota; a provider limit
  pauses the work and says what the person can do next (agent-hub agent guide, 2026-10-21,
  absorbed 2026-11-18).

## Verification receipts

X1 and X2, 2026-11-14, Windows 11, Postgres 18 (docker), branch `increment-140/connections`:
- `connections_tests::a_connection_is_called_through_the_hub_and_its_key_never_leaves_it` on
  SQLite and Postgres (a database made, so the Postgres half and its row-level security ran),
  against a stand-in service that echoes the key back: a refused key is not kept; another
  site's form, an unknown service and a bad name are refused; a good key is checked, sealed and
  shown as its last four; `connections` lists it by name; `connection_call` reaches the service
  with the key and returns the answer with the key redacted; five calls that try to leave the
  service or use another method reach nothing; another account neither sees nor uses it; removal
  ends it.
- `devagotchi-agenticff` `connections::tests`: the path and origin rules, each service's key
  placement, redaction, the catalog's own consistency.
- Not run: any real service (a Resend key is needed for X4's receipt).

X3, X4, X5, X7 (keys) and the screen, 2026-12-03, Windows 11, Postgres 18 (`postgres:18` in a
throwaway Docker container), worktree of branch `increment-337/connections-gateway`, Rust 1.99.1:
- `cargo test -p devagotchi-hub --lib -- --test-threads 4` with `DEVAGOTCHI_TEST_POSTGRES_URL`
  and `DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1`: 815 passed, 0 failed (the whole hub crate's unit
  and hosted tests, after the last change). Among them, against stand-ins:
  `connections::apps::tests::an_app_key_calls_only_the_connections_it_names` (a key reaches the
  connection it names and not another, a key that names none reaches none, no key, an unknown
  key and a browser session from another site or this one are refused, no CORS preflight is
  answered, no audit line holds the service's key or an API key);
  `connections::email::tests::email_send_sends_through_resend_and_refuses_without_it`;
  `connections::tests::screen::a_person_connects_a_service_on_the_screen_and_its_key_is_never_shown_again`;
  `connections::tests::agents::a_connection_is_called_through_the_hub_and_its_key_never_leaves_it`;
  `connections::vaultix::tests::a_connection_reads_its_secret_from_vaultix_at_each_call_and_keeps_none`
  and the reference and address unit tests; `connections::catalog::tests` (27 services);
  `identity::accounts::api_keys` (the connections limit, its storage and its corruption);
  `mcp::tests` (every tool's form, the audit scan, the tool-list budget with `email_send`).
- `cargo test -p devagotchi --test ai_lexicon`: 1 passed. `cargo run -p devagotchi-api-codegen
  -- --check`: the generated client is up to date. `cargo run -p devagotchi-bebop -- check`: no
  violations. `cargo fmt --all -- --check`: clean.
- `cargo clippy -p devagotchi-hub --tests -- -D warnings` stops on four `large_enum_variant`
  errors in `devagotchi-contracts`, which this branch does not touch, before the hub. Run without
  `-D warnings`, it reports none in code this branch wrote (it named one, `result_large_err` in
  `connections/http.rs`, which was fixed); `identity/web/keys.rs` keeps the one it had on
  `gate`, untouched here.
- In `apps/web/`: `npm run verify` (check, lint, test 212 passed, catalog check, build): passed.
- Not run: any real service, a real Resend key (X4's operator receipt), a real Vaultix (X5's),
  a real Lovable app; the e2e suite; CI.

## Delivery

Implementation: X1 and X2 done; X3, X4, X5 and the keys part of X7 built on a local branch
(increment 337), with the Svelte screen. Validation: local, stand-ins only (receipts above).
Push: not done (the operator pushes). PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: INCREMENT 337 NOT PUSHED; X4 AND X5 OPERATOR RECEIPTS, X6, X7B, X8 TO X10
NOT DONE**
