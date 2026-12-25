---
status: active
category: commercial
type: plan
updated: 2026-12-24
---

# The cloud edition: a private repository with this one as a submodule

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-11-11: move towards starting the official cloud commercial
  version as its own submodule; only what is truly cloud goes there.
- PR: https://github.com/devagotchi/devagotchi/pull/189
- Branch / baseline: C1 and C2 in this repository; C3 onwards in the private repository
- Objective: the hosted, paid service is built in a private repository that uses this core
  unchanged, pinned to a release, and moves forward by bumping the pin.
- Non-goals: moving any self-hosting feature out of the core ([editions](editions.md),
  rule 1); a fork (rule 2).
- Canonical architecture / related plan: [editions](editions.md), [roadmap](../../product/archive/roadmap.md),
  [factory board plan](../../agenticff/archive/agenticff-factory-board-plan.md) ("After this plan").

## Decided by the provisioning decisions (2026-12-23)

The operator, 2026-12-23: "our commercial build needs to actually provision accounts and be able
to have them get made on assigned servers based on region". These lines of this plan are decided,
or decided further, by ADRs 0028 to 0033 (accepted that day); each line below is marked where it
stands. Their work is POA&M rows 152 to 189.

| This plan's line | Decided by |
|---|---|
| Decision 1, one shared Postgres | [ADR 0029](../../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md): the customer chooses the region, the service assigns the cell |
| Decision 2, a dedicated place as a paid option, the move keeping the address | [ADR 0029](../../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md) (the `move` job, 0029-d) and [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) (a move changes no address) |
| Decision 3, addresses | [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): one edge routes every address to the cell that holds it |
| "Where each part lives" | [ADR 0033](../decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): the control plane in the commercial binary as four domains |
| C2b, support access grants | [ADR 0032](../../deployment/decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md) (the incident grant, 0032-g) |
| C2c, one tenant's export and import | [ADR 0029](../../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md) (0029-c) |
| C5, provisioning at scale | [ADR 0031](../../deployment/decisions/0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md): a resumable job of idempotent steps through the cell's own hub and the server's broker |
| C8, the panel | [ADR 0033](../decisions/0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): the Fleet section, each screen gated by role, flag and plan |
| C9, the edge and `listen_tls` | [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) (0030-a, 0030-c) |
| C10, devspaces and scale, nothing running until it is used | [ADR 0028](../../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md) (servers and cells as data) and [ADR 0029](../../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md) |
| C12 point 6 and C15's hand-off | [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) (0030-e) |
| C17, the edge and the cells on the home base servers | [ADR 0028](../../deployment/decisions/0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md) (0028-d) and [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) (0030-f) |
| Managed hosting, a client's own hub | [ADR 0032](../../deployment/decisions/0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md) |

## Decisions of 2026-12-06 (operator)

The operator asked, on 2026-12-06, for the managed commercial service to start being built, so
he can deploy it and use it every day as its first customer on the home base's two
servers, one for development and one for production. It is his Desktop Commander competitor, grown into the developer's hub and
portal for working with AI. It is one of the offerings, beside self-hosting from GitHub,
managed hosting and consulting, as for any product on GitHub. The Desktop Commander parity gaps
stay first in priority. His words, translated:

1. **One shared Postgres, each customer's data theirs.** Every hosted customer, free or paid,
   is a tenant in a cell's shared Postgres: every row carries its tenant, row-level security is
   forced, and a tenant's data is exportable and deletable as one unit (C2c), never visible to
   another tenant, and never to staff without the owner's grant (C2b). Tiers change limits and
   features, not the architecture.
2. **Dedicated placement is a paid option, not the paid tier.** A customer who pays for it is
   moved to a cell of its own, or an instance of its own, for performance or compliance. The
   move is the panel's, and the customer's address does not change: the edge routes the
   address to wherever the tenant lives. This amends ADR 0003, decisions 2 and 4.
3. **Addresses.** (Where a part of the service lives, superseded 2026-12-21 by
   [ADR 0011](../../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md): every part
   answers under its path on every name the server answers to, its IP address included, and a
   name of its own is an alias the hub sends that part to once the name is proven. The tenants'
   addresses below stand.) Every hub has an address of its own:
   - **Free:** a friendly random name under the service's suffix (`quiet-falcon-17.hub.devagotchi.com`
     under the suffix recommended below).
   - **Premium (paid):** a name the customer picks. The operator, 2026-12-22: "we offer paid
     premium self-branding or premium users get to pick their own .devagotchi.com and eventually
     .shippin.to". So the suffixes are devagotchi.com's now and `shippin.to` later (the operator,
     2026-11-18: "devagotchi gets built as shippin.to"). Names are one namespace across every
     suffix, with reserved names; a name given up forwards for a time.
   - **Own domain (paid):** a CNAME to the chosen name's address (C15). The panel's DNS connector
     adds the record for the customer, so nobody needs to know what a CNAME is.

   **Corrected 2026-12-22.** This decision named `hub.shippin.app` as the second suffix. The
   operator never named it: an agent proposed it, and he called that out on 2026-12-10 ("we have
   app.devagotchi.com shippin is powering devagotchi"). His own words name `shippin.to`, later.
   A `.cloud` domain, in an agent's note of 2026-12-06, is not in his 2026-12-22 list and is
   dropped. Each suffix is a setting of the hosted site (`tenancy.domains`, C12), never a default
   in code (ADR 0007 decision 3).

   **Recommended, the operator's open choice:** chosen names go under a suffix used for nothing
   else, `<name>.hub.devagotchi.com` now and `<name>.shippin.to` later, not straight under
   `devagotchi.com`. Each suffix goes on the Public Suffix List, as `github.io` and `vercel.app` are.
   The reasons:
   - Browsers then treat every customer's name as a site of its own: its cookies and storage
     are its own, and it can set no cookie for its neighbours or for the service.
   - The service's own names (`app.`, `auth.`, `mcp.`, `api.`, `ops.`, `status.`) can never
     collide with a customer's.
   - The session cookie set for `.devagotchi.com` (commercial-launch 1.3; docs/platform.md,
     "The addresses") never reaches a page a customer controls.

   `shippin.to` would then carry only customers' names, the way `vercel.app` does. Shippin's own
   sites stay on their own domains. Which tier gets a chosen name, and whether self-branding is
   the same premium tier or another one, are in decision 6.
4. **Sign-in: superseded 2026-12-07 by [ADR 0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md).**
   The Shippin ID (Nomen) is the one identity for every app; each app keeps its own sign-in, and
   a hosted app signs people in with their Shippin ID (the Shippin-managed posture). The earlier
   text, a central sign-in built into the hub under `devagotchi.com`, is withdrawn: it was a second
   identity provider beside Nomen.
5. **Identity and names.** Email is a sign-in identity and private: never shown as a name, and
   never the default name. A display name is set by the person and moderated (a word list in
   the site, matched after normalising look-alike characters; a refusal says why; reports reach
   the panel). A username is unique, reserved names are refused, and it is moderated the same
   way.
6. **Tiers.**
   - **Free:** limits, a random name, no branding. Sign-up at 16 or older (POA&M 87).
   - **Starter (paid), powered by Shippin:** a chosen name (decision 3), and the person's
     introduction to the Shippin network.
   - **Brand:** sections of their hub they brand (name, logo, colours), shown to them and their
     team. This is the operator's "paid premium self-branding" (2026-12-22).
   - **White label:** the whole product under their brand (C11), an enterprise offering, ordered
     on devagotchi.com and set up on their own infrastructure (POA&M 90).

   Self-hosting from GitHub, managed hosting on infrastructure the customer names, and
   consulting stay offered beside the hosted tiers.

   **How a tier is held (2026-12-22, recommended).** A tier is a set of plan entitlements, never
   a check on a plan's name. The entitlements are read in one place in the engine, and the UI
   shows what that one answer allows. This is ADR 0027 (proposed, on main since 09b6fc96), which
   also separates entitlements from roles and feature flags. Its table gives each tier's keys
   (`address.kinds`, `usernames`, `domains`, `brand.sections`, `white_label`), and its open choices 8
   and 9 ask the suffix and each tier's numbers. Core already keeps two of these as
   plan limits:
   - `usernames`, the chosen name (C13);
   - `domains`, the customer's own domain (C15).

   Branding is a third, not yet built (POA&M 45, 92). Credits and early-adopter grants override
   entitlements with an end date (commercial-launch 4.6, POA&M 98).

   **For the operator to decide:** the operator's "premium self-branding or premium users get to
   pick their own" name could mean one premium tier or two:
   - **One tier:** Starter and Brand merge into a single premium tier that gives both.
   - **Two tiers:** the ladder above, a chosen name first and branding above it, as written.

   Whether a chosen name needs a paid plan at all is part of the same choice.
7. **Order.** The path's rule "no work in `devagotchi-cloud` until every phase is proven" is
   lifted for this service as of today. The parity gaps (C6, C7, C8, C10, then the operator's
   C11 and C12 runs, then the in-chat views) come first. C12 to C17 below are this service's
   next milestones.

### Where each part lives

| Part | Repository and folder | Why there |
|---|---|---|
| Tenant addresses: host names per tenant, routing a request by its host, an MCP address per host | core, `apps/hub/src/commercial/tenancy/hosts/` | the tenancy mechanism is core's; `tenancy.domain`, read and never used, becomes `tenancy.domains` |
| Names: the random name, usernames, display names, moderation, reserved names | core, `apps/hub/src/identity/names/` | a self-hosted hub with local users wants moderated names too; the word list is the site's, not the code's |
| Sign-in (ADR 0006) | core, `apps/hub/src/identity/` | each app's own sign-in and its three postures are core's; the Shippin ID is Nomen's; the cloud only sets the managed posture |
| The panel: customers, cells, names, domains, plans, support | cloud, `crates/panel` | commercial |
| Custom domains: ownership check, the DNS connector, certificates | cloud, `crates/domains` | commercial; the edge asks it before issuing a certificate |
| Placement: cells, dedicated cells and instances, moves | cloud, `crates/provisioning` | commercial |
| Tiers and payment | cloud, `crates/billing`, through core's `PlanPolicy` | commercial |
| The home base's development and production servers: the edge and the cells | cloud, `deploy/` | references to secrets only, never secrets |

### Tenant addresses (C12): how

Increment 358, `increment-358/tenant-addresses`. Sign-in stays on the hub's own address
(decision 4; the hand-off is C14), so a tenant's host serves its MCP address and discovery, and
every page that signs a person in stays central.

1. **The hosts a hub answers.** Its own, always: `public_url`'s host (sign-in, consent, pages,
   `/operator`), the site's product domain, and loopback (`/healthz`, `/link`, `/join`). A host
   that `tenancy_hosts` names is that tenant's. Any other host is refused with 404, "no hub at
   this address". This check replaces the MCP transport's allowed-hosts list, so DNS
   rebinding stays refused.
2. **`tenancy_hosts`.** Each row is a host (lowercase, the key), its leftmost label, its
   suffix, its tenant, its kind (`random`, `username`, `custom`), and when it was made. It is
   under row-level security like every tenant's table, and found by host through its own
   lookup function (`host_tenant`, the persistence pattern's `SECURITY DEFINER` rule). A label
   is one namespace across the suffixes: a name taken on one is taken on all.
3. **A request on a tenant's host is that tenant's.** `/mcp` there takes only that tenant's
   credentials: an OAuth token issued for that host, or that tenant's API key. Anyone else's
   gets 401 with that host's discovery address.
4. **Discovery per host.** `https://<host>/.well-known/oauth-protected-resource/mcp` names
   `https://<host>/mcp` and the hub's own authorization server. `/oauth/authorize` and
   `/oauth/token` accept a tenant host's resource for an account of that tenant. The token
   keeps its resource, and every use compares it (until now a token's resource was checked
   only when it was issued).
5. **A name at creation.** With `tenancy.domains` set, every new tenant gets a friendly random
   name (`quiet-falcon-17`) on one of the suffixes, in the transaction that creates it: first
   connect, a sign-up, an organisation, and the owner's home tenant. Usernames, reserved
   names, display names and moderation are C13.
6. **One connected system (M1, 2026-12-23, branch `tenant-address`).** The suffix is set at
   install: `install.sh` writes `DEVAGOTCHI_HUB_TENANCY_DOMAINS=hub.<the install's domain>` for a
   hosted hub (`--tenancy-domains` names others, `none` clears it, a re-run keeps it, `update.sh`
   writes the default once on a hosted stack from before), which the hub reads over
   `tenancy.domains`; no suffix is in the code. The owner's own space takes their username's
   address beside its random one when the master account is made (and at the next start for one
   made before the suffix), the owner's right under ADR 0027's `address.kinds`; everyone else
   gets the random name until `entitlements` gives a plan's username (the note is in
   `tenancy::store::make_tenant_in`). No space takes a part's name (`site`, `app`, `auth`, `mcp`,
   `api`, `ops`) or a label of a suffix (`tenancy::hosts::model::kept_labels`). The edge gets a
   certificate under a suffix only for a live space's address (`tenancy::address::web::tls`, one lookup
   through `host_tenant`); the DNS screen and `devagotchi hub dns` keep the wildcard
   `*.<suffix>` (role `spaces`). An address answers on the port the request named, so its
   discovery and its tokens name exactly the address an AI client was given. The Public Suffix
   List submission is the operator's step, written in `deploy/SETUP.md` step 9. Proven by
   `tenancy::hosts::tests::addresses`, `dns::tests::spaces` and `tests/m1_journey_browser.py`
   (steps 3b and 5b, on a bare hub and with `--stack` through the stack's Caddy).
7. **A friendly address from the invite (POA&M 322, 2026-12-24, branch `friendly-address`).** An
   invite used once, on a plan whose `usernames` limit is not 0 (today's reading of ADR 0027's
   `address.kinds` holding `username`, `tenancy::hosts::model::username_included`, the one
   evaluator the address page uses too), carries a label for the space it makes
   (`tenancy_invites.address`, migration 0079). Cloud Admin's invite form proposes it from who the
   invite is for, else their email (`grace-hopper`, then `grace-hopper-2` to `-9` when taken),
   checked as staff type (`tenancy_invite_address`, `invites:manage`) against the hub's word list,
   its kept labels and every space's addresses; the preview, the email and the accept page name it
   whole. Accepting it, by a sign-up or into an account the person has, gives the space that label
   as its username address on the first suffix, beside its random one, in the transaction that
   accepts it (`Accounts::invited_address_in`, an edition's `PlanPolicy` asked first); a label
   taken meanwhile, a plan that no longer includes one, or a space that holds a username already
   leaves the address it has, and the person is told. Nothing is reserved while the invite waits:
   the space that takes a label first has it. On the default site, whose one plan (Free) gives a
   random address only, no invite carries one until a plan that includes one is saved (Cloud Admin
   › Plans). Proven by `tenancy::invites::address::tests` and `tests/account_browser.py` steps 6
   and 7.

Not in C12: custom domains (C15), the sign-in hand-off (C14), the edge in front of cells (C17).

### Names (C13): how

Increment 359, `increment-359/names`. Decision 5, built in core because a self-hosted hub with
local people wants moderated names too; the word list is the site's.

1. **The site's word list.** `content/names.json`: `reserved` (names nobody takes as a
   username, matched whole), `blocked` (words no username or display name holds anywhere),
   `allowed` (words a blocked word may sit inside). A site that gives the file gives all of
   it; `check-site` refuses an entry that folds to nothing, or a blocked word under three
   letters. The built-in site reserves the hub's addresses and the product's names and blocks
   nothing: the hosted site (devagotchi-cloud) brings the list it serves.
2. **Look-alikes.** Every name, and every entry, is folded before it is matched: compatibility
   forms, accents, case, the common Cyrillic, Greek and digit look-alikes of Latin letters,
   and separators. A refusal says why (`name_reserved` names what it reads as; `name_blocked`
   never repeats the word; `name_is_email`).
3. **Usernames.** A label of the one namespace (`tenancy_hosts`, kind `username`), one a tenant
   (a unique index, migration 0054), taken on `/account/address` where the tenant's plan gives
   one: the plan limit `usernames` (`0` none), set by the site's plans or a hosted edition's
   `PlanPolicy`. A random name never holds a blocked word.
4. **Display names.** An account's name, a preferred name, an organisation's slug and name are
   held to the list as the site is served now; a preferred name kept from before still saves.
   What a tenant names inside itself (projects, teams, tickets) is its own and is not checked.
5. **Email is never a name.** A sign-in that gives no name, or an email or a blocked word for
   one, leaves the account "Your account"; the app's greeting never comes from the sign-in
   address; migration 0054 renames the accounts an email named.

Not in C13: giving a username up and its forwarding (with C15's custom domains), reports of a
name reaching the panel (C8's panel), Unicode's whole confusables table.

### Own domains (C15): how

2026-12-21, branch `custom-domains` (POA&M 97), in core's `apps/hub/src/commercial/tenancy/address/` for
now: it is tenancy code, so it moves to the private repository with the rest of `tenancy` under
ADR 0007 M2 ([tenancy to the cloud](tenancy-to-cloud.md), slice M2e). The table
above still names `crates/domains` in the cloud as its home; that is where M2e takes it.

1. **Adding a domain.** On `/account/address` (now the UI's page, `apps/web/src/routes/(space)/account/address/`,
   over `tenancy_address_get` and its changes) a person adds `example.com` or `hub.example.com`.
   Refused: not a domain, a special-use name (`.test`, `.local`, ...), the service's own domain
   or a name under it (`domain_is_the_service`), a name under one of `tenancy.domains`
   (`domain_is_an_address`: that is a username), one the space has already, past the plan's
   `domains` limit (`plan_limit`; the default site's Free gives `0`), more than three waiting.
   Without the server's public address (`DEVAGOTCHI_HUB_PUBLIC_IPV4`) no domain is offered.
2. **Its two records.** A TXT at `_hub-verify.<domain>` holding a token of this space's own (each
   space that adds a domain has its own token, so nobody blocks a domain by adding it first), and
   an A record to the server's address (an AAAA too when it has IPv6). The hub checks both in DNS
   as the world sees it, through a recursive resolver in DNS's wire format
   (`tenancy::address::lookup`, `DEVAGOTCHI_HUB_RESOLVERS`, else the system's), and the domain
   becomes the space's `custom` host in `tenancy_hosts` only when both check out. A domain another
   space holds moves only when this space's own TXT proves it; the space it leaves sees it on its
   chain. A new domain added with `replaces` takes the live one's place once it checks out.
3. **The customer's DNS provider, theirs.** A space that connected its own DNS provider on its
   connections screen (the connections gateway, tenant-scoped, its own key) has the hub set the
   records through `dns::zone` (Cloudflare today); a record the domain has of its own is replaced
   only when the person says so (`records_in_the_way`). Otherwise the page shows the records to
   set by hand, each with a copy button, and checks again when asked. The service's provider in
   Cloud Admin › Settings › Providers is never used for a customer's domain.
4. **TLS.** The bundled Caddy's on-demand TLS (`DEVAGOTCHI_CUSTOM_DOMAINS=on`,
   `deploy/compose/README.md`, "A space's own domain") asks `GET /tls/ask?domain=` before it gets a
   certificate; the hub says yes only for a live domain, from memory (read again every minute),
   so a name nobody holds costs the database nothing, at most 50 answers a second. A stack
   without it gets certificates for its own names only, as before.
5. **Signing in on the domain: handed off, not on the domain itself.** Decided by the code as it
   is: passkeys belong to the service's relying party (`auth.rp_id`, the site's domain), and
   WebAuthn's related origins cannot carry an open set of customers' domains (a short list of
   origins, published by the relying party); Google, GitHub, any OpenID Connect provider and Nomen
   each know only the hub's own callback address. Sign-in on the domain itself would be the
   password alone. So a signed-out visitor of the domain is sent to the hub's sign-in address
   (`/auth/handoff`), signs in there with any method the hub offers, and comes back with a
   one-time code (a minute, used once, kept as a hash) bound to the space, the domain and the
   browser that left (a cookie on the domain, its hash in the code). The session it opens is the
   domain's own (a host-only cookie) and good on that domain only; a session of the hub's own
   addresses is not good on the domain, and one space's session on another's address is refused
   (`tenancy::hosts::http::session_fits`, tested). This is not the withdrawn C14: no other app
   signs in through it and it issues no token, only a session of this hub at another of its
   addresses. On the domain, MCP discovery names the domain (C12's per-host discovery).
6. **Not yet.** The hub's sign-in page and the app's shell still carry the site's name, not the
   space's (POA&M 92 stamps the site's name into the app; a space's own name there comes after);
   a CNAME target the operator sets in place of the A record; Domain Connect and the other
   registrars (POA&M 101); giving a username up and its forwarding (C13's leftover); a domain
   that stops pointing here stays live until it is removed.

## Shape of the private repository

```
devagotchi-cloud/                 private; organisation: devagotchi (D1; moved from shippinAI 2026-12-10)
  core/                           git submodule: devagotchi/devagotchi at a commit on its main
                                  until core's first release, a v* tag from then on
  Cargo.toml                      workspace: crates/*, depending on core's crates by path
                                  (core/apps/hub, core/platform/store, ...)
  crates/cloud/                   the hosted binary: the core hub plus the extensions below
  crates/billing/                 plans and payments (D2), webhooks, the plan policy
  crates/provisioning/            tenant lifecycle at scale, quotas, abuse limits
  crates/chat/                    enterprise chat
  deploy/                         hosted deployment; references to secrets, never secrets
  .ai/                            the same contracts, with the cloud's own project.json
  .github/dependabot.yml          ecosystem gitsubmodule: proposes each new core tag as a PR
```

The submodule pins an exact commit, so every cloud build names the core it runs. The core is
public, so the private repository's CI checks it out without a token. Built: `crates/cloud`
(C3, devagotchi-cloud #1), on core main.

## How it is hosted (ADR 0003, operator 2026-11-15)

[ADR 0003](../decisions/0003-hosting-pooled-free-per-instance-paid.md) records the decision.

Amended by the operator's decisions of 2026-12-06 (decisions 1 and 2 above): every hosted
customer, free or paid, is a tenant; tiers change limits and features, not the architecture.

| Placement | Runs as | Isolation | Deployed by |
|---|---|---|---|
| Shared (every tier) | a **pooled cell**: one hub process and one database, the `tenancy` crate on, many tenants under row-level security; the edge routes each tenant's host name to its cell | row-level security; cells split as they fill | the panel, on Shippin nodes |
| Dedicated (a paid option) | a **cell of its own**, or an **instance of its own** for compliance: the same release, its own database and upgrade pace | a process and a database for the customer | the panel, to a Shippin node, AWS, Google Cloud, Oracle or a host the customer names, with its provenance recorded |
| Managed hosting, consulting | an instance on infrastructure the customer names: the exact release a solo developer installs from GitHub | as the customer's own | the panel or by hand, with its provenance recorded |

One release runs all of them. The panel moves a release to a staging cell and a staging
instance before any customer. A tenant moved to dedicated placement is exported as one unit
(C2c) and imported there; its address does not change, because the edge routes the address to
wherever the tenant lives, so its machines and AI clients keep working.

## Devspaces and scale (C10; decided further by ADRs 0028 and 0029, 2026-12-23)

The hub stays the trusted part: pooled cells for every tier, dedicated placement as a paid
option ([ADR 0003](../decisions/0003-hosting-pooled-free-per-instance-paid.md), amended
2026-12-06). What runs
customers' own code is the devspace, and that is where isolation and density matter most:

- **Firecracker microVMs**, the isolation AWS Lambda and Fly.io run on: a guest kernel per
  devspace, boot in a fraction of a second, a small memory overhead per VM.
- **Snapshot and resume** is what makes the free tier affordable: an idle devspace is a file on
  disk, and the next AI call brings it back in well under a second, with its memory loaded as it
  is touched. This is "cheap to keep dormant and fast to wake" in the cloud's vision.
- **Hosts need KVM**: bare-metal instances (AWS `.metal`, Oracle bare metal, Shippin's own
  nodes) or nested virtualisation where a provider offers it. The panel's deploy targets (C9)
  record which hosts can run devspaces.
- Lighter isolation (gVisor, containers) stays for the hub's own processes, which run our code,
  not the customer's.

## The suite around the service (recovered 2026-12-22)

These are the operator's statements about the suite the hosted service sits in. They were found
in his sessions and in agents' notes, and were in no file until 2026-12-22
([plans recovered](../../product/research/2026-12-22-plans-recovered.md)). Each stays his words until he says
otherwise. None of them is a milestone yet. The boundary they keep is ADR 0007:
- Shippin hosts Devagotchi from outside its code.
- Each app of the suite is a service of its own (the operator, 2026-12-10: "every service will
  run an individual service that can gets wrapped and offered as part of their suite").

His statements:

- **The suite's names.** "devagotchi gets built as shippin.to and devagotchi and wardenmesh for
  the indie/solo the enterprise the small/med business" (2026-11-18). `shippin.to` is the later
  suffix of decision 3. The three markets are in [editions](editions.md).
- **Lazy provisioning.** "the commercial cloud is authored so on demand/lazy provisioning so
  until they take advantage of vaultix, and the others it stays dormant" (2026-11-15). For the
  suite's apps this is activation (ADR 0006 point 3: an app is provisioned only when the person
  activates it). For devspaces it is C10's snapshot and resume.
- **The devspace and the community.** "when we fold it all under the shippin.ai devspace they
  can activate as part of the community now rroflow/rrflow" (2026-11-15). The person's Shippin
  devspace joins their hub as a machine ([connections](../../connections/plans/connections-gateway.md)
  X9). How rrflow (the memory engine) and rroflow (the signal system for AI, 2026-11-29) connect
  is deferred: .ai/product/archive/product-and-platform-plan.md D12 inspects their code and licences before
  any dependency.
- **Free tiers as starters, and paths to paid.** The control plane, then "shippin services with
  free tiers as starters once they are all done, social via fuqn and even an AI gateway"
  (2026-12-04). One Shippin ID that Vaultix, Nomen, the Shippin devspace and Wardenclyffe all
  benefit from, "so free tiers have paths to paid" (2026-12-07, as an agent recorded it).
- **Where each part lives.**
  - The AI gateway is Porta: [connections](../../connections/plans/connections-gateway.md) X11.
  - Vaultix's free tier, offered from Devagotchi, is X12 there.
  - fuqn (social) has no plan, and nothing of it is in this repository.
- **What Shippin users choose.** "we want to be able to have shippin users decide what they use
  devagotchi, wardenclyffe, but we have it support other thirdparty connectors so the devspace
  still stays essential" (2026-12-10). Tunnels and the VPN come through core's network adapter
  (ADR 0007 decision 3): Wardenclyffe, Tailscale, Cloudflare. On 2026-11-11 the operator listed
  "tailscale shippin.to wardenclyfee, netbird, cloudflare tunnel" among the connections a hub
  integrates.

## Staff, support and the panel

The panel is the private repository's web app. It is also where staff work.

- **Staff roles** (in the panel, signed in through Nomen with a passkey, every action audited
  there):
  - *Support*: answers customers, reads deployment health and versions, and proposes
    configuration changes the customer approves.
  - *Operations*: deploys, upgrades, rolls back and restores instances and cells, and handles
    incidents.
  - *Admin*: staff accounts, billing and plans.
- **Inside a customer's hub, staff have no standing access.** The customer's owner grants it
  on `/admin` → Support access: to a named person, with a role (read, or settings), for a set
  time (24 hours unless changed), revocable at once. Every call it makes goes into that hub's
  own audit chain, and the owner sees it. The grant is core (C2b): a self-hoster gives it to
  their consultant the same way.
- **Questions and tickets**: support runs on an AgenticFF board in the panel (Shippin uses its
  own product). A customer's "Help" opens a ticket there with the hub's version, health and
  provenance attached, and nothing else unless the customer adds it.
- **Infrastructure rights** over a managed instance (deploy, upgrade, roll back, restore a
  backup) belong to Operations, under the customer's contract, in the panel. They never
  include signing in to the customer's hub.

## What the core must offer first (C2)

The cloud adds to the hub through extension points the core defines and uses itself, each with
the self-hosted behaviour as its default. Nothing cloud-specific is in the core.

| Extension point | Default in the core | The cloud's |
|---|---|---|
| A library entry: start the hub with extra routes and the implementations below | today's `devagotchi hub serve` | `crates/cloud` |
| Plan policy: a tenant's limits (machines, boards, AI apps) | the limits the operator sets on `/operator` | limits from the paid plan |
| Tenant lifecycle: on create, suspend, delete | create on first connect (`tenancy.mode multi`) | provisioning, quotas, deletion with export |
| Event sinks for board and account events | signals and ClickHouse (exist) | billing usage, chat |
| The hub's handle for the edition's pages (`extensions::HubHandle`, `RouteMount::mount_with`, increment 363): who the signed-in operator is, what every tenant used, the hub's own page | routes that ask nothing (`mount`) | the panel's cost to serve and views (C18) |

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| C1 | First pre-release tag `v0.1.0-alpha.1`: release archives and image `:0.1.0-alpha.1`; `:latest` moves only for tags without a pre-release suffix | D3 | Release run on the tag; anonymous pull of the tag | image rule done in `image.yml`; release notes drafted under CHANGELOG `Unreleased`; the tag is not created here (the operator tags after review) |
| C2 | The extension points above, each with its default and tests; no change in behaviour | none for the interfaces; the cloud pins them at the C1 tag | `extensions` tests; hub behaviour unchanged for the defaults | done: `serve_with`, `PlanPolicy`, `TenantHooks`, `EventHook`, `RouteMount` in `apps/hub/src/commercial/extensions/mod.rs`, on main |
| C2b (decided: ADR 0032) | Core: **support access grants** (above): `/admin` → Support access, a named person, role, expiry, revoke; their calls audited in the hub's chain and shown to the owner | free-edition D1 (sign-in) | hub tests: no grant no access, expiry ends it, revoke ends it within a second, every call audited, the owner sees it | not started |
| C2c (decided: ADR 0029) | Core: **one tenant's export and import** (all its rows, machines' keys included, as one signed archive), for a cell to instance move | free-edition R4 | round-trip test on Postgres between two databases | not started |
| C3 | Create the private repository (D1), core as a submodule at the C1 tag, an empty `crates/cloud` that starts the core hub through C2's entry, CI building and testing both | C2, D1 | private CI green; the binary starts and answers `/healthz` | in progress: the repository exists with core at `v0.1.0`; devagotchi/devagotchi-cloud#1 adds `crates/cloud` (its CI passed) and waits on a core tag with C2 |
| C4 | Billing (D2) and the plan policy from it. Last of the money work (operator, 2026-12-08): friends and family run comped first ([comped plans and usage](../archive/comped-plans-and-usage.md)), and billing sets the basis `paid` the core already keeps | C3, C18, the gate in the roadmap | billing tests against the provider's test mode | not started |
| C5 (decided: ADR 0031) | Provisioning at scale | C3, the gate | tests on Postgres | not started |
| C6 | Hosted staging deployment from `deploy/` | C4, C5 | the staging hub answers; a test tenant signs up and connects an AI | not started |
| C7 | Enterprise chat | C6 | its own plan: [the chat space](../../product/plans/chat-space.md) (proposed 2026-12-21; its Q1 asks which parts are the cloud's) | not started |
| C8 (decided: ADR 0033) | The panel: customers, cells, instances (target, version, provenance, health), staff roles, the support board | C3, C2b | panel tests; a staff member without a grant cannot open a customer's hub | not started |
| C9 (decided: ADR 0030) | Deploy targets for instances: a Shippin node first, then AWS, Google Cloud, Oracle and a custom host over SSH, each from the same release and install scripts. Edge to instance (agent-hub `085b588`, `server/internal/transport/tls.go`; absorbed 2026-11-18): the hub listens on a private address only; when the edge is another host, the core's optional `listen_tls` (certificate, key, client CA) requires TLS 1.3 and a client certificate from a CA dedicated to that edge, which verifies the hub's certificate, strips `Forwarded` and identity headers and is named in `trusted_proxies`. The hub has no TLS listener today (`cli/mod.rs:14`: "Put it behind the edge for TLS"). The instance's unit carries the hardening list of the Go `deploy/gold/devagotchi.service` (no capabilities, `ProtectSystem=strict`, `PrivateTmp`, `MemoryDenyWriteExecute`, credentials by `LoadCredential`); the Go Gold deploy inputs themselves (real owner, tenant and workspace IDs, a private address, a DNS zone) belong in the private repository's `deploy/`, never here (editions rule 3) | C8, a tagged release | an instance deployed, upgraded and rolled back on each target; an instance refuses a client with no certificate, a wrong-CA certificate, a wrong-EKU certificate and TLS 1.2, and starts only when certificate, key and client CA all load | not started |
| C10 (decided: ADR 0028, 0029) | **Devspaces on microVMs** (operator, 2026-11-15: "firecracker/microvms ... for scale including free tier"): a person's cloud devspace is a Firecracker microVM with the machine engine inside, joined to their hub like any machine; idle ones are snapshotted to disk and hold no memory; an AI call to a sleeping devspace resumes it from the snapshot (memory loaded lazily on fault) before the hub routes the call; disks are copy-on-write layers over one base image per OS. Free tier: limits on CPU-seconds, disk, egress and no outbound mail ports; paid: always-on if they want it. A person's AI clients sign in inside their own devspace by device code: the CLI waits there while the person opens the provider's link in their own browser with their own passkey or security key (no key forwarded); provider credentials live only in that devspace's private home, never on a shared volume, never readable by Support or Operations (agent-hub `34b15b9`, absorbed 2026-11-18) | C8; KVM on the host (bare metal, or nested virtualisation where the provider offers it) | resume to `echo ok` measured on each target; a thousand idle devspaces on one host hold no memory; a second devspace and a staff shell cannot read the first one's provider login | not started |
| C12 (decided: ADR 0030) | Tenant addresses (decision 3): each tenant has host names (`tenancy_hosts`: host, kind random, username or custom, verified); a request is routed by its `Host` to its tenant; the MCP resource is `https://<host>/mcp`; `tenancy.domains` lists the suffixes | C3 | hub tests: two tenants on two hosts of one cell never reach each other; an unknown host is refused; the MCP address per host | built (increment 358): `tenancy_hosts`, `tenancy.domains`, the host layer (`tenancy::hosts::http::route`) in place of the MCP transport's allowed hosts, discovery per host, tokens bound to their address, a random name at every creation and for every tenant without one when the store opens. Proven by `tenancy::hosts::tests` (two tenants on two hosts never reach each other; an unknown host refused; the MCP address per host). Usernames and custom domains: C13, C15. 2026-12-23 (M1's last link, branch `tenant-address`, not pushed; see "Tenant addresses (C12): how", point 6): the suffix set at install, the owner's username address, certificates for live addresses only, the wildcard on the DNS screen, M1's journey connecting at each person's address |
| C13 | Names (decision 5): a friendly random name for every new tenant; usernames (one namespace, reserved names); display names; moderation with the site's word list; email never shown as a name | none | hub tests: a reserved or blocked name refused with its reason; look-alikes caught; a name taken on one suffix taken on both | built (increment 359): the site's `content/names.json`, the fold, usernames on `/account/address` behind the plan limit `usernames`, display names held to the list, email never a name (migration 0054). Proven by `identity::names::tests`, `tenancy::hosts::tests::usernames`, `identity::tests::names`. Giving a username up and forwarding: with C15 |
| C14 | Superseded 2026-12-07 by [ADR 0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md): the hub's own central sign-in is withdrawn; hosted apps sign in with the Shippin ID ([identity plan](../../identity/plans/identity.md) I2, I4, I9) | — | — | withdrawn. The started work was the hand-off store, its page and migration 0055_handoffs. It was saved to `increment-390` on 2026-12-12 and retired on 2026-12-13; it is kept at the tag `archive/increment-390-central-sign-in-handoff` (commit a5db1d4d) |
| C15 (decided: ADR 0030) | Custom domains (decision 3): ownership check, the DNS connector (Cloudflare's API with the customer's grant, Domain Connect where the registrar offers it, written steps otherwise), a certificate issued on the first visit once the panel says yes | C12, C8 | a test domain set up through the connector and answering over TLS | in progress (2026-12-21, branch `custom-domains`, not pushed): `tenancy::address` in core (below, "Own domains (C15): how"): a domain on `/account/address`, its TXT and A records, checked in DNS by the hub, live as the tenant's `custom` host only when both check out, plan-gated (`domains`), set through the tenant's own Cloudflare connection or by hand, Caddy's on-demand TLS behind `/tls/ask`, sign-in handed off and back. Proven by `tenancy::address::tests` on Postgres against a stand-in resolver and a stand-in Cloudflare; not yet run against a real domain, Cloudflare or Let's Encrypt. Domain Connect and the other registrars' adapters: POA&M 101 |
| C18 | Cost to serve and the panel's views (operator, 2026-12-08, [comped plans and usage](../archive/comped-plans-and-usage.md)): the core keeps each tenant's plan basis (standard, comped, paid), cohort and end, and its usage a day and a tool at a time (`/api/v1/tenancy/usage`, increment 362); the cloud adds what each tenant costs (the cell's shared cost split by usage, direct costs exact) and the panel's views by plan, basis and cohort: what friends and family cost to give, beside what paying tenants bring | C3, increment 362 | cloud tests: a cell's cost split across tenants by their usage; the comped cohort's cost shown beside the paid | built: core #362 (`6dc7184b`) and #363 (`d3bb7c62`), cloud #4 (`fd32fcf9`): `/cloud/costs`, its allocation tests and the binary end to end |
| C16 (decided: ADR 0033) | Tiers (decision 6) in the plan policy as entitlements (a chosen name, an own domain, branding; ADR 0027, proposed), placement as a paid option (decision 2) | C4, C2c | a tenant moved to a dedicated cell keeps its address, data and machines | not started |
| C17 (decided: ADR 0028, 0030) | The home base's two servers, one for development and one for production: the edge and a cell on each from `deploy/`; main deployed to dev daily, releases to prod; the operator's account the first customer | C3, C12 | the operator signs in on his phone on each and runs a tool on a machine | not started; how to reach the two hosts is the operator's to say |
| C11 | **Editions and networks** (operator, 2026-11-06, `increment-113/plan-editions-agenticff`, absorbed here 2026-11-15): an *edition* is everything that makes a deployment one brand (name, logo, colours, words, its surface hosts, sign-in options, plans, its network), stored in the database with the site directory as its defaults, versioned, edited on `/operator/edition` with preview, publish and roll back, no restart; nothing in code names a domain. A *network* on an edition names its identity provider (Nomen), its offers and its link endpoint; linking an account is OIDC account linking to that provider; an edition with no network shows no offers. A second edition, `shippin.online`, is a deployment of the same image (deploy files only). Per the 2026-11-06 ruling the white-label editor is a commercial feature, here. Open: who may edit an edition (proposed: the operator only). The Go hub hardcoded its central origin, first one domain and then another (agent-hub `34b15b9`, `016883d`); that is not carried over: a hub's origin is the edition's setting, and no hostname is a default in code | C3, A11 | an edition edited, published and rolled back without a restart; shippin.online served from the same image | not started |

## Risks and approved decisions

- 2026-12-22, operator: "paid premium self-branding or premium users get to pick their own
  .devagotchi.com and eventually .shippin.to". Decision 3 is corrected: `shippin.to`, not
  `hub.shippin.app`, is the later suffix. Decision 6 maps premium to the Starter and Brand tiers.
  The suite's statements are gathered in "The suite around the service". Open: the suffix
  (recommended, decision 3) and one premium tier or two (decision 6).

- 2026-12-10, operator: the private repository lives under the `devagotchi` organisation
  (ruled 2026-12-07; transferred by the operator on 2026-12-10 from `shippinAI`, where D1 had
  put it on 2026-11-14). Its history, pull requests and numbers came with it. Its image is named
  from the repository's own owner, `ghcr.io/devagotchi/devagotchi-cloud` (devagotchi-cloud,
  branch `org-move/image-and-addresses`, not merged when this was written).

- 2026-12-06, operator: the decisions above (shared Postgres with each customer's data theirs,
  dedicated placement as a paid option, addresses, central sign-in, names, tiers, order). Open:
  how to reach the home base's two servers (never by guessing a host).

- 2026-11-15, operator: hosting is pooled for free and one instance per paying customer
  ([ADR 0003](../decisions/0003-hosting-pooled-free-per-instance-paid.md)). The private
  repository `devagotchi/devagotchi-cloud` exists (made 2026-11-14) with core at `v0.1.0`; C3's
  repository step is done, its crates are not.

Superseded 2026-11-14 by the [free edition plan](../../product/archive/free-edition.md): multi-tenancy becomes its own
module outside the default build (R4). The earlier ruling read: already in the core and kept there (ruled 2026-11-11): `tenancy.mode multi`, `/operator` and
plan limits; C2 lets the cloud replace their policy without moving them. Secrets and hosted
deployment configuration never enter this repository (editions rule 3). The license (FSL-1.1-ALv2)
permits the cloud: AngryVibes LLC is the Licensor.

## Verification receipts

Each milestone records its own.

## Delivery

C1's image rule and C2's interfaces are on main. The tag `v0.1.0-alpha.1` is not created. The private repository exists; C3's crate is devagotchi/devagotchi-cloud#1, open. C12 to C17 are planned (2026-12-06).
2026-12-21: C15 built on branch `custom-domains` in core (own domains, above), tested on Postgres against stand-ins; not pushed, not run against a real domain.
Implementation: in progress. Push: not_verified. PR: per milestone.
**DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
