---
status: accepted
categories: [commercial, product, identity, deployment]
decides: Every customer's hub has an address of its own, random when free, chosen or their own domain when paid; a tier changes limits and features, never the architecture; and an email is never shown as a name.
date: 2026-12-25
---

# ADR 0042: Every hub has its own address, and a tier changes limits and features, never the architecture

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". [The cloud edition](../plans/cloud-edition.md) holds the
operator's decisions of 2026-12-06. Placement became [ADR 0029](../../deployment/decisions/0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md),
routing [ADR 0030](../../deployment/decisions/0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md) and
sign-in [ADR 0006](../../identity/decisions/0006-one-shippin-id-every-app-its-own-sign-in.md). Addresses, names and
tiers had no record. The operator, 2026-12-22: "we offer paid premium self-branding or premium users
get to pick their own .devagotchi.com and eventually .shippin.to".

## Decision drivers

- A customer's address is theirs, and a move or an upgrade does not break it.
- One architecture to run, whatever a customer pays.
- A person's email is private.

## Decision

1. **A free hub gets a friendly random name** under the service's suffix. **A paid one may have a chosen name, or the customer's own domain.** The suffixes are devagotchi.com's now and `shippin.to` later, each a setting and never a default in code.
2. **Names are one namespace** across every suffix, with reserved names; a name given up forwards for a time.
3. **The tiers are** Free (limits, a random name, no branding), Starter (a chosen name), Brand (sections under their own name, logo and colours) and White label (the whole product under their brand, on their own infrastructure).
4. **A tier changes limits and features, never the architecture:** each is a set of plan entitlements read in one place ([ADR 0027](../../ops/decisions/0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md)), never a check on a plan's name.
5. **An email signs a person in and is never shown as a name.** Display names and usernames are the person's to set, and are moderated.
6. **Beside the hosted tiers** stay self-hosting from GitHub, managed hosting on infrastructure the customer names, and consulting.

## Considered options

1. **A path per customer on one address.** Simple, but customers share one browser origin and no one owns an address.
2. **Paid customers on another build.** Two systems to run. Rejected on 2026-12-06.
3. **An address each, one architecture (chosen)**, as hosted platforms do.

## Consequences

- Good: moving up a tier is a change of entitlements.
- Bad: names need reserving, moderating and forwarding.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| two tenants on two hosts never reach each other (`tenancy/hosts/tests/routing.rs`) | exists | point 1 |
| a reserved or blocked name is refused with its reason (`identity/names/tests.rs`) | exists | points 2 and 5 |

## The work it creates

- Rows 45, 90, 92, 226 and 322 hold what is unbuilt.

## For the operator to decide

1. Where a chosen name sits. Recommended: `<name>.hub.devagotchi.com`, so a customer's page never shares cookies with the service.
2. One premium tier or two. Recommended: two, as point 3 writes them.

## Accepted with

The operator's decisions of 2026-12-06 and his words of 2026-12-22, as [the cloud edition](../plans/cloud-edition.md) records them; written down at his request of 2026-12-25. The two choices above are open.

## Sources

- [The cloud edition](../plans/cloud-edition.md), decisions 1 to 6, read 2026-12-25.
