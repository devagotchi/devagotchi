---
status: proposed
categories: [identity]
decides: Nomen is the suite's one identity, and every app keeps its own sign-in in three postures, with identities for AIs.
---

# ADR 0006: One Shippin ID for every app, and every app its own sign-in

Status: proposed, awaiting the operator's acceptance. Date: 2026-12-07. Supersedes decision 4
("one central sign-in") of the [cloud edition plan](../../commercial/plans/cloud-edition.md) and
its task C14. Keeps D25 ([product plan §14](../../product/archive/product-and-platform-plan.md)) and the
[free edition](../../product/archive/free-edition.md)'s D1 and D1a. Its tasks are in
[the identity plan](../plans/identity.md).

## Authority and scope

The operator ruled on 2026-12-07 (his words, capitals lowered):

- "a login system that a senior dev would build that allows them to have individual apps with
  login and or collapse it under shippin.ai";
- "I want devagotchi to be devagotchi by itself as every github app out there";
- "take Adobe. It has After Effects, Photoshop, 10+ applications, but Adobe login exists and is
  available to enable for each. They each can be logged into individually and yet can only have
  some enabled and some not, yet you access via IdP all of them";
- "ensure that postgres is properly being used and configured and this is being built with
  proper internal UI for optimizing and debugging as this must be modern reliable; include
  identity management for AI".

Earlier rulings this keeps:

- D25 (2026-10-27): every hub has its own accounts and works with nothing else deployed;
  "Sign in with Shippin" (Nomen) is an extra way into the same account.
- Free edition D1a (2026-11-15): nothing about Shippin is hardcoded, and the owner turns it off.
- Nomen's requirements of record, §4 (2026-11-14): one sign-up makes one Shippin account, and
  every other app is entitled but dormant, provisioned only when the person activates it.

Scope: how people and AI sign in to every app of the suite (Devagotchi, Vaultix, WardenClyffe,
Clyffy, ShippinTECH and the rest). Devagotchi is the first app built to it. How Nomen works
inside is Nomen's (`nomen-v1`).

## Decision

1. **One identity: the Shippin ID, issued by Nomen.** Nomen is the suite's only identity
   provider. Every app is an OpenID Connect client of it, so one sign-in at Nomen reaches every
   app the person has, as one Adobe ID reaches every Adobe app. No app becomes an identity
   provider for the others. The hub-built central sign-in of cloud task C14 is dropped.

2. **Every app has its own sign-in and works alone.** One identity module per app (in
   Devagotchi, the `identity` domain), set per installation to one of three postures:

   | Posture | Where | How people sign in | Whose accounts | Today |
   |---|---|---|---|---|
   | **Standalone** | Self-hosted from GitHub (the default) | The app's own: password, passkey, email link, and Google, GitHub or any OpenID Connect provider the owner adds | The app's own, in its Postgres | built: `auth.mode hub` (D25) |
   | **Joined** | A self-hosted app whose owner turns on Shippin | The same, plus "Continue with Shippin", which links a Shippin ID to the app's account | The app's own, each linkable to a Shippin ID | partly built: D1, D1a. Joining with nothing registered waits on Nomen (S0) |
   | **Shippin-managed** | Apps Shippin hosts, devagotchi.com first | "Continue with Shippin" only, with an "Activate" step (point 3) | The app's own, one per Shippin ID, made at its first sign-in | partly built: linking exists; the Shippin-only switch and activation do not |

   The posture is a setting on the app's own sign-in page (`/admin` → Sign-in), not a code
   fork. In the managed posture the owner keeps one passkey of their own to get in when Nomen
   cannot be reached. This is how self-hosted apps on GitHub do it (local accounts, plus an
   OpenID Connect provider, plus a "that provider only" switch).

3. **Activation decides which apps a Shippin ID has**, as an Adobe plan decides which apps you
   get. Nomen states the person's activated apps in the ID token and in `userinfo`. The claim
   name is Nomen's to settle; `shippin_apps`, a list of app ids, is proposed. In the managed
   posture, an app lets a Shippin ID in only when its own id is in that list. Otherwise it
   shows "Activate Devagotchi": one button to Shippin's activation page, then back, signed in.
   Activation is what provisions the app (§4: never deploy an app nobody activated).
   Standalone and joined installations do not check activation: they are the owner's own.

4. **Each app authorizes its own API, AI clients included.** The app stays the authorization
   server for its own MCP and API (Devagotchi's `/oauth/*`, built). A person consenting for an
   AI client signs in the way the posture allows, so in the managed posture that is their
   Shippin ID. The tokens are the app's own, so an app keeps working through a Nomen outage for
   everyone already signed in (D25; `identity/nomen` keeps confirmed sessions for up to 12
   hours). Tokens Nomen issues are still accepted where another Shippin app calls in
   (`trusted_issuers`, `auth.mode nomen`). One app calling another for a person uses token
   exchange (RFC 8693), later.

5. **AI identities are identities.** In every posture, an AI acts for a person, never as them,
   and can be listed, limited and revoked:

   | Kind | What it is | In Devagotchi |
   |---|---|---|
   | AI app connection | Claude, ChatGPT, Cursor and the like, connected by a person over OAuth | `oauth_clients`, `oauth_tokens` (one refresh family each), the consent page |
   | Registered agent | A named nonhuman with a responsible person, kind, role, policy and a bound credential | `auth_agents`, `auth_agent_oauth_bindings`, `/app/agents` |
   | API key | A scoped secret, optionally bound to a registered agent | `auth_api_keys` (`agent_id`), `/app/keys` |
   | Machine | One Ed25519 key per machine, bound once | the machine registry (`machines/`) |

   Every call is recorded with the person, the agent or AI app, and the machine: on whose
   behalf it ran. An AI stops when its person is disabled, and a person can end every AI
   access they gave in one action. In the managed posture the same person's AI access across
   apps is shown in the Shippin panel (Nomen's agent apps, with `act` chains: Nomen's side).

6. **Postgres holds every identity row, configured for production.**
   - Tables carry their domain's prefix: `auth_*` (accounts, linked identities, passkeys,
     sessions, links, email links, agents, API keys, Nomen sign-ins, web sessions), `oauth_*`
     (clients, codes, devices, tokens) and `tenancy_*`, in the schema `devagotchi`, migrated in
     the hub's one ordered history. Built.
   - Row-level security is forced on every tenant's table. The hub runs as a role held to it
     (`devagotchi_hub`), and migrations run as a role with BYPASSRLS. A tenant is found only
     through `SECURITY DEFINER` lookups (`devagotchi.tenant_of`, `host_tenant`). Built
     (migration 0007, `platform/store`).
   - Secrets are never stored in the clear: session ids, tokens, codes and one-time links are
     kept as SHA-256 only, and provider secrets are sealed. Built.
   - To add: the pool's size and its acquire, statement and idle-in-transaction timeouts set
     from the config. Today the pool is a fixed `max_connections(16)` with no timeouts
     (`platform/store/src/opening.rs:77`). Also to add: one sweep of expired sessions, codes and
     links that reports what it removed, and a test that the hot lookups (a session, a token, a
     linked identity) use their indexes.
   - Development uses the same Postgres as production (the Docker container, as now).

7. **An identity console for operating and debugging.** The hub's own pages under `/admin` →
   Identity, for the owner (and, on a hosted hub, the operator), extending `/admin`,
   `/admin/audit` and `/admin/users` rather than repeating them:
   - **Sign-in methods:** each provider's state (configured, discovery reachable, last success,
     last error), and Nomen's reachability with its outage state.
   - **Activity:** sign-ins and failures by method over time, lockouts and rate limits, from
     the audit chain.
   - **People and AI:** accounts, linked Shippin IDs, sessions, AI connections, registered
     agents and API keys, each searchable, each with its last use, each revocable.
   - **A sign-in trace:** the steps of one sign-in attempt (redirect, callback, each check with
     its reason code), with tokens and secrets removed, kept for a day. It answers "why can't
     this person sign in".
   - **Store health:** the pool in use, the slowest identity queries (from
     `pg_stat_statements` where Postgres has it), and the size of `auth_*` and `oauth_*`.

   Every word comes from the site, and no secret is ever drawn.

8. **Every app follows this pattern.** Devagotchi's `identity` domain is the reference, and
   [the identity pattern](../patterns/identity-and-config.md) gains the postures,
   activation and AI identities. Vaultix, WardenClyffe and Clyffy build the same three postures
   against the same Nomen contract. The apps share a contract, not code, since they are written
   in different languages. A shared crate comes only when a second Rust app needs one.

## Direction (operator, 2026-12-07)

"The enterprise version is supposed to evolve to become the true devagotchi that makes this the
ideal central hub for all of your projects whether you start with Lovable, or Replit, or your
subscription; eventually secrets, IdP, notes all become easy to connect and integrate so you
can have your development and secrets all properly sourced centrally."

Each part of that hub has its home:

- one identity: Nomen, by this ADR;
- secrets: Vaultix;
- notes and boards: AgenticFF;
- outside services: the connections gateway (#336).

The managed posture is how each of a person's apps joins it.

## Options considered

| Option | Verdict |
|---|---|
| Each app with its own accounts and no shared identity | Fails "you access via IdP all of them" |
| Shippin ID required by every app, with no sign-in of its own (Adobe exactly) | Fails "devagotchi by itself as every github app" and D25 |
| The hub as the central sign-in for other domains (cloud C14, started 2026-12-07, never merged) | A second identity provider beside Nomen. Dropped |
| **Nomen as the one identity provider; every app its own sign-in in three postures; activation from Nomen** | **Chosen.** Adobe's model, with self-hosting as self-hosted GitHub apps do it |
| Nomen's tokens for every app's API | Not now: every app would stop when Nomen does, and one token would open every app. App-to-app calls use token exchange later |

## Dry run against the code (2026-12-07, main `97200a14`)

Each posture, walked through today's code:

| Step | Where | Result |
|---|---|---|
| **Standalone:** owner made on the host, sign-in with a password or passkey | `devagotchi hub owner`; `identity/web/passkeys.rs`, `identity/web/sign_in.rs`; `auth.mode hub` (`config/auth.rs`) | holds |
| Google or any OpenID Connect provider the owner adds | `config/providers.rs`, `identity/web/providers.rs` (`start`, `callback`) | holds |
| An AI client connects with no registration | the hub's `/oauth/register` exists; Client ID Metadata Documents, in D25's design, are not in the hub's OAuth server | **gap** (task I5) |
| **Joined:** owner saves the Shippin issuer and switch | `/admin` → Sign-in (`identity/accounts/sign_in_settings.rs`, `identity/web/sign_in_cards.rs`) | holds |
| "Continue with Shippin" links a Shippin ID to the account | the OpenID Connect flow, then `auth_identities` (provider and subject, `identity/accounts/identities.rs`) | holds, once the hub is registered with Nomen by hand (`hub connect-nomen`) |
| Joining with nothing registered | needs Client ID Metadata Documents in Nomen (S0) | **gap**: Nomen v1's capability map lists them as missing (its M5) |
| The ID token's checks (`azp`, `iat`, the token endpoint's origin) | free edition D1b | **gap** (task I3) |
| **Shippin-managed:** the app's own sign-up off, Shippin only | no such setting in the live catalog (`config/live/catalog.rs`) | **gap** (task I2) |
| Only activated Shippin IDs let in, others shown "Activate" | nothing reads an activated-apps claim | **gap** (task I4, and Nomen's N2) |
| A person's Shippin user made from a verified email | `offers/nomen.rs` (Nomen's user API) | holds |
| devagotchi.com's first connect makes an account with no sign-in (ruled 2026-11-02, `tenancy.anonymous_connect`) | `identity/accounts/tenants/mod.rs` | **conflicts** with "Shippin only": open question 1 |
| **AI identities:** OAuth clients and tokens, registered agents, API keys | `identity/accounts/oauth/`, `agents/`, `api_keys/` | holds; one action ending all of a person's AI access is not verified (task I8) |
| **Postgres:** prefixed tables, forced row-level security, the two roles | `engine/hub/migrations`, `platform/store/src/opening.rs` | holds |
| The pool and timeouts | `opening.rs:77`: `max_connections(16)`, no timeouts | **gap** (task I6) |
| **Console:** `/admin` settings and sign-in, `/admin/audit`, `/admin/users` | `settings/web/admin.rs`, `ops/web/hub_audit/`, `tenancy/web/people/` | holds; the identity console of point 7 is not built (task I7) |

## Consequences

- The cloud plan's decision 4 and task C14 are superseded. C14's branch
  (`increment-360/central-sign-in`) was never pushed and is discarded. C12's tenant addresses
  stay: in the managed posture, signing in on a tenant's address goes through the Shippin ID.
- [The identity plan](../plans/identity.md) holds the tasks, I1 to I9, and the Nomen
  dependencies, N1 to N3.
- [The editions](../../commercial/plans/editions.md) name the identity boundary, and the identity
  pattern gains the three postures.

## Open question for the operator

1. **devagotchi.com's first connect.** On 2026-11-02 you ruled that a person's account is made
   the first time their AI connects, with no sign-up. The managed posture signs people in with
   a Shippin ID only. These are the ways to fit them together:
   - (a) The first connect also makes their Shippin ID, from the connect page, through Nomen's
     user API.
   - (b) A Shippin ID first, then the connect.
   - (c) **(recommended)** The first connect stays as it is today: an account on that one app,
     working at once. Securing it means "Continue with Shippin", which turns it into a Shippin
     ID's account. This keeps the 2026-11-02 ease and makes the Shippin ID the only way to keep
     the account.
