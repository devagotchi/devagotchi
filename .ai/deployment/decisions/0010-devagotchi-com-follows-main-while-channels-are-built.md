---
status: accepted
categories: [deployment, product]
decides: devagotchi.com follows `main` until the operator moves it, and its update channel is chosen on a screen.
date: 2026-12-21
---

# ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin

## Context and problem statement

A commercial service does not put every push in front of its customers: production follows
reviewed releases, and a staging server takes each push first. The hosted edition's own server,
devagotchi.com, follows the development channel (`:main`): every push to `main` is live there
within hours, health-gated (`deploy/compose/update.sh` keeps a new image only if the hub answers
healthy, else returns to the one before and never retries it). The operator decided on
2026-12-19 that devagotchi.com is the server being worked on, with no separate preview server.

On 2026-12-21 the operator asked that the update channels a commercial product has be built
properly and be configurable from the UI by the operator, and said: "I am bending some practices
while we get the real product up first by having the official commercially offered
devagotchi.com offered first."

## Decision

1. **An accepted exception, written down:** devagotchi.com stays on `main` while the product is
   built. Every agent leaves it there; none "fixes" it to a release channel on its own.
2. **The channels are built anyway, and the operator owns them:** Cloud Admin shows which channel
   the hub follows (`release`: stable tags only; `main`: every push; or one pinned version), what
   it runs, what changed, each update and each rollback with its reason, and the backups; and
   lets the operator change the channel, pause updates, update now, roll back to the version
   before, and take a backup. The same screen serves a self-hosted operator.
3. **Leaving the exception is one setting:** when the operator chooses, devagotchi.com moves to
   `release` from that screen; a staging hub on `main` may then take every push first.
4. **What the exception costs, accepted:** until then, a push that passes CI and the health check
   but breaks something a person sees reaches devagotchi.com's customers; the rollback only
   catches a hub that fails its health check. Before paying customers, the operator moves it.

## Consequences

- The plan: [operator-controlled updates](../plans/operator-controlled-updates.md).
- POA&M item 93 carries it in Sprint 0, with items 04 and 05.
