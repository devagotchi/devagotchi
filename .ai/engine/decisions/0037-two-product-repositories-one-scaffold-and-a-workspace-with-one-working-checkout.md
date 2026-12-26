---
status: accepted
categories: [every]
decides: Two product repositories and one scaffold, `apps/`, `services/`, `platform/` and `devtool/`; the screens and the site foldered by who uses them; and a workspace with one working checkout, its clones for reading and its runtime apart.
date: 2026-12-25
---

# ADR 0037: Two product repositories, one scaffold, and a workspace with one working checkout

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". Earlier the same day: "I want it moved; I am in pre-release".

The pieces were decided in several places and never on one page: [ADR 0007](../../commercial/decisions/0007-core-and-enterprise-boundary.md)
names two repositories, [ADR 0021](0021-layers-and-domains-one-concept-one-domain-sub-domains-nest-with-the-same-role-files.md)'s
amendment groups the code by service, and nothing says how the screens, the site or the workspace
on the operator's computer are laid out. Read at main 068cf3e7:

- The hub, the services and the platform follow ADR 0021. The screens were moved the same day into
  `(ops)`, `(space)` and `(access)`; an agent chose those names and the operator has not confirmed them.
- The public site is in four places: `apps/hub/src/site` (the engine), `apps/site` (its words and
  settings), `apps/website` (a second site, in React) and `apps/turnkey-video`.
- The commercial repository lays its screens over the core's under the names the core had before
  the move, `(app)` and `(cloud)`.
- The workspace folder holds the working checkout, clones, the installed runtime, build output and
  loose files of the first weeks side by side.

## Decision drivers

- The operator finds the operations screens, the customer's and the site from the folder names alone.
- A service's code, its screens and its documents share one name (ADR 0034's categories).
- One place to work in, so no agent works in the wrong copy.

## Decision

1. **Two product repositories** (ADR 0007): the core, `devagotchi/devagotchi`, public; the commercial edition, `devagotchi/devagotchi-cloud`, private, laid over the core at a pinned commit. AgenticFF stays its own repository, a submodule at `services/agenticff` ([ADR 0005](../../agenticff/decisions/0005-agenticff-postgres-everywhere.md)). No other repository holds product code.
2. **One scaffold in the core** (ADR 0021, its amendment): `apps/` is what is built and run, `services/<category>/` a folder per category, `platform/` what every part stands on, `devtool/` the tools; inside the hub, `apps/hub/src/<category>/<domain>/`. Beside them only `deploy/`, `docs/`, `tests/` and the dot folders.
3. **The screens are foldered by who uses them**, in `apps/web/src/routes/`: `(ops)` for the people who run the service, `(space)` for the customer, `(access)` for signing in, signing up, claiming and joining. Phone and computer are the same screens in one shell ([ADR 0019](../../ui/decisions/0019-one-phone-shell-the-portal-with-the-assistant-as-one-surface.md)), so there is no phone folder.
4. **The public site has one engine and one folder of content**: `apps/hub/src/site` serves it and `apps/site` holds its words, settings and pictures. What `apps/website` has and the site lacks is folded into them, and that folder then goes. `apps/turnkey-video` makes media for the site and stays an app.
5. **The commercial edition uses the core's names**: its screens sit under `(ops)` and `(space)`, renamed in the commit that moves its pin past the core's move, never before.
6. **The workspace holds four things, apart:** one working checkout of `main`; `repos/`, clones for reading; `third-party/`, the pinned sources of [the third-party list](../../../docs/reference/third-party/README.md); and the installed runtime with its state. Build output is one folder per checkout. Nothing else sits at its top.

## Considered options

1. **One repository for both editions.** One place to look, but multi-tenancy would be public. Rejected by ADR 0007.
2. **A repository per service.** Clear edges, but every change to a contract becomes several releases, with one developer. Rejected for now: a crate per boundary gives the edge without it (ADR 0021).
3. **Folders per device** (`phone/`, `desktop/`). Two sets of screens to keep the same. Rejected by ADR 0019.
4. **This layout (chosen).** What exists, written down, with its unfinished parts named.

## Consequences

- Good: where a thing goes is one page, and a check can hold it.
- Bad: folding `apps/website` in and renaming the commercial screens are moves still to make.
- The workspace's loose files move or go only with the operator's yes.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `naming.layer-folders`, `docs.taxonomy` | exists | points 2 and 3: the groups, and each folder's one category |
| the commercial repository's build over the core | exists | point 5 |
| a review of the workspace's top folder | by hand | point 6 |

## The work it creates

- `apps/website` folded into the site, page by page (POA&M 330, step 4).
- The commercial screens renamed with the pin (POA&M 330, step 5).
- The workspace's loose files sorted (POA&M 330, step 3).

## Accepted with

The operator, 2026-12-25, told that this record waited for a yes or no: "why would i need to decide when we should be adopting proven mature patterns and structure".
The recommended answer is taken to each choice it held: the names `(ops)`, `(space)` and `(access)` stay, and
`apps/website` is folded into the one site. Deleting a loose file of his in the workspace is still asked first.

## Sources

- The two repositories and the workspace folder, read 2026-12-25; ADRs 0005, 0007, 0019, 0021 and 0034.
