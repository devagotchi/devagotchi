---
status: accepted
categories: [site, ui, product]
decides: The public site shows the product as it really looks, with recorded examples in plain words; it is made to be found by search; and its pages, posts and search settings are run from Cloud Admin.
date: 2026-12-25
---

# ADR 0041: The public site shows the real product, is made to be found, and is run from Cloud Admin

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". The site had no decision of its own; its rules were in
[the landing plan](../plans/landing.md), [the operator rules](../../operator-rules.md) ("The UI" 7) and
[commercial launch](../../product/plans/commercial-launch.md) 1.1, 7.1 and 7.3. His words:

- 2026-11-16: "the landing page needs to be properly rewritten to properly grab the real views the real
  examples ... we should have layman interactives properly planned out ... clear layman engaging visuals
  well optimized".
- 2026-11-23: "The landing page must be SEO friendly. Most of the rest sits behind authentication."
- 2026-12-24: "a true public/member website, that allows us to have start for free, and talk to an
  expert, non technical engaging UI".

The landing's scenes today are made by hand and can drift from the product (row 302).

## Decision drivers

- Someone who has never used a terminal understands it in a minute.
- A picture of the product must not go out of date.
- The operator runs the site without a developer.

## Decision

1. **Real views:** a scene that shows a Devagotchi screen draws it with the product's own components and example data. A screen that is not ours says whose it is.
2. **Real examples:** each command and its output is recorded from a real run, with its date.
3. **One idea a scene, in plain words.** It moves on by itself after three to four seconds, and a press takes over. It reads whole with no motion and no script.
4. **Honest:** what is not built is said to be coming and shows no screen; a comparison names its source.
5. **Made to be found:** every public page has its title, description, address, structured data and place in the sitemap. What is not public sits behind sign-in.
6. **Run from Cloud Admin** ([ADR 0040](../../ops/decisions/0040-a-business-value-is-an-input-in-cloud-admin-never-a-file-or-a-question.md)): pages, posts, guides, help and search settings.
7. **One site.** The hub serves it at `/` on every name ([ADR 0011](../../deployment/decisions/0011-paths-are-the-boundaries-names-are-aliases.md)); [ADR 0037](../../engine/decisions/0037-two-product-repositories-one-scaffold-and-a-workspace-with-one-working-checkout.md) says where its files are (proposed there).

## Considered options

1. **Screens drawn by hand.** Quick, and wrong at the next change. Tried on 2026-11-17; to be replaced.
2. **A video or pictures.** Heavy, out of date sooner, unread by search. The video was replaced on 2026-11-17.
3. **A separate site builder.** Good editing, but a second system, with no way to draw the product's own screens.
4. **The product's own components (chosen).**

## Consequences

- Good: when a screen changes, the site changes with it.
- Bad: each screen a scene shows has to be drawable without a database first.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `apps/hub/src/site/web/tests/discovery.rs` | exists | point 5 |
| a scene's screen compared with the product's | new (row 302) | points 1 and 2 |

## The work it creates

- Rows 71, 99, 200, 226, 302, 327 and 328 hold it.

## Accepted with

The operator approved real views, real examples and scenes kept with their own files on 2026-11-16 (the landing plan, "Risks and approved decisions"); his other words are quoted above. Written down at his request of 2026-12-25.

## Sources

- The three documents above, read 2026-12-25.
