---
status: accepted
categories: [ops, identity, engine, connections]
decides: A provider is one file of data and a connected one is a row; permissions are `domain:action`, checked in Rust and in Postgres; and telemetry is OpenTelemetry, off until an endpoint is set.
date: 2026-12-25
---

# ADR 0039: A provider is data, permissions live in Postgres, and telemetry is OpenTelemetry

## Context and problem statement

The operator, 2026-12-25: "i should have my notes converted to clear ADRs and my scaffolding defined clearly". These three foundations were decided as D1 to D9 of
[platform foundations](../plans/platform-foundations.md) and are partly built. The operator, 2026-12-17:
"extend the proper folders and files where we have a provider catalog that will get reused cross site
and UI, email/sms provider, third party auth provider, full RBAC support where we have postgres fully
utilized and implemented and any tools we need to properly decide on for supporting a product like
this commercially, true telemetry".

Before it (that plan, 2026-12-17): five provider lists and no registry; six ways of checking who may do
a thing; no metrics, traces or error reports.

## Decision drivers

- One provider list for the hub, Cloud Admin, the site and the command line.
- A check missed in code must still not show another tenant's rows.
- The operator chooses where telemetry goes.

## Decision

1. **A provider is data:** one file per provider in `services/ops/providers`, `catalog/<kind>/<id>.json`, for `dns`, `email`, `sms`, `sign-in`, `payments` and `telemetry`. Each fact names the vendor's page and the date it was read (D1).
2. **What cannot be a field is an adapter**, one per provider behind one trait per kind (D2).
3. **A connected provider is a row** of `providers_accounts`, its secrets sealed and never shown again, every act on the audit chain (D3).
4. **Permissions are `domain:action` and roles are sets of them**, built-in and custom, checked once in Rust and once in Postgres by row-level security (D4, D5). [ADR 0027](0027-who-may-what-is-on-what-the-plan-includes-and-what-we-learn.md) keeps roles, flags and plans apart.
5. **Nobody gives what they do not hold:** a role is made, changed or given only by someone who holds every permission in it (D9).
6. **OpenTelemetry is the one telemetry standard:** traces, metrics and logs over OTLP, off unless an endpoint is set (D6).

## Considered options

1. **A list per feature**, as it was. Each new vendor is added in several places.
2. **An authorization service** (Cedar, OpenFGA, SpiceDB). Another service to run; role sets fit today. Looked at again if sharing between tenants grows.
3. **One vendor's telemetry SDK.** Ties every deployment to it.
4. **These (chosen)**, which the code already follows.

## Consequences

- Good: a provider is added in one reviewed file.
- Bad: every new endpoint needs a row in the permission table before its test passes.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| the catalog's schema test (`services/ops/providers`) | exists | point 1 |
| the permission matrix over HTTP and in Postgres (`apps/hub/src/identity/authz/matrix`) | exists | points 4 and 5 |

## The work it creates

- What is unbuilt stays in the plan's own rows and the work order.

## For the operator to decide

1. A referral link beside Cloudflare's entry, said openly to be one. A business choice his words did not make: proposed, for the operator to confirm or reverse.

## Accepted with

The operator, 2026-12-25, told that this record waited for a yes or no: "why would i need to decide when we should be adopting proven mature patterns and structure".
Points 1 to 6 are accepted as the code follows them. The vendors recommended first stay in the plan, since a vendor is a setting.

## Sources

- [Platform foundations](../plans/platform-foundations.md) D1 to D10, read 2026-12-25.
