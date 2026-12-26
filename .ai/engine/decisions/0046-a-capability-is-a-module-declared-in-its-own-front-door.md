---
status: accepted
categories: [engine, connections, ops]
decides: A capability of the hub is a module that declares itself once in its own front door; the hub plugs in what it declares and names nothing inside it; and staff see every module, its health and its switch on one page.
date: 2026-12-25
---

# ADR 0046: A capability is a module, declared in its own front door

## Context and problem statement

The operator, 2026-12-25: "are you just doing loose top folder organization or are you actually getting this
setup for true success so i can truly have core properly extending internally where i can manage it via
ops and have established plumbing and scaffolding support this where core is not just a dumping ground".

Measured that day in `apps/hub/src`: 47 of the 55 pairs of categories depended on each other both ways.
Adding a capability meant editing the API's list, the router, the flags' list, the page that asks a
person, and the vault's inventory by hand, and four of those named what was inside it. The clock
every domain uses lived in `machines`. The folders said where code is, and nothing held it there.

## Decision drivers

- A capability is added, turned off and taken out in one place.
- Staff manage it from Cloud Admin, not from a file.
- The compiler refuses a reach into another module; a reader does not have to notice it.

## Decision

1. **A module declares itself once**, as `pub const MODULE` in its `mod.rs` (`crate::engine::modules::Module`): what it does in plain words, its endpoints and routes, its MCP tools, its tables, its screens, its switch, the actions it asks a person to finish, the secrets it keeps sealed, and how it checks itself.
2. **The hub reads the declaration and names nothing inside it.** `engine::modules::service::CORE` is the one list. The typed API, the router, the flags, the page that asks a person and the vault's inventory are built from it.
3. **Everything inside a module is private.** Its front door exports what others may use, and Rust's own visibility refuses the rest.
4. **What every domain shares is in the engine**, and a feature never lends it: the clock and random bytes (`engine::system`), where a call with a key may go (`engine::outbound`).
5. **A module's switch is an ops flag** ([ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)). Off, every door of the module refuses `turned_off` with the flag's words, and nothing it keeps is deleted.
6. **Staff see every module on one page**, Cloud Admin › Service › Modules: what it does, whether it is on, how it is, and where it is set up.
7. **An edition's module is declared the same way** and shown in the same list (`Extensions::with_module`). Its routes still come through `Extensions::with_routes`, and it has no switch yet.

## Considered options

1. **Folders and a review rule.** What stood: it named the right place for code and could not stop a reach.
2. **A crate per capability.** The strongest wall, and faster rebuilds. Not possible while the categories depend on each other both ways; a module declared this way is what makes a crate possible later.
3. **Modules inside the hub's crate, walled by visibility (chosen).**

## Consequences

- Good: a new capability is its folder and one line in `CORE`.
- Good: turning one off closes its pages, tools and endpoints together, and a test holds every endpoint to it.
- Bad: only Connections is a module today. Every other category is as it was until it is moved (POA&M 331).
- Bad: a declaration is made of types from `ops::flags`, `agenticff::input` and `engine::database`, so the engine still depends on those three.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| private modules in `connections/mod.rs`, checked by the compiler | exists | point 3 |
| `engine::modules::tests` | exists | points 1, 2, 5 and 6 |
| `connections::module::tests` | exists | point 5 |

## The work it creates

- POA&M 331: each other category moved, one at a time.

## Accepted with

The operator, 2026-12-25, told that this record waited for a yes or no: "why would i need to decide when we should be adopting proven mature patterns and structure".
Every capability of the hub is built this way from now on, and the rest are moved to it (POA&M 331).

## Sources

- The hub's source at `8c5e6e5a`, read and measured 2026-12-25.
- [ADR 0021](0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md), [ADR 0022](0022-configuration-belongs-to-its-domain-and-config-only-loads.md).
