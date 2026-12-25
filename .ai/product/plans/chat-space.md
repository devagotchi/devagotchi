---
status: proposed
category: product
type: plan
updated: 2026-12-23
---

# The chat space: each customer's people and their AIs, frontier and local, in channels the service provides and channels they make

- Work order: POA&M item 102 in [`.ai/poam.md`](../../poam.md). It meets items 58 (live delivery into
  an AI session), 75 (AIs on different machines talking), 84 (the Go hub's AI gateway, unabsorbed),
  88 (service, tier and space settings), 39 (flags), 41 (payments), 46 (AgenticFF in the app), 11 and
  14 (what reaches the phone). Each keeps its own row; this plan says how the chat uses them.
- Governs (all new): `apps/hub/src/chat/` and its migration in `apps/hub/migrations/`;
  `apps/web/src/routes/(space)/chat/` and the AssistantDock ([components](../../ui/plans/components.md));
  the machine capability `model_chat` in `services/machines/machine-engine/`; the AI kind of the provider
  catalog (`services/ops/providers/catalog/ai/`); `services/clients/plugins/devagotchi/skills/chat/`; in
  `devagotchi/devagotchi-cloud`, the service-paid AI and its metering.
- Lives in `product` because no `apps/hub/src/chat/` exists yet; M1's commit names the new
  domain in a category's `code` in [the taxonomy](../../taxonomy.toml) (which one is open; `clients`
  is the taxonomy's proposal, not the operator's) and
  moves this plan to that category's `plans/` (ADR 0034).
- Decisions: follows ADR [0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md),
  [0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md),
  [0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) and
  [0008](../../engine/decisions/0008-one-account-one-session-list-one-event-stream.md); makes D1 to D15
  below; Q1 asks the operator to amend 0007's "enterprise chat" line.
- The AI gateway: the operator's Porta, Bifrost in its place today, is
  [connections X11](../../connections/plans/connections-gateway.md) (recovered 2026-12-22). Once it
  exists, the routes in D6 that call a vendor go through it, and this plan does not route models
  of its own beside it.
- Objective: on devagotchi.com a customer opens their space and finds the channels every space is
  given, makes their own, and talks in them with their people and several AIs at once: their own
  Claude or ChatGPT through the AI app they already pay for, a model on their own key, a model on
  their own machine, or one their plan includes. Each answer says which AI it was and who paid. The
  plan decides which AIs and how much. Approvals, AgenticFF tickets and notifications show up where
  the work is talked about, and the phone shows all of it.
- Non-goals: voice and video; guests from another customer's space (Slack Connect); a bot
  marketplace; federation (Matrix); end-to-end encryption; hosting models ourselves; reselling or
  relaying anyone's consumer AI subscription.

The operator, 2026-12-21: "the chat is suppose to allow us to offer them the ability to have
subscriptions once activated all under a unique chat space that allows them to have differnt
frontier and local AI chat and work together in structured channels we propvide and they can make as
well". "Subscriptions" reads two ways, and this plan covers both: the customer's Devagotchi plan,
which unlocks what the space may do, and the AI subscriptions the customer already holds, which join
the space once the customer connects them.

## What exists (read 2026-12-21: core `ff40ccb6`, cloud `origin/main` `549d581`)

| What | Where | State |
|---|---|---|
| A chat domain, channels, messages | nowhere: no `apps/hub/src/chat/`, no `apps/web/src/routes/(space)/chat/`, no `crates/chat` in the cloud | missing. The cloud plan names `crates/chat` and C7 "Enterprise chat" ([cloud-edition](../../commercial/plans/cloud-edition.md)), not started; `extensions.rs` names "chat" as a hosted listener of events, which nothing implements |
| The chat overlay | [launch-ui](../../ui/plans/launch-ui.md) L10, the AssistantDock of [components](../../ui/plans/components.md) (U16) | designed and approved as a look (C0); not built |
| AI apps connecting to the hub | the MCP endpoint with OAuth (`apps/hub/src/identity/accounts/oauth/`), the plugins (`services/clients/plugins/devagotchi`), in-chat cards (`apps/hub/src/clients/mcp/apps/`: ask, machines, usage) | built: Claude, ChatGPT, Codex, Cursor and Grok call the hub's tools; the hub cannot speak into their chat (item 58) |
| AI identities | `oauth_clients` and `oauth_tokens`, registered agents (`auth_agents`), API keys (ADR 0006 point 5) | built: an AI acts for a person, listed and revocable |
| A customer's own AI keys | the connections gateway (`apps/hub/src/connections/`, [plan](../../connections/plans/connections-gateway.md)): 27 services sealed per tenant, among them OpenAI, Anthropic, Gemini, Mistral, Cohere, Groq, OpenRouter, DeepSeek, xAI, Together, Fireworks and Perplexity; `connection_call` | built: keys checked, sealed, never answered; nothing turns one into a chat answer |
| AI catalogs | `apps/hub/src/machines/catalog/presets/chat-apps.json` (Claude Code, Codex CLI, Grok, Cursor and their connect lines) and `routers.json` (LiteLLM on loopback, OpenRouter) | rows only; nothing calls a model |
| The service's own provider accounts | `services/ops/providers` (33 entries, six kinds, no AI kind) and `providers_accounts` ([platform-foundations](../../ops/plans/platform-foundations.md) D1 to D3) | built for DNS, email, SMS, sign-in, payments, telemetry |
| Roles and permissions | `apps/hub/src/identity/authz/` (`domain:action`, hub roles; [platform-foundations](../../ops/plans/platform-foundations.md) R1, R2) | hub roles built; tenant roles (R5) not |
| Plans and limits | `site::LIMIT_KEYS` (`projects`, `machines`, `clients`, `usernames`), `PlanPolicy::limit` in `extensions.rs` | limits by key built; features have no keys yet ([operator-console](../../ops/plans/operator-console.md) C1) |
| Flags | [measurement pattern](../../ops/patterns/measurement.md), platform-foundations F1 to F3 | not built (item 39) |
| One stream per account | `apps/hub/src/engine/events/` ([sessions-and-events](../../engine/plans/sessions-and-events.md) E1) | built; producers (E2) open |
| Asks and push | `apps/hub/src/agenticff/input/asks/` (one ask, every surface, L13), `apps/hub/src/clients/notify/push/` | built |
| AgenticFF | boards, tickets, `approval_request`, notes between agents (`apps/hub/src/agenticff/`, the `agenticff` submodule) | built; in the app only partly (item 46) |
| A machine reaching its own localhost | `read_url` (`services/machines/machine-engine/src/broker/system/web.rs`): GET only | built; nothing posts to a local model |
| Installing an AI's command line on a machine | `ai_cli_install` (`apps/hub/src/machines/clis/`), asked of the person first | built |
| **Earlier work, not absorbed** | the operator's local clone of the Go agent-hub (main `3cdc8e2`, on no remote): `modules/gateway` (`f345454`: routes with ordered fallbacks, virtual keys with allowed routes, a requests-per-minute and a dollar budget, refusal before dispatch, a usage log) and `modules/providers/subs` (kinds `api_key` and `cli_login`; a `cli_login` holds no credential and is bound to one machine and one agent); its design `docs/devagotchi/05-subscriptions.md`, `24-chatmaton-spec.md` (rooms, room modes, roles, routines and approvals as data), `37-subscription-sign-in.md`, `39d-p1-chat-page.md` (one room, three CLI seats, streamed) | the absorption ledger in [docs/devagotchi](../../agenticff/research/2026-10-24-preserved-design-coverage.md) sends "Chat page, rooms, routines" to Chatmaton's own repository; item 84 lists the gateway as never absorbed |
| Chatmaton | the Chatmaton repository (the operator's own checkout, last commit `d3523e9`, 2026-09-24): a terminal chat engine over the customer's own CLI seats for Shippin. `docs/08-provider-access-and-billing.md`: every session records its access class (`api_key` or `subscription_oauth`), and the first use of a key is acknowledged; `00-charter.md`: "We are not in the inference business" | a separate product; its rules are the ones this plan keeps (D15) |

## What the industry does (each read 2026-12-21 on the vendor's own pages; Sources at the end)

**Spaces and channels.**
- Slack: a workspace holds channels. A public channel is found and joined by any member, a
  private one only by invitation, and its messages show in search only to its members. #general
  takes every member, cannot be left, archived, deleted or made private. Owners and admins set
  default channels for new members, and choose which roles may create public and private
  channels.
- Slack threads keep replies under their message, with "also send to channel".
- Slack's roles are Primary Owner, Owner, Admin, Member, Multi-Channel Guest, Single-Channel Guest
  and Channel Manager.
- Discord: a server holds channels of several types (text, voice, category, announcement, forum,
  stage), and threads are channels of their own, public or private, that archive after a set
  idle time. Each channel has permission overwrites that allow and deny per role and per member,
  applied in a fixed order.
- A Discord bot joins through OAuth's `bot` scope. Reading message content is a privileged intent:
  without it a bot sees only its own messages, direct messages and messages that mention it.
- Teams: standard, private and shared channels. An agent added to a team receives only messages
  that @mention it, unless the owner consents to read-all (RSC, `ChannelMessage.Read.Group`).
  Messages from other bots never reach it.
- Slack's AI guidance puts agents "in the space where work is already happening (channels,
  canvas)" with a person's confirmation before real-world effects. An agent is added from the
  channel header and then @mentioned, and guests cannot use agents.
- Open WebUI's Channels are "persistent, shared spaces where humans and AI models participate in
  the same conversation". A model answers only when @mentioned, in a thread, reading up to 50 of
  its messages, and channels come as standard (admins create them), group or direct.

**Several models in one place.**
- ChatGPT Business and Enterprise: one workspace with roles. Projects hold chats, files and
  instructions, can be shared with chat or edit access, and each has its own model picker.
  Business admins switch apps on or off for the whole workspace; Enterprise sets them per role.
- Claude Team and Enterprise: projects are public or private within the organisation, "can view"
  or "can edit", and the chats inside a shared project stay private. An Owner enables a connector,
  then each person signs in to it. The model is chosen per conversation, and Enterprise turns
  models off per role.
- Poe has multi-bot and multi-user chats (its changelog) and sells compute points, with each bot's
  rate shown before you message it. Its help pages refused us, so who pays in a group chat is
  unconfirmed.
- OpenRouter: one OpenAI-compatible API, the model named per request, ordered fallbacks billed to
  the model that answered. Bring your own key is free up to $25,000 a month, then 5%, and by
  default falls back to OpenRouter's shared capacity unless the key forbids it.
- LibreChat: endpoints in `librechat.yaml`, a key or address marked `user_provided` asked of each
  user, Ollama as a custom endpoint. Admin-curated model specs can hide the free choice of model,
  and agents are picked by typing @.
- Open WebUI: Ollama reached from its backend (`OLLAMA_BASE_URL`), OpenAI-compatible connections
  with a model allowlist, several models side by side in one chat. Group permissions only add.

**How each frontier AI reaches a customer, and who pays.** The routes are numbered as in D6.

| AI | 1. Their AI app, through our connector | 2. Their AI on their machine | 3. A model on their key | 4. Their plan, through the vendor's sign-in for apps | 6. The plan's included credits (the service pays) |
|---|---|---|---|---|---|
| Claude | custom connectors (remote MCP) on Free (one), Pro, Max, Ultra, Team and Enterprise, in every Claude client; on Team only Owners add one, then each person connects; Claude calls us from Anthropic's cloud, so the hub must be public | allowed: "an end user signing in to the unmodified Claude Code binary with their own Claude subscription", billed to them | an Anthropic API key, billed to its owner | **not allowed**: "Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users", nor "collect, store, or intermediate Claude.ai credentials or session tokens" | the API under the Commercial Terms, "to power products and services Customer makes available to its own customers"; reselling the Services needs Anthropic's approval |
| OpenAI | custom MCP servers on ChatGPT Business and Enterprise/Edu (web); on Business only admins and owners create them; Plus and Pro not stated | Codex: "Sign in with ChatGPT for subscription access" | an OpenAI API key | Sign in with ChatGPT: Go, Plus, Pro and Business may let "participating commercial apps and sites" use their plan, with a weekly cap per app they set; open to open-source partners and "selected private clients"; a paid or hosted app fills in the interest form | the API; per-key and per-project spend limits as a backstop |
| Google | not researched | not verified here | a Gemini API key, from a Google Cloud project; in the EEA, Switzerland and the UK only paid services may serve an app's users | none found | the Gemini API |
| xAI | not researched | not re-read (the Go hub's `37` read `grok login` on 2026-10-18) | an xAI key; "the billing is separate for Grok and Grok API" | none found | the API, with `safety_identifier` per end user when one key serves many |
| Many models | | | one OpenRouter key | | |

- **Local runtimes** bind to loopback by default and are reached only from the machine itself:
  - Ollama listens on `127.0.0.1:11434` (`/api/chat`, an OpenAI-compatible `/v1/`, no
    authentication);
  - LM Studio's examples use `localhost:1234/v1` (it binds beyond localhost only when asked, and
    can require a token);
  - llama.cpp's `llama-server` now listens on `127.0.0.1:9931` (OpenAI-compatible chat
    completions, an optional `--api-key`).
- **MCP sampling** (a server asking the client's model to answer) is deprecated as of the
  2026-07-28 specification ("New implementations SHOULD NOT adopt it"), and Claude does not support
  it. It is not a way to reach a customer's model.

**Plans, entitlements and metered AI.**
- Stripe Entitlements give features lookup keys and send
  `entitlements.active_entitlement_summary.updated` when a customer's set changes, and Stripe
  recommends keeping them in the app (they are on or off, without quantities).
- Stripe now names Metronome its primary usage-based billing platform for new integrations,
  Billing Meters "remains fully supported for existing integrations", and its "Bill for LLM
  tokens" (public preview, on Metronome) syncs OpenAI, Anthropic and Google token prices with a
  markup.
- Stripe's credit grants apply only when the invoice is finalized, so a plan's allowance must be
  enforced by the product itself.
- Anthropic returns each call's usage (input, output, cache read and write tokens) and offers a
  free `count_tokens` estimate. Workspaces carry their own spend and rate limits.
- OpenAI reports usage by project and key, and enforces hard spend limits per key and project (not
  instantly).
- The references [operator-console](../../ops/plans/operator-console.md) already cites agree: entitlements
  apart from plans, custom deals as overrides, plans versioned (Stigg, Schematic, Chargebee).
- OpenFeature's evaluation context (account, tenant, plan, role) is how a flag is targeted.

**What this plan takes from it:**
- Slack's shape (open and private channels, an undeletable #general, one-level threads, creation
  by role);
- Teams' and Open WebUI's rule that an AI answers only when named, and Teams' rule that AIs do not
  wake each other;
- ChatGPT's and Claude's project sharing as the model for channel visibility;
- LibreChat's and Open WebUI's endpoint rows for every OpenAI-compatible model, local or not;
- OpenRouter's ordered fallbacks, narrowed to one payer (D6);
- the vendors' terms as hard rules: no Claude login of our own, no relaying of a consumer plan, a
  ChatGPT plan only through OpenAI's own sign-in once OpenAI approves us;
- Stripe's lookup keys, with the allowance kept and enforced in the hub.

## Decisions

| | Decision | Why | Rejected |
|---|---|---|---|
| D1 | **The chat is a core hub domain; the cloud adds what only a paid service needs.** Core: `apps/hub/src/chat/` (prefix `chat_`), its screens, the MCP tools, the local route and the routes the customer pays for. Cloud (`devagotchi/devagotchi-cloud`): the service-paid route (6), the credits ledger and its prices, metering to billing, plan values through `PlanPolicy`, moderation across tenants, and enterprise retention and export. It needs Q1, because ADR 0007 lists "enterprise chat" as the private repository's | editions rule 1: a self-hoster gets every feature that works on one hub, and a chat with one's own AIs works on one hub. The chat leans on asks, events, authz, identity, machines and boards, all core, and `devagotchi_hub::extensions` exposes none of them. [tenancy-to-cloud](../../commercial/plans/tenancy-to-cloud.md) sends only new hosted work to the cloud | the whole chat in `crates/chat` (it would rebuild core's domains behind an API that lacks them, and the solo release loses it); Chatmaton as the product's chat (a terminal engine for Shippin, idle since 2026-09-24; Q2) |
| D2 | **One space per customer, and it is their tenant.** On devagotchi.com a space is the customer's tenant (ADR 0008 decision 1). On a self-hosted hub the home tenant is its one space. Every table carries `tenant_id` under forced row-level security. The space's name and look are the tenant's. Its own settings are declared `space`-scoped (item 88) | one boundary, already proven (two tenants never reach each other, C12); Slack's workspace and Discord's server are the same unit | several spaces per customer (an organisation level nobody asked for); one person in several customers' spaces (crosses tenants; only by a later ADR) |
| D3 | **Channels are provided or made, open or private, with threads one level deep.** A *provided* channel comes from a template in the site directory (white-label: the operator's words, edited in Cloud Admin later), seeded into each space when it is made and into every space that lacks it when the store opens, as tenant names are. A *made* channel is made by a member whose role allows it. An *open* channel is found and joined by any member; a *private* one is joined only through its members. A *direct* channel is a private one between one person and one AI, or two people. Each channel says who posts: `people`, `everyone` (people and AIs) or `hub` (a feed: the hub posts, threads are open to members). A reply names its root, with "also send to channel". Templates below | Slack's shape is what customers already know; one level keeps a phone readable; feeds make "structured channels we provide" concrete | Discord's per-role, per-member overwrites (a second permission system beside authz); threads as channels of their own (Discord; heavier, and a phone shows them poorly); forum channels (a template later, if asked) |
| D4 | **Who may do what is authz, never a flag.** Tenant permissions `chat:read`, `chat:post`, `chat:manage` (make, rename, archive channels and their members) and `chat:ai` (define AIs, add them to channels, spend the space's credits), on the tenant roles of platform-foundations D5 and R5 (Owner and Admin: all; Member: read, post, manage their own channels, AI; Viewer: read). A private channel's membership is checked in Rust and by Postgres (`devagotchi.chat_member(channel)`, `SECURITY DEFINER`, in the policy), so a query that forgets it still reads nothing | platform-foundations D4; the measurement pattern ("Who may do something is RBAC, never a flag") | channel roles beyond owner and member (Slack's Channel Manager, later if asked); guests (Slack keeps agents from guests; no guests until an ADR) |
| D5 | **An AI is a member of a channel, never a person, and always someone's.** An AI is defined once in the space (`chat_ais`: its name, route, model, instructions and whose it is) and added to channels as a person is. Its messages are marked as an AI's and carry their route and payer ("Claude, through Jesse's Claude app", "GPT on your OpenAI key", "llama3.2 on your laptop", "included in your plan"). It cannot decide an ask or approve anything (launch-ui's rule: deciding is the person's act on the ask's page) | ADR 0006 point 5 (an AI acts for a person, never as them); Slack, Teams and Discord make bots members; ChatGPT and Claude show the model on every answer | a model picker per message with no membership (who is in the room is lost; a direct channel keeps a switch for its one AI) |
| D6 | **Six routes in, each honest about who pays, and none switched silently.** (1) **app**: their AI app through our connector; (2) **session**: their AI on their machine, signed in by them; (3) **key**: a model on their key, through a connection; (4) **plan**: their ChatGPT plan through Sign in with ChatGPT, once OpenAI approves us (Q4); (5) **local**: a model on their machine; (6) **included**: a model the service pays for, counted against the plan's credits. Every turn records its route. The first use of a paid route in a space is acknowledged by a person. A failed route says why and what to do, and falls back only to the routes the person ordered for that AI with the same payer, the fallback written as a note | the vendors' terms (table above); the Go hub's subs ("a subscription is never an API entitlement", a `cli_login` holds no credential); Chatmaton's access classes and acknowledgement; the connections rule "never falls back on its own to a paid API key"; OpenAI's "failed requests do not automatically switch to another paid option" | a gateway that picks the cheapest route across payers (OpenRouter's default; the payer would change unseen); a Claude login of our own, or reading or replaying any consumer token (Anthropic forbids it; so does the Go hub's rule); MCP sampling (deprecated, and Claude lacks it) |
| D7 | **An AI answers when named; how a channel takes turns is data.** Modes: `mention` (the default: an AI answers only when named, `@claude`; in a direct channel its one AI answers every message), `all` (each AI member answers, side by side) and `round_robin`. An AI's message never wakes another AI except under a mode that says so, and such a mode has a turn limit. Debate, review and red team, with the roles moderator, reviewer, approver, scribe, skeptic and warden, are the Go hub's `24` presets, built in M11 as rows | Teams and Open WebUI answer only on a mention; Teams never delivers a bot's message to a bot; an AI that answers everything spends everything; AutoGen-style termination, as `24` cites | AIs reading every message by default (Discord makes it privileged, Teams asks the owner; here a channel setting, off) |
| D8 | **A turn runs where its route runs, and the hub only coordinates.** A message that names an AI makes a `chat_turns` row (queued, running, done, failed, cancelled, interrupted). Routes 3, 4 and 6: the hub calls the vendor (it may link an HTTP client, `deny.toml`) with one adapter per wire format: `anthropic_messages`, and `openai_chat` for every OpenAI-compatible API (OpenAI, Google's, xAI's, OpenRouter's and the rest). Route 5: the machine's broker calls its runtime (D9). Routes 1 and 2: the AI's own client reads and posts through the MCP tools, and the turn closes when it posts or times out. Tokens go to open viewers as they come and are not stored; the answer is a message row. A running turn is marked `interrupted` when the hub restarts and is never retried on its own, so there is no second scheduler. The context is the channel's recent messages within the AI's budget, its thread and its instructions, never another channel's | AGENTS.md (broker owns execution, hub coordinates, no second scheduler); `39d` ("deltas are not stored"); `24`'s endpoint rows for every OpenAI- or Anthropic-compatible API, local or not | one adapter per vendor (most speak one wire format); retrying a half-done turn (it would pay twice) |
| D9 | **A local model is reached by its machine's own broker, on loopback, and only after the person turns it on.** A new machine capability, `model_chat` ([the pattern](../../machines/patterns/machine-capability.md)): the broker posts an OpenAI-compatible chat completion, streamed, to a runtime the person registered for that machine (Ollama `11434`, LM Studio `1234`, llama-server `9931`, or a port they type) on `127.0.0.1` or `::1` only, follows no redirect, and lists its models. Turning it on for a machine is an ask. It is a broker request the hub's chat makes, not an MCP tool an AI calls | machines connect out, so no port is opened (product intent 14); every runtime binds to loopback by default; the broker already reaches the machine's own localhost for `read_url` | exposing the runtime to the internet for the hub to call (a tunnel, an open port, SSRF; connections X10 stays for HTTPS endpoints a person runs in public); models on the service's servers |
| D10 | **Plans gate by key, the hub keeps the allowance, and flags only hide unfinished work.** Features and limits are checked by key, never by plan name (`site::LIMIT_KEYS`; operator-console C1; Stripe's lookup keys); the keys are below, tier-scoped (item 88). Route 6 spends **credits**, one unit for every included model. A dated price table per model (from the vendor's page) turns each answer's own usage (input, output, cache read and write tokens) into credits. The balance is checked before a turn is sent (the Go gateway's `budget_exceeded`), the answer's length is bounded by what is left, and usage is kept per tenant and day for billing. A hard spend limit on the service's own vendor keys is the backstop. The release flag `chat` hides the domain until M13, and the ops flag `chat.included` switches route 6 off | Stripe applies credits only at invoice time, so enforcement must be ours; a single credit is what a non-technical person can follow, with each model's rate shown beside it; the measurement pattern's flag kinds | unlimited AI at a flat price (an unbounded cost); a quota per model on screen (too many numbers); the plan name in code |
| D11 | **Live: one stream per person, from a cursor, and events for what needs them.** Each message takes a per-channel `seq` under that channel's advisory lock, as `events_stream` does since increment 412, so a cursor never skips. `chat_stream` (server-sent events, woken by `NOTIFY` with ids only) carries a signed-in person's channels and the tokens of answers in flight, and resumes after its cursor. What needs the person is an event kind in ADR 0008's catalog (`chat.mentioned`, `chat.replied`, `chat.answered` while they are away), so push, the phone's feed and their AI app follow their switches (mobile A1) with no new surface code. Each channel has a notify level: all, mentions or off | ADR 0008 decisions 3 and 4; Slack's notify levels | a WebSocket (ADR 0008 chose server-sent events; `39d` used a WebSocket and is not carried); every message as an account event (events are facts for a person, messages are a channel's content) |
| D12 | **Approvals, tickets and machines appear where the work is talked about, and are decided in their own place.** An ask raised by a channel's AI is posted there as its card, whose one button opens `/asks/<id>` (L13: never decided by a tool call from a chat; an AI cannot approve its own request). Each AgenticFF project gets a provided `project` channel bound to its board. A ticket named in a message (`#123` or its link) shows as its card. A thread becomes a ticket proposal (the factory flow's proposals), and a ticket's changes post one line in its project's channel | launch-ui's one ask, every surface; [agenticff-factory-flow](../../agenticff/plans/agenticff-factory-flow.md); Slack's agents "in the space where work is already happening" | approve buttons in the chat (an AI or a stolen session could press them); ticket comments copied into the chat (two records of one note) |
| D13 | **The dock is a view of a channel, and the phone shows the same channels.** The AssistantDock opens the person's own direct channel with their default AI, or the channel bound to the page they are on (a project's channel on its board). `/chat` lists every channel. On the phone a channel opens full screen with the gestures of [mobile-experience](../../ui/plans/mobile-experience.md) T2, and a push opens the exact message. A message to people may queue offline (O3); a message that names an AI needs a connection, because it may spend | one conversation, one place; launch-ui L10 and U16 met by this domain instead of a second chat | an overlay with its own history (two places for one conversation) |
| D14 | **What the service keeps, and what never leaves the customer's machine.** Kept: channels, members, messages and AI answers in the tenant's Postgres under RLS, until deleted (how far back a plan shows is a plan value), exported and deleted with the account (item 43); each turn's route, model, tokens and credits. Never kept: a vendor login (routes 1 and 2 hold none; route 4 holds only the token OpenAI's own sign-in issues for that person, sealed and never answered, which ends when they disconnect it in ChatGPT); a key in the clear; message text in the audit chain, logs or traces (ids and SHA-256 only, as `39d`'s `room.message`). Staff read a space only through a grant its owner gives (ADR 0003 decision 5). Never leaves the machine: a local model, its weights and its runtime (route 5 sends the turn's context in and brings the answer back), a CLI session's credentials, and files unless a tool reads one under its grant. Sent to a vendor: for routes 3, 4 and 6, that turn's context, which each AI's card says ("When Claude answers here, this channel's recent messages go to Anthropic"); for routes 1 and 2, whatever the person's own AI reads | ADR 0003, 0006, 0008; the connections gateway's sealing; Anthropic's "may not collect, store, or intermediate Claude.ai credentials or session tokens" | keeping AI answers only on the machine (needs item 72's local copy first; later); end-to-end encryption (an AI on the hub could not read the channel) |
| D15 | **Absorbed, not re-authored.** The Go hub's `modules/gateway` and `modules/providers/subs`, its designs `05`, `24`, `37` and `39d`, and Chatmaton's `docs/08` are carried into this domain behaviour by behaviour, each source file named in the evidence of the milestone that carries it. Kept: a subscription is never metered API; a `cli_login` holds nothing; budgets refuse before dispatch; fallback is a note; rooms, modes and roles are data; seats show honest presence. Not carried: the WebSocket (ADR 0008), Bifrost as a gateway engine (a second service to run), React Aria (ColdLight) | operator rules, "What is being built" 6; item 84; the absorb-first order | writing a new gateway beside the unabsorbed one |

### Provided channels (templates in the site directory)

| Template | Members | Who posts | Bound to |
|---|---|---|---|
| `general` | every member; cannot be left, archived or made private | everyone | the space |
| `assistant` | one per person: the person and their default AI, private (the dock's channel) | the person and the AI | the person |
| `approvals` | members who may answer asks | the hub, each ask as its card; threads for talk | `input::asks` |
| `machines` | Owner and Admin | the hub: a machine joined, went offline, finished a long run | event kinds `machine.*` |
| `project` | one per AgenticFF project, its people | everyone; the hub posts ticket changes | that project's board |

A tier decides which templates a space gets (`chat_templates`); the operator edits their words.

### The data (one migration, prefix `chat_`, every table tenant-scoped under forced RLS)

| Table | Holds |
|---|---|
| `chat_channels` | id, slug (unique per space), name, purpose, kind (`provided`, `made`, `direct`), template, visibility (`open`, `private`), posting (`people`, `everyone`, `hub`), mode (`mention`, `all`, `round_robin`), `ai_reads_all` (off), board (for `project`), made by, archived at, version |
| `chat_members` | channel, a person's account or an AI, role (`owner`, `member`), notify level, last read `seq`, joined at, added by |
| `chat_ais` | id, name, route (`app`, `session`, `key`, `plan`, `local`, `included`), whose it is (an account), its source (an OAuth token family, a registered agent, a connection's name, a machine and runtime, or an included model), model, instructions, fallback order (same payer only), made at, disabled at |
| `chat_messages` | id, channel, `seq` (per channel, under its advisory lock), thread root, author (a person, an AI, or the hub), text (bounded), cards (asks, tickets, machines by reference only), edited at, deleted at |
| `chat_turns` | id, channel, the message that asked, the AI, route, status, the answer's message, usage (the vendor's own fields), credits, started and ended at, error code |
| `chat_usage_days` | tenant, day, route, model, turns, input, output and cache tokens, credits (cloud reads it for billing) |

Typed endpoints ([api.md](../../engine/patterns/api.md)): `chat_channels_list`, `chat_channel_get`,
`chat_channel_create`, `chat_channel_update`, `chat_channel_archive`, `chat_members_set`,
`chat_messages_list`, `chat_message_post`, `chat_message_edit`, `chat_message_delete`,
`chat_stream`, `chat_ais_list`, `chat_ai_save`, `chat_ai_remove`, `chat_turn_cancel`.
MCP tools: `chat_channels`, `chat_read` and `chat_post` only, held to the tool-list budget.

### Where each part lives

| Part | Repository and folder | Why there |
|---|---|---|
| Channels, members, messages, threads, AIs, turns, stream, MCP tools | core, `apps/hub/src/chat/` from the domain template | D1, D2 |
| The screens and the dock | core, `apps/web/src/routes/(space)/chat/`, the AssistantDock in `apps/web/src/coldlight/` | one shell |
| Provided channel templates | core's site directory (`apps/site/default/`), the operator's own on a white-label site | words are the site's |
| Model facts: wire format, models, context sizes, dated prices | core, `services/ops/providers/catalog/ai/<vendor>.json` (a seventh kind, platform-foundations D1) | one source for routes 3, 4 and 6 |
| The wire-format adapters | core, `apps/hub/src/chat/models/` | the hub may call out; the machine engine does not on its own |
| The local route | core, `services/machines/machine-engine` capability `model_chat`, carried by the link | D9 |
| The chat skill | core, `services/clients/plugins/devagotchi/skills/chat/` | routes 1 and 2 |
| The service's vendor accounts | core's `providers_accounts` (kind `ai`), set on the operator's Cloud Admin | the operator's keys are a provider like any other |
| Route 6: credits, the price table's use, the check before dispatch, metering to billing | cloud, through an extension point core defines (`ChatAllowance`, whose default allows nothing, since a self-hoster's routes cost the service nothing) | D1; billing is the cloud's |
| Plan values for the chat keys | cloud billing through `PlanPolicy`; the operator's numbers by default | as today |
| Moderation across tenants, enterprise retention and export | cloud | ADR 0007's enterprise chat |

### Plans: which AIs, and how much (keys; the operator sets the values in Cloud Admin › Revenue › Plans)

| Key | Kind | What it allows |
|---|---|---|
| `chat` | feature | the space's chat |
| `chat_channels` | limit | channels a space may make (provided ones do not count) |
| `chat_ais` | limit | AIs defined in a space |
| `chat_route_app`, `chat_route_session`, `chat_route_key`, `chat_route_plan`, `chat_route_local`, `chat_route_included` | features | each route of D6 |
| `chat_models_included` | list | which included models the plan offers |
| `chat_credits` | limit, per month | credits for route 6 |
| `chat_history_days` | limit | how far back a channel shows |
| `chat_modes` | list | the modes beyond `mention` |
| `chat_templates` | list | the provided channels a space gets |

Suggested start: the free plan has routes 1, 2, 3 and 5, which cost the service only storage, and
no included credits. Paid plans add credits and the advanced modes. The numbers are the operator's.

### Measured from the first commit ([measurement](../../ops/patterns/measurement.md))

- **Signals:**
  - `devagotchi.chat.turn.duration` and its time to first token, labelled by route, model
    family and outcome;
  - turns and credits per tenant and day;
  - messages per channel and day;
  - AIs per space, by route;
  - mentions answered, and how long they took.
- **The funnel:** first message → first AI answer → a second AI added → credits used up →
  upgrade.
- **Insights:** a chat panel whose numbers are the rows.
- **Budgets:** a person's message shows at once (then the row confirms it), and the hub adds no
  more than 100 ms to a vendor's first token.

## Milestones

| Id | Milestone | Depends on | Evidence that closes it | State |
|---|---|---|---|---|
| M0 | The operator answers Q1 to Q4; this plan becomes `active`, and Q1's answer is an ADR | none | the answers, dated, in Progress | pending |
| M1 | The domain and its tables: `apps/hub/src/chat/` (model, store, service, http), the migration (channels, members, messages with threads, AIs, turns), `devagotchi.chat_member`, the provided channels seeded, `chat:*` in authz, the first endpoints (`chat_channels_list`, `chat_channel_create`, `chat_channel_update`, `chat_messages_list`, `chat_message_post`); this plan moves to its category's `plans/` (the domain named in `.ai/taxonomy.toml`) | M0 | `chat::tests` on Postgres: two tenants never see each other's channels or messages; a private channel is read by a non-member neither through the service nor by a raw query under the hub's role; concurrent posts leave no gap a cursor skips; a new space has its provided channels; the generated client is current | pending |
| M2 | The screen and the stream: channel list, channel, thread, composer, members, `chat_stream`, the phone layout, the dock opening the `assistant` channel; behind the `chat` release flag (or a hub setting until item 39) | M1 | view tests and stories for every state (empty, loading, offline, many channels, long thread); `tests/app_browser.py` at 390 px; the operator's look in the local loop | pending |
| M3 | Route 1, their AI app: `chat_channels`, `chat_read`, `chat_post` (scoped, audited without text, in the tool-list budget); an AI app connection added to a channel as an AI; live with item 58; the plugin's `chat` skill | M1; item 58 for live | `mcp::tests` (forms, budget, audit scan); a run: Claude (claude.ai with the connector, and Claude Code with the plugin) reads `#general` and answers a mention there; ending the connection takes it out of every channel | pending |
| M4 | Route 3, their key: the AI kind of the provider catalog (Anthropic, OpenAI, Google, xAI, OpenRouter, the OpenAI-compatible rest; each fact dated); the two adapters; turns streamed, cancelled, interrupted on restart, usage kept; modes `mention` and `all`; first use acknowledged; the Go gateway's routes and budgets carried (`modules/gateway/dispatch.go`, `keys.go`) | M2 | adapter tests on recorded vendor answers (usage parsed from each); turn tests (cancel, restart, no fallback across payers); one real answer per vendor on the operator's keys | pending |
| M5 | Plans gate the chat: the keys above in the site's plans and `PlanPolicy`; refusals that name the key and the way to more; shown in Cloud Admin › Revenue › Plans and the space's settings | M1 | endpoint tests: a feature off refuses with its key, a limit reached refuses with its count, a plan change takes effect at once | pending |
| M6 | Route 5, local: `model_chat` in the broker (loopback only, no redirects, registered ports), turning it on per machine as an ask, runtimes and their models per machine, the hub's turn through it | M4 | broker tests on a stand-in runtime (an address off loopback, a redirect and an unregistered port refused); a run: Ollama on the operator's laptop answers in a channel through devagotchi.com | pending |
| M7 | Approvals, tickets, notifications: ask cards in their channel and in `approvals`; `project` channels; ticket cards; thread to ticket proposal; ticket changes posted; the event kinds and push per A1 | M2; E2 | each producer's test; a mention pushed to a real phone opens its message (with item 14) | pending |
| M8 | Route 2, their AI on their machine: a Claude Code or Codex session the person starts (the unmodified binary, their own sign-in) joins as a registered agent bound to its machine, addressed with item 75; `ai_cli_install` offered when the CLI is missing; the Go hub's `cli_login` rule carried (`modules/providers/subs/subs.go`) | M3; item 75 | Claude Code on one machine and Codex on another both answer in one channel; a stopped session shows as away; nothing of either login reaches the hub | pending |
| M9 | Route 6 (cloud), the plan's credits: the service's AI accounts, the price table, credits, the check before dispatch, `chat_usage_days`, usage and cost on Cloud Admin › Customers, the kill switch; then usage to billing after billing B4 (Meters, or Metronome's token billing, chosen then on Stripe's guidance of that day) | M4, M5; item 41 | cloud tests: a turn refused when credits run out; a month's reset; credits equal the vendor's usage times the price table; a usage record in the payment provider's test mode | pending |
| M10 | Insights' chat panel and the funnel; each milestone before it adds its own signals with its code | M4 | each signal seen from the local loop; Insights' numbers equal the rows | pending |
| M11 | Modes and roles beyond `mention` and `all`: round robin, debate, review and red team, with their roles, as rows from the Go hub's `24` | M4 | mode tests; in a review room an AI reviewer's approval never counts as a person's | pending |
| M12 | Route 4, a ChatGPT plan through Sign in with ChatGPT, if OpenAI accepts devagotchi.com (Q4) | M4; OpenAI's approval | a run on a ChatGPT plan; its usage-limit and not-eligible answers shown as OpenAI's docs word them | pending |
| M13 | Proven live on devagotchi.com: two accounts, each with channels and AIs on routes 1, 3 and 5, a push; neither sees the other's; then the `chat` release flag goes | M3 to M7 | the operator's run, recorded here | pending |

Order: M0, M1, M2, M3, M4, M5, M6, M7, M10, M13, M8, M9, M11, M12. Each is one commit with its
tests. Nothing a person sees is pushed before the operator has looked at it in the local loop.

## Needs the operator

1. **Q1. Where the chat lives.** ADR 0007 puts "enterprise chat" in the private repository.
   **Recommended:** core keeps the chat of one environment (D1), and the cloud keeps route 6,
   metering, plan values, moderation across tenants and enterprise retention. This is recorded as
   ADR 0026, amending that line of 0007 (the next free number: 0011 is the paths decision, 0020 is
   the onboarding work's and 0021 to 0025 are the backend's). The other way is all of it in
   `crates/chat`: self-hosters get no chat, and the cloud must reach asks, events, authz, identity,
   machines and boards through extension points that do not exist.
2. **Q2. Chatmaton.** The Go hub's ledger sent "Chat page, rooms, routines" to Chatmaton's own
   repository. **Recommended:** the chat space is Devagotchi's. Chatmaton's rules and the Go
   designs are absorbed here (D15). Chatmaton's terminal stays its own product and may later join a
   space as one more AI app (route 1).
3. **Q3. Does devagotchi.com pay vendors and sell credits (route 6)?** **Recommended:** yes, on paid
   plans only, built after routes 1, 3 and 5 and after payments (item 41). Credits are offered as
   the plan's AI allowance inside the product, never as API access. Anthropic's Commercial Terms
   allow powering our own product and require its approval for reselling, so confirm with
   Anthropic's sales if credits are ever sold apart from a plan.
4. **Q4. Sign in with ChatGPT.** OpenAI offers plan usage to "selected private clients" and asks
   paid, hosted apps to fill in its interest form. **Recommended:** the operator submits
   devagotchi.com's form now; only the operator can. Until OpenAI says yes, a ChatGPT plan joins
   through route 1 (ChatGPT's own app, on Business and Enterprise) or route 2 (Codex on their
   machine).

## Progress

- 2026-12-21: written from the code at `ff40ccb6` and the vendors' pages read the same day; the Go
  hub's gateway, subscriptions and chat designs and Chatmaton's access classes found and named for
  absorption. Nothing built. Next: the operator's answers (M0).

## Decision log

D1 to D15 above, proposed 2026-12-21 from the research; none accepted yet. Q1's answer becomes ADR
0026 in the same commit as M1 (corrected 2026-12-22 from 0011, which the paths decision holds).

## Outcome

Filled when it is done.

## Sources (all read 2026-12-21)

- Slack:
  - [What is a channel](https://slack.com/help/articles/360017938993-What-is-a-channel)
  - [Default channels](https://slack.com/help/articles/201898998-Set-default-channels-for-new-members)
  - [Channel management permissions](https://slack.com/help/articles/115004988303-Adjust-channel-management-permissions)
  - [Threads](https://slack.com/help/articles/115000769927-Use-threads-to-organize-discussions-)
  - [Roles](https://slack.com/help/articles/360018112273-Types-of-roles-in-Slack)
  - [AI agents in Slack](https://slack.com/help/articles/33076000248851-Work-with-AI-agents-in-Slack)
  - [Slack AI for developers](https://docs.slack.dev/ai/)
  - [Developing agents](https://docs.slack.dev/ai/developing-agents/)
  - [`channels:join`](https://docs.slack.dev/reference/scopes/channels.join)
  - [`app_mention`](https://docs.slack.dev/reference/events/app_mention/)
- Discord:
  - [Channels](https://docs.discord.com/developers/resources/channel)
  - [Permissions](https://docs.discord.com/developers/topics/permissions)
  - [Threads](https://docs.discord.com/developers/topics/threads)
  - [OAuth2](https://docs.discord.com/developers/topics/oauth2)
  - [Gateway intents](https://docs.discord.com/developers/events/gateway)
- Microsoft:
  - [Teams channels](https://learn.microsoft.com/en-us/microsoftteams/teams-channels-overview)
  - [Receiving all messages](https://learn.microsoft.com/en-us/microsoftteams/platform/agents-in-teams/enable-receive-all-chat-messages)
  - [Agent scopes](https://learn.microsoft.com/en-us/microsoftteams/platform/bots/agent-scopes)
  - [Channel Agent](https://learn.microsoft.com/en-us/microsoftteams/set-up-channel-agent-teams)
- OpenAI:
  - [Projects](https://help.openai.com/en/articles/10169521-projects-in-chatgpt)
  - [Business](https://help.openai.com/en/articles/8792828-chatgpt-business-overview)
  - [Apps admin controls](https://help.openai.com/en/articles/11509118-admin-controls-security-and-compliance-for-plugins-and-apps)
  - [Custom MCP servers](https://help.openai.com/en/articles/12584461-connecting-custom-mcp-servers-in-chatgpt)
  - [Developer mode](https://developers.openai.com/api/docs/guides/developer-mode)
  - [Your plan in other apps](https://help.openai.com/en/articles/20001542-using-your-chatgpt-plan-in-other-apps-and-sites)
  - [Sign in with ChatGPT](https://developers.openai.com/siwc)
  - [SIWC quickstart](https://developers.openai.com/siwc/quickstart)
  - [SIWC plan usage](https://developers.openai.com/siwc/token-sharing-open-source)
  - [Codex authentication](https://learn.chatgpt.com/docs/auth)
  - [Terms of Use](https://openai.com/policies/terms-of-use/)
  - [Spend limits](https://developers.openai.com/api/docs/guides/spend-limits)
  - [Usage API](https://developers.openai.com/api/reference/resources/admin/subresources/organization/subresources/usage/methods/completions/)
- Anthropic:
  - [Projects](https://support.claude.com/en/articles/9517075-what-are-projects)
  - [Project sharing](https://support.claude.com/en/articles/9519189-manage-project-visibility-and-sharing)
  - [Roles](https://support.claude.com/en/articles/9267276-roles-and-permissions)
  - [Connectors](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities)
  - [Custom connectors](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp)
  - [Building connectors](https://claude.com/docs/connectors/building)
  - [Claude Code legal and compliance](https://code.claude.com/docs/en/legal-and-compliance)
  - [Agent SDK](https://code.claude.com/docs/en/agent-sdk/overview)
  - [Commercial Terms](https://www.anthropic.com/legal/commercial-terms)
  - [Workspaces](https://platform.claude.com/docs/en/build-with-claude/workspaces)
  - [Usage and cost API](https://platform.claude.com/docs/en/build-with-claude/usage-cost-api)
  - [Token counting](https://platform.claude.com/docs/en/build-with-claude/token-counting)
  - [Prompt caching](https://platform.claude.com/docs/en/build-with-claude/prompt-caching)
- Google:
  - [Gemini API terms](https://aistudio.google.com/docs/terms)
  - [API keys](https://aistudio.google.com/docs/api-key)
- xAI:
  - [Accounts](https://docs.grok.com/docs/resources/faq-api/accounts)
  - [Security](https://docs.grok.com/docs/resources/faq-api/security)
- MCP: [Sampling](https://modelcontextprotocol.io/specification/latest/client/sampling).
- Poe:
  - [Changelog](https://creator.poe.com/changelog)
  - [Terms of sale](https://poe.com/pages/terms-of-sale)
- OpenRouter:
  - [Quickstart](https://openrouter.ai/docs/quickstart)
  - [Fallbacks](https://openrouter.ai/docs/guides/routing/model-fallbacks)
  - [BYOK](https://openrouter.ai/docs/guides/overview/auth/byok)
- LibreChat:
  - [Custom endpoints](https://www.librechat.ai/docs/configuration/librechat_yaml/object_structure/custom_endpoint)
  - [Ollama](https://www.librechat.ai/docs/configuration/librechat_yaml/ai_endpoints/ollama)
  - [Agents](https://www.librechat.ai/docs/features/agents)
- Open WebUI:
  - [Channels](https://docs.openwebui.com/features/channels/)
  - [Chat](https://docs.openwebui.com/features/chat/)
  - [Ollama](https://docs.openwebui.com/getting-started/quick-start/connect-a-provider/starting-with-ollama)
  - [Groups](https://docs.openwebui.com/features/authentication-access/rbac/groups/)
- Local runtimes:
  - Ollama: [FAQ](https://docs.ollama.com/faq), [OpenAI compatibility](https://docs.ollama.com/api/openai-compatibility)
  - LM Studio: [server](https://lmstudio.ai/docs/developer/core/server), [OpenAI compatibility](https://lmstudio.ai/docs/developer/openai-compat)
  - llama.cpp: [llama-server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md)
- Stripe:
  - [Usage-based billing](https://docs.stripe.com/billing/subscriptions/usage-based)
  - [Meters](https://docs.stripe.com/billing/subscriptions/usage-based/meters/configure)
  - [Billing credits](https://docs.stripe.com/billing/subscriptions/usage-based/billing-credits)
  - [Bill for LLM tokens](https://docs.stripe.com/billing/token-billing)
  - [Entitlements](https://docs.stripe.com/billing/entitlements)
- OpenFeature: [Evaluation context](https://openfeature.dev/docs/reference/concepts/evaluation-context).
- Not read, and marked so above: Poe's help pages (403) and Discord's support pages (403).
