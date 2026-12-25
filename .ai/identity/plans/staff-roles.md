---
status: implemented
category: identity
type: plan
updated: 2026-12-25
---

# Staff roles: one account, the roles it holds

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-10: "if I have the role I should be able to be a customer
  and access the admin panel via a link that appears only for those with the proper role(s)";
  "if I am a staff member I should be able to view myself as a customer even". A hosted hub
  with password sign-in alone had no way to its operator page: the operator was the owner
  identity named in `--operators`, which needs a verified email or a linked sign-in.
- PR: increment 376
- Branch / baseline: `increment-376/staff-roles` from `main` at `076563a4`
- Objective: on a hosted hub, any account can hold a staff role, operator or staff, taken by
  spending a one-time role link while signed in; the role holder keeps their own space and
  sees the way to the staff pages, which nobody else sees.
- Non-goals: roles on a one-owner hub (its owner already has every page); a role per tenant or
  organisation (organisations have their own); a new UI framework for the operator pages.

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| S1 | `auth_roles` and `auth_role_links` (migration 0056); `identity::accounts::roles` (holders, issue, spend, remove, each on the home tenant's chain); the running hub's known roles (`HubConfig::know_roles`), loaded at start | none | `identity::accounts::roles::tests` on Postgres | done |
| S2 | `HubConfig::is_operator` counts the operator role; `is_staff`; the operator page for staff, changes for operators only ("only an operator can change this"); the hub's settings for operators; the account page's link for staff | S1 | `tenancy::web::tests::roles` | done |
| S3 | `/account/role#token` (kept across signing in or up by `/assets/role.js`), the Staff section with one-time links and taking a role away; `devagotchi hub role-link [--role]` | S1 | the same test, through the whole router | done |
| S4 | The compiler's warnings in the hub's library: items only tests use are compiled only for tests | none | `cargo check -p devagotchi-hub`: no warning | done |

## Risks and approved decisions

- A role link is a bearer secret for 15 minutes: only its SHA-256 is kept, it is spent once,
  it travels after `#` (never to a server log), and the page that shows it sends no referrer
  and is never cached. Taking a role needs a secured account.
- An operator can take any role away, their own included; the hub's owner stays operator.

## Delivery

Implementation: S1 to S4. Validation: the roles tests and the tenancy, settings, site, web,
identity and command-line tests on Postgres locally; CI is the full gate. Push and PR: this
increment. Main: not yet.
**DELIVERY INCOMPLETE: NOT MERGED TO MAIN**
