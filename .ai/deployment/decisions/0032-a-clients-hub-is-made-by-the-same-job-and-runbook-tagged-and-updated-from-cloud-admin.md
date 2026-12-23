---
status: accepted
categories: [deployment, commercial, product]
decides: A client's own hub is made by the same job and runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin.
date: 2026-12-23
---

# ADR 0032: A client's own hub is made by the same job and the same runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin

Status: accepted on 2026-12-23, on the operator's words: devagotchi.com "is going to deploy and
represent my vm/commercial deployment for not just signed up users but also our clients that get
custom deployments, and managed VMs on our servers or else where so we can have clear tags"
(2026-12-20 to 22, [vision playback](../../product/plans/vision-playback.md) section 1); "later offered
as a white label service potentially for enterprise where they order it from us to setup for their
infrastructure" (2026-12-20, POA&M 90); and updates "properly implemented and configurable by the UI
and operator" (2026-12-21, POA&M 93). The tag vocabulary is the playback's D11, proposed and taken
here. Its open choices take the recommended answer ("we are in pre-release just build it if its wrong
we fix it", 2026-12-22), listed under "Accepted with". Work items are 0032-a and on until the POA&M
numbers them.

## Context and problem statement

- The operator, 2026-12-19 ([editions](../../commercial/plans/editions.md)): "the solo/founder and then
  the commercially hosted enterprise version … allow those solo founder enthusiast to contact an
  expert or manage their own instance". And on 2026-12-23, that he never saw devagotchi.com "truly
  tailored to work with AI deployments".
- [ADR 0003](../../commercial/decisions/0003-hosting-pooled-free-per-instance-paid.md) decision 2, as amended: managed and
  consulting customers on infrastructure they name keep their own instance, "the exact release a solo
  developer deploys from GitHub", recorded with its provenance; decision 5: staff never hold standing
  access inside a customer's hub, and infrastructure rights (deploy, upgrade, roll back, restore) are
  the panel's, audited there. [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md) and editions: a
  managed instance runs the enterprise build, or core alone when its customer wants no accounts of
  their own.
- POA&M 60: "A managed instance is set up by hand"; done when "the operations panel makes, updates,
  backs up and restores an instance on infrastructure the customer names, each step audited". POA&M
  90: an order on devagotchi.com takes "the edition, the domain, the server and its access and the
  site (brand) directory", our installer "run by our AI with that access" sets it up and hands the
  claim link to the ordering owner (86). POA&M 59: "Talk to an expert" and the managed offer.
- The playback, journey 2.4 step 3: "It appears in Cloud Admin › Instances, tagged (client, edition,
  where it runs, channel)", and its D11: "`edition` (self-hosted, hosted, managed, enterprise),
  `runs-on` (our servers, the client's, a named cloud), `customer`, `channel` (release, main, pinned),
  `placement` (shared cell, dedicated cell, instance)".
- What exists: the AI runbook (`deploy/SETUP.md`, `deploy/setup.json`) that installs a hub on a named
  server and hands over the claim link; the updates handshake between the host's updater and the hub
  ([operator-controlled updates](../plans/operator-controlled-updates.md): `wish.json` written
  by the hub, `status.json` by the updater, a `control/` folder and nothing else shared); Proxmox's
  `deploy/proxmox/hub-up.sh`; every hub's public `/healthz` and `/.well-known/devagotchi.json`
  ("where it is claimed, only while it can be", editions).

The operator's earlier designs (each with its place in the commercial repository's provisioning
sources): customer instances with a delivery `managed`/`self_hosted`, a lifecycle `planned`,
`provisioning`, `running`, `stopped`, `retired`, and their server and guest; a fleet that enrolls
instances and reads their health and backups, on "One instance per customer … own database, keys,
cache"; upgrades as "a pre-check, then one instance at a time, fewest workspaces first, roll-forward
only, stopping at the first failure", and an instance health `unknown`/`ok`/`warn`/`fail`.

## Decision drivers

- One release, one runbook: what an AI does in a chat and what Cloud Admin does are the same steps.
- Staff run the client's infrastructure and never sit inside the client's hub.
- Every deployment the service knows is listed, tagged and seen as it is, never as it was asked.
- Updates go through the handshake that exists; no second way to change a hub's version.

## Decision

### 1. What a client hub is

A whole hub of the client's own: the exact release (core's image, or the commercial image when the
client wants accounts of their own), its own database, its own owner by its own claim, its own domain
and upgrade pace. It runs on a server of ours with the `instances` role, or on the client's own
server joined as provider `client` (ADR 0028 point 3). It is not a cell of devagotchi.com: none of the
service's accounts are in it. The control plane keeps its record (`instances_hubs`) and nothing of its
contents.

### 2. Made by the `instance` job, from the runbook

- Started from Cloud Admin › Fleet › Client hubs › **Make a client hub**, or by an order (POA&M 90).
- The `instance` job ([ADR 0031](0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md))
  runs `deploy/setup.json`'s steps through the server's broker: the runbook an AI follows in a chat,
  driven by the control plane. Its inputs keep their classes (AI-operated deployment A2): `ask` from
  the form or the order (edition, domain, server, customer, channel), `page` typed by the client on
  their own page (their DNS provider's token), `derived` shown before it is used (the records, the
  install line), and `exposed`: the claim link, handed to the client's owner on their order page and
  by mail (ADR 0020; POA&M 86), never opened by staff.
- Its steps: `connect` (the server is `ready`), `registry`, `install`, `dns`, `check` (its `/healthz`
  answers through its own address), `claim` (the link handed over), `listed`.

### 3. Tagged

**Taken from the playback's D11 (proposed there, recommended, taken here):** `edition` (self-hosted,
hosted, managed, enterprise), `runs-on` (ours, the client's, a named cloud), `customer`, `channel`
(release, main, pinned), `placement` (shared cell, dedicated cell, instance), and `region` from its
server. Typed fields with closed lists, so every filter is exact. Every deployment the control plane
knows carries them, the service's own cells included (`hosted`, `shared cell`), so one list shows all
of them. A self-managed install that only reports (POA&M 62) is on Installs, not here, until its owner
hands it to us ("Manage my instance", POA&M 59), when it joins and becomes `managed`.

### 4. Listed with what it is, read every minute

- **Health:** its `/healthz` over its own address (build, `ok`, `operator_alerts`), as `unknown`, `ok`,
  `warn` or `fail`.
- **Version:** what runs (digest, revision, channel) and what is newest, from its updater's
  `status.json`, read through the server's broker.
- **Claim:** from its `/.well-known/devagotchi.json`: unclaimed (the link live or past its hour) or
  claimed. Never who.
- **Updates and backups:** the last update's outcome and the last backup, from `status.json`'s
  history and backups.
- **Where:** its server, region and tags.
- **Its state:** `planned`, `making`, `running`, `unhealthy`, `stopped`, `retired` (an earlier design's
  lifecycle).

### 5. Updated through the handshake, by one party

- The control plane writes the client hub's `wish.json` through the server's broker (channel, tag,
  pause, update now, roll back, back up now), with `by` naming the staff member, and reads
  `status.json` back. Each act is on the home tenant's chain: infrastructure rights (ADR 0003
  decision 5), never a sign-in to the client's hub.
- **Recommended, taken:** one party steers each client hub, written on its record as `ours` or
  `theirs`. With `ours`, the installer writes `control/managed.json` (who manages it), and the hub's
  own Settings › Updates shows its state read-only: "Updates are managed by <the provider>". With
  `theirs`, the panel only reads.
- **A release across many hubs, recommended, taken:** once a release tag exists, the control plane
  moves the hubs it steers one at a time, the fewest people first, and stops at the first failure
  (an earlier design's rule), the service's own cells first as ADR 0003 decision 3's staging. Until the first
  tag ("We do not even care about a release until we have a true baseline", 2026-12-07) each hub
  follows its channel on its own (ADR 0010).

### 6. Backed up, restored, retired

- Back up now is the handshake's `backup_now`. A restore is a `restore` step through the broker
  (`devagotchi server restore`, POA&M 02), timed (POA&M 21's drill).
- Retiring a client hub on our server takes a final backup handed to the client, then uninstalls it
  (POA&M 22). On the client's server, it unjoins the server and leaves their hub running as theirs.

### 7. Staff and the client's server

- Inside the client's hub, staff have nothing standing: only the owner's grant (cloud-edition C2b).
- On the client's server, the broker holds the runbook's commands and the server verbs only.
  **Recommended, taken:** anything else (a shell for an incident) needs a grant with a reason and an
  end, shown to the client's owner on their page and by mail.

## Considered options

- **A fork, a patch or an image per client.** Rejected: editions rule 2, one release.
- **A deploy tool or runbook of its own for clients.** Rejected: two runbooks drift; the AI's and the
  panel's are one file.
- **The panel signing in to the client's hub with a staff account to update it.** Rejected: ADR 0003
  decision 5.
- **SSH from the panel with the client's key** (POA&M 90's "the server and its access"). Rejected: the
  one line joins the server (ADR 0028); SSH stays in the operator's own session for a first install
  where the line cannot be run.
- **Free tags only** (a label map). Deferred: closed lists first, so filters and reports are exact.
- **Every hub updated at once.** Kept until the first tag; rejected after it: one failure would reach
  every client.
- **A client hub as a dedicated cell of the service.** Rejected: a dedicated cell holds the service's
  customers (ADR 0029 point 4); a client hub holds the client's own accounts.

## Consequences

- Good: POA&M 60 and 90 have one path; the operator's AI and Cloud Admin make the same hub; a client
  sees who steers their updates; every deployment is in one tagged list.
- Costs: `setup.json` becomes the job's input, so its steps must stay machine-runnable; core's updates
  screen gains the read-only state; a client's server's broker carries our grant.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `instances::tests::one_runbook`: the job's steps are `setup.json`'s, held by a test as S1's test holds SETUP.md to the installer | new | point 2 |
| `instances::tests::tags_are_closed`: an unknown value refused | new | point 3 |
| `instances::tests::claim_from_well_known`: unclaimed, expired and claimed read from stand-in hubs | new | point 4 |
| `instances::tests::wish_written_status_read` through a stand-in broker over a control folder | new | point 5 |
| `updates::tests::managed_elsewhere_is_read_only` (core) and its story on Settings › Updates | new | point 5 |
| `instances::tests::one_at_a_time_stops_at_first_failure` | new | point 5 |
| POA&M 60's evidence: a client hub made, updated, backed up and restored from Cloud Admin on a server the operator names, each step on the chain (M3's demo, step 3) | new | points 2, 5, 6 |

## The work it creates

- **0032-a** The `instances` domain in the commercial repository: `instances_hubs`, tags, states,
  endpoints and tools.
- **0032-b** The `instance` job from `setup.json`, its inputs by class, the claim link to the client's
  owner (with POA&M 86 and 90's order page).
- **0032-c** Health, version, claim and backups read every minute.
- **0032-d** Updates through the handshake by the broker; `control/managed.json` and core's read-only
  Updates state.
- **0032-e** A release moved across steered hubs one at a time, after the first tag.
- **0032-f** Restore and retire.
- **0032-g** A client's own server joining by the one line, and the incident grant.

## Accepted with

The recommended answer to each open choice, taken on the operator's word of 2026-12-22; each may be
reversed:

1. The playback's D11 tags, typed with closed lists; free labels later.
2. One party steers each client hub's updates; `ours` makes the hub's own Updates screen read-only.
3. A release moves across steered hubs one at a time, the fewest people first, stopping at the first
   failure, from the first release tag.
4. A client's server joins by the one line; no SSH key in the panel.
5. On a client's server staff hold the runbook's commands only; anything else by a grant with a
   reason and an end, shown to the client.

## Sources

Read 2026-12-23 (with what each supports, in the commercial repository's provisioning sources,
`docs/provisioning-sources-2026-12-23.md` in `devagotchi/devagotchi-cloud`):

- AWS, cell-based architecture, control plane and data plane (its APIs "provision, move, migrate,
  update, remove, deploy, and monitor cells"):
  https://docs.aws.amazon.com/wellarchitected/latest/reducing-scope-of-impact-with-cell-based-architecture/control-plane-and-data-plane.html
- The operator's earlier designs: customer instances and their lifecycle, a fleet reading health and
  backups, one-at-a-time upgrades and instance health, a registry of instance origins with live
  health probes (each listed with its place in the commercial repository's provisioning sources).
- This repository: `deploy/SETUP.md`, `deploy/setup.json`, [operator-controlled updates](../plans/operator-controlled-updates.md)
  ("The handshake"), [AI-operated deployment](../plans/ai-operated-deployment.md) A2, ADR 0003,
  ADR 0007, ADR 0010, ADR 0020, POA&M 02, 21, 22, 59, 60, 62, 86, 90, 93.
