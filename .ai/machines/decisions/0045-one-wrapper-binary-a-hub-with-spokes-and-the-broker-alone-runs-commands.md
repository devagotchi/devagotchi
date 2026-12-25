---
status: accepted
categories: [machines, engine, deployment]
decides: One binary wraps and supervises the product's processes; the hub coordinates and its capabilities are spokes; and only the broker on a machine runs commands there.
date: 2026-12-25
---

# ADR 0045: One wrapper binary, a hub with spokes, and the broker alone runs commands

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". These rules were in [the operator rules](../../operator-rules.md) ("What is
being built" 1, 3 and 4) and `AGENTS.md`, with no record. The operator, 2026-11-23: "The hub has spokes.
Desktop Commander capabilities are one spoke"; "The binary is one wrapper that has multiple
sub-processes."

## Decision drivers

- One thing to install and update.
- What runs commands on a person's machine is small and in one place.

## Decision

1. **One binary, `devagotchi`, starts and supervises** the hub, the broker, the link and AgenticFF as its sub-processes, in a container, a VM or on a person's computer.
2. **The hub coordinates and runs nothing on a machine.** Machines, secrets, the private network and connectors are its spokes.
3. **The broker owns execution on its machine.** There is no second scheduler.
4. **The code that calls the operating system directly stays in the platform backends** (`services/machines/machine-engine/src/execution/platform/`, `services/machines/ipc/src/`), tested on the real system.

## Considered options

1. **A program per service.** Several things to install, version and update. Refused by the operator's rule.
2. **The hub runs commands over SSH.** No program on the machine, but keys to every machine on one server.
3. **One wrapper with sub-processes (chosen).**

## Consequences

- Good: one install line on every system.
- Bad: the binary is large, and a part cannot be updated alone.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `deny.toml`: which crates may open the network | exists | points 2 and 3 |
| one binary in each release archive (`release.yml`) | exists | point 1 |

## The work it creates

- None new.

## For the operator to decide

1. Whether the machines spoke can be left out like the others, or always ships (open since 2026-11-23). Recommended: it always ships, since a hub without machines does not do what the product promises.

## Accepted with

The operator's rules of 2026-11-23, quoted above; written down at his request of 2026-12-25. The choice above is open.

## Sources

- [The operator rules](../../operator-rules.md) and `AGENTS.md`, "Implementation", read 2026-12-25.
