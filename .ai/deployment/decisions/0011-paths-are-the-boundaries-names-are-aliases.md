---
status: accepted
categories: [deployment, identity, commercial, ui, product]
decides: Every part answers under its path on every name and on the IP; names are aliases.
date: 2026-12-21
---

# ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name

## Context and problem statement

On 2026-12-21 the operator found that the hosted service did not load on its server's IP address
at all, and loaded only through configured host names with subdomains (the site, `app.`,
`auth.`, `mcp.`, `api.`, `ops.`). Verified the same day: plain HTTP to the IP redirected to HTTPS,
and Caddy held no certificate for the IP; every name had to be written into `.env` and into
Caddy's site list by hand (`DEVAGOTCHI_CADDY_SITES`, `install.sh --hosts`, `update.sh`'s hosts
mend); the hub refused any name that was not under the site's domain (`HostsConfig::check`); and
Cloud Admin sat on `ops.` alone (commit 8dabaca0, POA&M 55a), so when `ops.` had no certificate the
operator had no way in.

The operator's words: "this should work via IP and /boundaries with an internal API for
representing whatever becomes their domain, whether it is <anything>.sh or <anything>.com; it
should then be able to load the system. Why are you hardcoding like some junior dev for .com."

Accepted on those words.

## Decision

1. **Paths are the boundaries.** Every part of the product answers under its path on every name
   the server answers to, its IP address included: the site at `/`, the app at `/app` (and every
   path no other part names: `/home`, `/machines`, `/account`, ...), sign-in at `/auth`, the AI
   address at `/mcp`, the API at `/api`, Cloud Admin at `/ops` (its entry; its pages are `/cloud`,
   `/admin`, `/operator`). The table is `apps/hub/src/deployment/hosts/paths/model.rs`.
2. **Names are aliases, held in one internal list.** The service's names live in one Postgres
   table (`hosts_names`, migration 0068): each name or address, the part it serves at its root (or
   none), where it came from (the install's config, or Cloud Admin), and what its last check found.
   Any name, any ending: none is written in the code. The install's names
   (`DEVAGOTCHI_HUB_HOSTS`, the public URL, the server's public address) are written to it at every
   start where they are missing, so an install keeps the names it had. Cloud Admin › Settings ›
   Domains adds a name, gives it a part, checks it and takes it off (`hosts_list`, `hosts_add`,
   `hosts_check`, `hosts_remove`; read with `service:read`, changed with `service:manage`, each
   change audited). A tenant's own domains stay their own list (C15's `tenancy_hosts`, kind
   `custom`); the page counts the live ones.
3. **A name given a part serves that part at its root**, so today's subdomains keep working:
   `auth.` opens sign-in, `ops.` opens Cloud Admin, `app.` the app's start, the site's name the
   landing page.
4. **A browser's page is sent to its part's own name only when that name is assigned and
   proven**: its certificate is one a browser trusts and, when the server's address is known, its
   DNS points here. The hub checks its names on a timer (half a minute after it starts, then every
   ten minutes), when a name is added, and when Cloud Admin asks. Until a name is proven, the path
   on the name the request came on serves it. A name that loses its proof stops receiving
   requests at the next check. Only a browser's page moves (a `GET` or `HEAD` of the site's, the
   app's, the authorization server's or the panel's pages): never `/mcp`, `/api`, any
   `/.well-known` document, sign-in, or a client's post (a token, a registration). An MCP client
   refuses a protected resource at another address than the one it was given and follows no
   redirect to check it (proven with Claude Code and Codex, 7afd5648).
5. **Every absolute URL the hub writes names the request's own name** (or the part's proven own
   name): the OAuth issuer, the MCP discovery document (`/.well-known/devagotchi.json`), the
   hand-off, the passkeys' origins. The AI address's own documents name the address the request
   came on, always: the protected-resource metadata's `resource` and the 401's metadata address;
   the authorization server takes a resource at any of the service's names and mints a token good
   on that name alone. Never a configured default inside a request; outside one (the command
   line, the hub's log) the install's configured address.
6. **Sessions are host-only per name.** The session cookie is `__Host-` (no `Domain`), and each
   session is bound to the name it was opened on: a session on one name is not sent to, and not
   accepted on, another. Signing in stays on the name it is asked on, so the session lands where
   it is used; on a name given the site, the AI address or the API, sign-in goes to the app's own
   name. A sign-in provider sends the person back to the name they started on, so each name people
   sign in on is registered with the provider.
7. **Certificates come from the list.** The bundled Caddy serves every name on demand and asks
   the hub first (`/tls/ask`): yes for a tenant's live domain, as before, and for every listed name
   whose DNS does not point elsewhere. The server's IP address is served over HTTPS with Let's
   Encrypt's short-lived IP certificate (the `shortlived` profile; the pinned Caddy is v2.11.7),
   and Caddy's own CA where Let's Encrypt cannot issue one; the Domains page says which, plainly.
   No name is written into `.env` or Caddy's file anymore.

   **Amended 2026-12-23 (POA&M 108, found by running the pinned Caddy):** a browser on an IP
   sends no name, so its handshake never reaches the IP's own site: Caddy matches it to the
   on-demand catch-all, takes the IP as its name (`default_sni`), asks the hub, and obtains with
   the catch-all's issuers, ignoring the IP site's certificate. So the IP is served by the
   catch-all: the hub says yes for the server's public address on the list, and the catch-all's
   issuers are Let's Encrypt's usual certificate, then its short-lived one (the only kind it gives
   an IP). Caddy's own CA is not among them, for any name: in that policy it would also replace a
   trusted certificate the first time a renewal failed. Where Let's Encrypt cannot certify the IP
   (a private or loopback address), the hub says no and the handshake fails at once; Chrome
   shows "This site can't provide a secure connection" (`ERR_SSL_PROTOCOL_ERROR`). Saying yes
   there instead would make Caddy hold every handshake while it retried (Chrome:
   `ERR_TIMED_OUT`). Names under `localhost` (a stack on one machine) keep Caddy's own CA, behind
   the same question.

### What this replaces

- **8dabaca0 and POA&M 55a**: "the panel on `ops.` alone, never on a customer's address". The
  panel is now at `/ops` on every name, and `ops.` is where it is sent once that name is proven.
  Its separation is kept by the mitigations below, not by a host.
- **[Cloud edition](../../commercial/plans/cloud-edition.md), decision 3 and "Where each part lives"**,
  where they say a part lives on a host of its own: each part lives under its path, and a host of
  its own is an alias.
- **`HostsConfig::check`'s rule that every host is under the site's domain**: withdrawn; any name,
  any ending.
- **The session cookie shared by every host (`__Secure-dg_session; Domain=<site>`)**: withdrawn
  for one cookie per name (6).

## Trade-offs and their mitigations

- **The panel on a path shares an origin with customer pages.** Mitigations: staff sessions are
  their own cookie (`__Host-dg_staff`, `SameSite=Strict`, twelve hours at most, opened beside the
  customer session at a staff member's sign-in and read by the panel alone, never the customer
  session); privileged acts need a recent sign-in (the staff session's twelve hours now; a fresh
  passkey for each privileged act is POA&M Sprint 6, item 3.3); a strict Content-Security-Policy
  (scripts from the hub and the page's own hashes only, every page); and the panel never renders
  customer-authored HTML. Once `ops.` is proven, the panel is sent there, on an origin of its own.
- **Passkeys need a name under the service's relying party** (`auth.rp_id`, the site's domain by
  default). On the IP and on names outside it, sign-in is by password (and the claim), and the
  sign-in page says so in plain words.
- **One cookie per name means one sign-in per name.** Going from sign-in's own name (where an AI
  app's consent is) to the app's own name signs the person in again. A hand-off between the
  service's own names (C15's, generalised) is the follow-up, not part of this decision.
- **This machine's loopback names are one name for a token** (2026-12-22, from CI's e2e):
  `localhost`, `127.0.0.1` and `::1`, in the same scheme and port. The command line signs in at
  one and relays at another (`tests/device_login_browser.py`), and nothing off the machine reaches
  either. Every other name, one under `.localhost` included, is its own
  (`tenancy::hosts::model::resource_at`).
- **An IP certificate lasts six days** (Let's Encrypt's short-lived profile); Caddy renews it on
  its own. Where Let's Encrypt cannot issue one (IPv6 behind some networks, a rate limit), the IP
  has no certificate (amended 2026-12-23, point 7): a browser gets no secure connection there, and
  the Domains page shows no answer over HTTPS. A visitor on the server's IPv6 address is served
  the IPv4 address's certificate (one `default_sni`), which a browser refuses as another name.
- **The hub checks its own names from inside the stack.** A server whose router does not loop its
  own public address back would never prove a name; the bundled stack checks through its own edge
  (`DEVAGOTCHI_HUB_EDGE=caddy:443`) and DNS separately.
- **On-demand certificates for every listed name**: a name is asked for only when a handshake for
  it reaches this server, and only listed names get a yes, so the ACME account is not spent on
  strangers' names.

## Consequences

- Code: `apps/hub/src/deployment/hosts/` (the list, its proof, the paths and the layer every request
  passes), replacing `engine/hub/src/web/hosts/`; `config::hosts` is where the list starts.
- Deploy: `deploy/compose/compose.yaml`'s Caddyfile serves every name on demand and the IP with
  its own certificate; `DEVAGOTCHI_CADDY_SITES` and `DEVAGOTCHI_CUSTOM_DOMAINS` are gone;
  `update.sh`'s hosts mend is retired.
- UI: Cloud Admin › Settings › Domains (`apps/web/src/routes/(ops)/cloud/settings/domains/`).
- The person's own diagnostics at `/ops/tokens` and `/ops/calls` stay the app's: `/ops` itself is
  Cloud Admin's entry. Moving them out of `/ops/` belongs with the UI's navigation work.
- Not yet: links the hub writes outside a request (mail, pushes) still name the install's public
  URL; the DNS screen still sets records for the install's configured names, not every listed one.
