---
status: accepted
categories: [connections, security]
decides: A person's model calls go through one gateway, Porta, behind a contract that Bifrost meets today; and where a person adds a secret, the hub offers Vaultix's free tier and never requires it.
date: 2026-12-25
---

# ADR 0043: Model calls go through Porta behind a contract, and secrets are offered Vaultix

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". Two decisions stood in [the connections gateway](../plans/connections-gateway.md), X11 and X12:

- Porta, 2026-12-04: "Yes I have bifrost getting setup as porta for us while we get the rust bersion
  established". It is "its entire own crate that eventually will be part of rrflow".
- Vaultix, 2026-12-14: "eventually we will have vaultix offered via through devagotchi so when a user has
  secrets we will ask would you like to activate your free tier of Vaultix".

## Decision drivers

- A person uses their own subscriptions and keys, across models.
- The gateway can be replaced without changing the hub.
- The core works with no Shippin service up (ADR 0007).

## Decision

1. **One gateway for model calls, Porta,** apart from AgenticFF in code and one with it on screen.
2. **The hub is built against a contract, not a product.** Bifrost meets it today; the Rust Porta replaces it behind the same contract.
3. **Until then a person may bring their own gateway,** as a connection.
4. **Where a person adds a secret, the hub offers Vaultix's free tier.** It is an offer; the hub's own sealed store works without it, and no Vaultix address is a default in code.

## Considered options

1. **Each feature calls a model provider itself.** Keys and limits in many places.
2. **Wait for the Rust Porta.** Nothing works until it exists.
3. **A contract with a stand-in (chosen).**

## Consequences

- Good: a person's gateway is one choice.
- Bad: the contract has to be written and held for two products.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| a contract test both gateways pass | new | points 1 and 2 |
| no Shippin host is a default in source (ADR 0007 point 5) | new | point 4 |

## The work it creates

- X11 and X12 of the connections plan and POA&M row 209 hold it; nothing of it is in the active sprint.

## Accepted with

The operator's words of 2026-12-03, 2026-12-04 and 2026-12-14, as the plan records them; written down at his request of 2026-12-25.

## Sources

- [The connections gateway](../plans/connections-gateway.md) X10 to X12, read 2026-12-25.
