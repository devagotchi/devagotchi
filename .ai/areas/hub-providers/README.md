# Providers, roles and platform foundations

The area card for `hub-providers`: what it governs and where its plans and decisions are. Read it before changing the code it governs; keep it short.

Governs: `engine/hub/src/providers/`, `engine/hub/src/authz/`, `engine/hub/src/dns/` (the service's own names at its DNS provider, P5).

How an integration with a vendor is built here (the entry, the one call, one trait per kind, the
conformance suite, the steps shown as they happen, the checklist for the next one):
[integration.md](../../patterns/integration.md).

<!-- bebop:generated begin: the lists below come from each document's front matter; do not edit them by hand -->

## Live

- [Platform foundations: one provider registry, full RBAC on Postgres, true telemetry](platform-foundations.md): plan, active, updated 2026-12-22

## Decisions

- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../../decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted

<!-- bebop:generated end -->
