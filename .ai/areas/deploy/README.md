# Deploying a hub

The area card for `deploy`: what it governs and where its plans and decisions are. Read it before changing the code it governs; keep it short.

Governs: `deploy/`.

<!-- bebop:generated begin: the lists below come from each document's front matter; do not edit them by hand -->

## Live

- [AI-operated deployment: any AI, pointed at the repository, sets up the server with its operator](ai-operated-deployment.md): plan, active, updated 2026-12-19
- [Updates the operator controls from Cloud Admin: channels, history, rollback, backups, alerts](operator-controlled-updates.md): plan, active, updated 2026-12-21

## Decisions

- [ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin](../../decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md): accepted
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](../../decisions/0011-paths-are-the-boundaries-names-are-aliases.md): accepted
- [ADR 0020: The built-in account returns, beside the person's own master account](../../decisions/0020-the-built-in-account-returns-beside-the-persons-master-account.md): accepted
- [ADR 0022: Configuration belongs to its domain: each domain owns its deploy-time section and registers its live settings, and `config/` only loads](../../decisions/0022-configuration-belongs-to-its-domain-and-config-only-loads.md): accepted

## Archive

Done, superseded and stale documents: [archive/deploy](../../archive/deploy/). Read one only when a live document points there.

<!-- bebop:generated end -->
