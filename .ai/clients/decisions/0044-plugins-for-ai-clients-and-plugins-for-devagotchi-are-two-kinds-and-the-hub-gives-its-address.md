---
status: accepted
categories: [clients, product]
decides: There are plugins for AI clients and plugins for Devagotchi itself; one client plugin serves both editions, and the hub tells it which it is and where to connect.
date: 2026-12-25
---

# ADR 0044: Plugins for AI clients and plugins for Devagotchi are two kinds, and the hub gives its own address

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". [The plugins plan](../plans/plugins.md) and
[editions](../../commercial/plans/editions.md) held this. The operator, 2026-12-19: "we have plugins for devagotchi as an
app and then plugins for AI"; 2026-12-22: "this has to be built modular plugnplay"; and 2026-12-14, that the
plugin tells a self-hosted hub from the hosted service by the hub it is pointed at.
[ADR 0036](0036-the-plugin-carries-the-ui-and-lightweight-signals-trigger-it-locally.md) decides what a client plugin carries.

## Decision drivers

- One plugin to publish and support.
- No hub's address written into a plugin.

## Decision

1. **Plugins for AI clients** connect Claude, Codex and others to a person's hub. **Plugins for Devagotchi** are the spokes a hub takes on.
2. **One client plugin serves both editions.** It reads `/.well-known/devagotchi.json`, where a hub says its edition, its MCP address, where to sign in and whether it can be claimed.
3. **No plugin names a hub.** The address comes from the person or from the hub.
4. **A plugin that runs local commands says so,** and the connector plugin runs none, so clients on the web can install it.

## Considered options

1. **A plugin per edition.** Two to publish, and a person who moves has to change plugins.
2. **One name for both kinds.** The two were confused in the plans for weeks.
3. **Two kinds, and one client plugin (chosen).**

## Consequences

- Good: a person who moves from hosted to self-hosted keeps their plugin.
- Bad: the hub's discovery answer is a contract every published plugin relies on.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| no manifest names a hub (`apps/hub/src/clients/mcp/tests/plugins.rs`) | exists | point 3 |
| `tests/plugins_connect.py` | exists | points 2 and 3 |

## The work it creates

- A plan for Devagotchi's own plugins, which none holds yet.

## For the operator to decide

1. How a hub takes on a spoke. Recommended: the extension points the commercial edition already uses, opened to others, so there is one way in.

## Accepted with

The operator's words of 2026-12-14, 2026-12-19 and 2026-12-22, as the two plans record them; written down at his request of 2026-12-25. The choice above is open.

## Sources

- [The plugins plan](../plans/plugins.md), "Risks and approved decisions", and [editions](../../commercial/plans/editions.md), read 2026-12-25.
