---
status: accepted
areas: [deployment, commercial, identity, product]
decides: One edge routes every address to the cell that holds it, so a move changes no address.
date: 2026-12-23
---

# ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address

Status: accepted on 2026-12-23. The operator decided the rule on 2026-12-06 (decision 2, as the
[cloud edition](../../commercial/plans/cloud-edition.md) plan translates him): "the customer's address
does not change: the edge routes the address to wherever the tenant lives", which ADR 0003's
amendment repeats. This ADR decides how. Its open choices take the recommended answer ("we are in
pre-release just build it if its wrong we fix it", 2026-12-22), listed under "Accepted with". With
[ADR 0028](0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md) (the parts)
and [ADR 0029](0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md)
(where each space lives). Work items are 0030-a and on until the POA&M numbers them.

## Context and problem statement

- [ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md) decision 1: "The edge routes each
  tenant's host name to its cell, so a tenant's MCP calls and its machines' connections always reach
  the same process."
- Cloud-edition C12 (built): a space has host names (`tenancy_hosts`: random, username, custom); a
  request on an unknown host is refused, "no hub at this address"; `/mcp` on a space's host takes only
  that space's credentials; discovery names the host; "every page that signs a person in stays
  central". Point 6: the edge gets "a certificate under a suffix only for a live space's address".
  And: "Not in C12: ... the edge in front of cells (C17)". C17, "the edge and a cell on each", is not
  started.
- Cloud-edition C9: "the hub listens on a private address only; when the edge is another host, the
  core's optional `listen_tls` (certificate, key, client CA) requires TLS 1.3 and a client certificate
  from a CA dedicated to that edge", carried from the operator's earlier Go hub.
  Not built: "The hub has no TLS listener today".
- [ADR 0011](0011-paths-are-the-boundaries-names-are-aliases.md): every part answers under its path
  on every name; the service's names are rows (`hosts_names`); sessions are host-only per name
  (point 6); certificates come from the list through `/tls/ask` (point 7).
- Today one Caddy on the home base serves every name on demand and asks the one hub; the DNS records
  are the service's names and one wildcard `*.hub.<domain>` to the server (`deploy/SETUP.md`,
  `dns_records`).
- C15 point 5: passkeys belong to the service's relying party and providers return to the hub's own
  address, so a person on a space's own domain signs in on the hub's sign-in address and comes back
  by a one-time hand-off (`/auth/handoff`). With `hub.<domain>` on the Public Suffix List (ADR 0027,
  accepted with 8), a space's address is a site of its own, so the same holds for every space address.

The operator's earlier designs (listed in the commercial repository's provisioning sources): one
gives each instance `<instance>.<base domain>` with DNS and TLS per region or host, where "A record
that cannot be made does not fail the instance"; one issues each tenant domain's certificate by a TXT
challenge and ACME, served by SNI; one gives each customer's instance a name under a label of its
own. Each puts a name on an instance; none moves one.

The practice (read 2026-12-23): AWS's cell router is "the thinnest possible layer, with the
responsibility of routing requests to the right cell, and only that", it "presents a single endpoint
to clients", and it keeps routing from the routes it loaded when the control plane is down (static
stability). Slack's edge proxies take weights from their control plane and drain a cell by setting
its weight to 0. Fly.io's proxy takes a request at "the closest edge server" and sends it to "the
nearest healthy worker server that hosts your app's Machines". Cloudflare for SaaS maps a customer's
hostname to a custom origin per hostname.

## Decision drivers

- An address belongs to its space, never to a server: moves, new cells and new servers change no
  DNS record and no certificate a client sees.
- The router is thin and keeps working when the control plane does not.
- A cell is reachable only through the edge.
- Sign-in stays on the service's own names, where passkeys and providers work (C15, ADR 0011).
- Caddy stays the edge's TLS and certificate engine (ADR 0011, proven on devagotchi.com).

## Decision

### 1. One edge, a thin router

The edge is two things on a server with the `edge` role (ADR 0028): **Caddy**, which ends TLS and
gets certificates on demand, as today; and **the router**, a sub-process of the commercial binary
(the commercial binary's `edge` command; operator rule 4, one wrapper binary with sub-processes), which takes every
request from Caddy and sends it to the cell its host belongs to, from the route table in memory. It
does nothing else: no sign-in, no rewriting but C9's (it strips `Forwarded` and identity headers and
sets its own), no state of its own. HTTP, server-sent events, WebSockets and machines' links all pass
through it. **Recommended, taken:** this pair, over Caddy alone (point "Considered options").

### 2. The route table

- Made by the control plane from `placement_spaces` (ADR 0029) and each space's hosts: every host
  (random, username, custom) to its cell's private address, and the service's own names (the site,
  `app.`, `auth.`, `mcp.`, `api.`, `ops.`, the server's address; ADR 0011's `hosts_names`) to the home
  cell.
- One versioned document. The router loads it at start, takes each new version as it is published
  (within a second; and reads it again every 10 seconds, **recommended, taken**), and **keeps the last
  version it loaded** while the control plane is unreachable: spaces keep answering, only changes wait.
- A new space's hosts are in the table before its sign-up returns (ADR 0031's `address` step); a
  move's flip is one new version (ADR 0029 point 7).
- An unknown host is refused at the edge as C12 refuses it in the hub: 404, "no hub at this address".

### 3. DNS: one wildcard, nothing per space

The service's names and `*.hub.<domain>` point at the edge, as the setup's `dns_records` already list;
a space's own domain points at the edge (C15's A record, the edge's address). No record is made per
space, and no move or new cell changes DNS. More edges, one per region answering by nearness, come
later and change only these records.

### 4. Certificates at the edge, for live hosts only

Caddy asks the router before it gets a certificate (`/tls/ask`, as it asks the hub today), and the
router says yes only for a host in the table (a live space's address, a live custom domain, a listed
name), from memory: C12 point 6's and ADR 0011 point 7's rule, moved from one hub to the table.

### 5. Cells are private

A cell's hub listens on a private address only and takes connections only from the edge: C9's
`listen_tls` (TLS 1.3, a client certificate from the CA dedicated to the edge, the edge named in
`trusted_proxies`). Between servers the private address is on a private network the operator chooses
through core's network adapter (ADR 0007 decision 3). While the first cell and
the edge share the home base, the cell listens on loopback.

### 6. A cell down is a space down, said plainly

A cell that does not answer makes the edge answer its spaces with `503` and a page that says the hub
is restarting or being moved, with the status page's address. Its requests are never sent to another
cell: a space's data is in its cell alone. A `draining` cell keeps its routes until each space's flip.

### 7. The service's names and sign-in, when there is more than one cell

While there is one cell (today), the service's names reach it and nothing else is needed. **Before a
second cell takes spaces, recommended, taken, the operator's to confirm:**

- A person's account lives with their home space (its rows are the space's) and moves with it in the
  archive (C2c).
- The edge sends a request on the service's names to the cell of the account it is for: a signed-in
  browser's by its session, an AI app's on `mcp.<domain>` by its token (each session id and token
  carries its cell's label); a sign-in by the control plane's **directory of logins** (each username,
  email and passkey user handle as a keyed hash beside its cell, written by the provisioning job and
  by each change of them). The directory is published with the route table and held by the router
  in the same way, so signing in keeps working while the control plane does not. Staff and the
  operator sign in to the home cell, where their accounts are.
- The person always signs in at `auth.<domain>`, so passkeys stay on the service's relying party and
  the providers' return addresses stay the service's (ADR 0011 point 6). A space's own address takes
  the person in by C15's hand-off, issued by the account's cell.

## Considered options

- **Caddy alone, its configuration rewritten and reloaded at each sign-up or move.** Rejected: a
  reload per sign-up, thousands of routes in a file, and no last-good table when the writer fails.
- **DNS per space, each name pointing at its cell's server.** Rejected: a move waits on every
  resolver's cache, every sign-up writes to the DNS provider, every server holds certificates, and a
  cell's address is public.
- **Cloudflare for SaaS custom hostnames with a custom origin per host.** Deferred: it fits the shape,
  but the origin must be "a proxied DNS hostname, not an IP", it ties hosting to one vendor, and a
  self-hosted hub must run with no outside service. A possible edge for custom domains later.
- **Envoy with a control plane of its own (Slack's Rotor and xDS).** Rejected now: a proxy control
  plane to run for one edge. Reconsidered with many edges.
- **One central account store that every cell asks.** Rejected: every core domain that joins to
  `auth_accounts` would ask another process, and a space would no longer export as one unit (C2c).
- **Sign-in on each space's own address.** Rejected: the service's passkeys (relying party
  `auth.rp_id`, the site's domain) cannot be used on a name under a public suffix below it, a passkey
  per space would be one more sign-in per space, and providers return only to registered addresses
  (C15 point 5).

## Consequences

- Good: a move is one table version; a new cell or server touches no DNS and no customer; the edge
  survives the control plane; the rule "an unknown host gets nothing" holds at the front door.
- Costs: one more hop (the router) on every request; C9's `listen_tls` must be built in core; the
  second cell needs the session's cell label and the directory, which touch core's identity (sessions
  and tokens) through the extension API; the edge is a single point until a second edge exists, so
  its server is the one to back up first.
- The home base is the first edge as well as the first cell and the control plane (ADR 0033).

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `edge::tests::routes_by_table`: a space's host to its cell, the service's names to the home cell, an unknown host refused with "no hub at this address" | new | points 1, 2 |
| `edge::tests::keeps_last_table`: the control plane gone, routing goes on with the last version; a new version taken when it returns | new | point 2 |
| `edge::tests::flip_is_one_version`: after a flip every host of the space reaches the new cell, and the links to the old one are closed so machines reconnect | new | point 2 |
| `edge::tests::certificates_only_for_live_hosts` | new | point 4 |
| C9's tests: a cell refuses no certificate, a wrong CA's, a wrong EKU's and TLS 1.2 | new, with C9 | point 5 |
| `edge::tests::a_cell_down_is_503_here`: never another cell | new | point 6 |
| `edge::tests::session_names_its_cell` and the directory's sign-in, on two cells | new, before the second cell | point 7 |
| `tests/m1_journey_browser.py --stack` passes through the router | extended | points 1 to 4 |

## The work it creates

- **0030-a** The router: the commercial binary's `edge` command, the table in memory, versioned loads, the last good
  version kept, reverse proxying of HTTP, streams and links, C9's headers, `/tls/ask` from the table.
- **0030-b** The route table published by the control plane from `placement_spaces` and the hosts,
  with versions.
- **0030-c** C9 in core: `listen_tls`, the edge's CA, the cell on a private address.
- **0030-d** The private network between servers, through the network adapter (the operator's choice
  of provider).
- **0030-e** Before the second cell: sessions and tokens carrying their cell, the directory of logins,
  C15's hand-off from the account's cell.
- **0030-f** The deploy of an edge server (Caddy's file and the router's unit) in the commercial
  repository's `deploy/`, naming where each secret value comes from and never the value.

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. The edge is Caddy for TLS and certificates, plus a thin router sub-process of the commercial
   binary.
2. The router takes each new table within a second, reads it again every 10 seconds, and keeps the
   last good one.
3. One wildcard record; no DNS per space.
4. Cells listen only on a private network and take only the edge's client certificate.
5. Accounts move with their home space; the edge routes the service's names by the session's, the
   token's or the login's cell.
6. A cell down is answered `503` for its spaces, never from another cell.

## Sources

Read 2026-12-23 (with what each supports, in the commercial repository's provisioning sources,
`docs/provisioning-sources-2026-12-23.md` in the commercial repository):

- AWS, cell routing and control plane and data plane (the thinnest layer, a single endpoint, static
  stability):
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/cell-routing.html,
  .../control-plane-and-data-plane.html
- Slack, "Slack's Migration to a Cellular Architecture" (2023-08-22; edge weights, drain to 0):
  https://slack.engineering/slacks-migration-to-a-cellular-architecture/
- Fly.io, Fly Proxy (closest edge, nearest healthy worker): https://docs.fly.io/reference/fly-proxy
- Cloudflare for SaaS (custom hostnames, custom origin per hostname, certificate validation):
  https://developers.cloudflare.com/cloudflare-for-platforms/cloudflare-for-saas/,
  .../start/advanced-settings/custom-origin/,
  .../security/certificate-management/issue-and-validate/validate-certificates/
- The operator's earlier designs: DNS and TLS per region or host, tenant domains' certificates, a
  name per instance (each listed with its place in the commercial repository's provisioning sources).
