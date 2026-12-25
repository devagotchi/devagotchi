---
status: active
category: deployment
type: plan
updated: 2026-12-23
---

# Updates the operator controls from Cloud Admin: channels, history, rollback, backups, alerts

- Work order: POA&M item 93 (with 04 and 05), Sprint 0.
- Governs: `deploy/compose/` (the host's updater, backups, installer, compose file),
  `apps/hub/src/deployment/updates/` (new domain), `apps/web/src/routes/(cloud)/cloud/settings/updates/`, and the
  commercial edition's release workflow (`devagotchi/devagotchi-cloud`).
- Decisions: [ADR 0010](../decisions/0010-devagotchi-com-follows-main-while-channels-are-built.md)
  (devagotchi.com stays on `main` until the operator moves it; the channels are built and the
  operator owns them).
- Objective: from Cloud Admin › Settings › Updates, the operator sees which channel the hub
  follows, what it runs, what changed, every update and rollback with its reason, and the
  backups; and changes the channel, pauses updates, updates now, rolls back, and takes a backup.
  A rollback or a failed backup reaches the operator's phone.
- Non-goals: a staging server (the operator adds one when leaving ADR 0010's exception);
  machines' own updates (they have theirs, `machines.auto_update`); the Linux host installer's
  link-driven update (`deploy/linux/`), which keeps its own path.

## The handshake (the contract every milestone builds on)

The updater runs on the host as root (`deploy/compose/update.sh`, a systemd timer every 5
minutes); the hub runs in its container as `nonroot` (uid 65532). They share one folder and
nothing else: on the host `<dir>/control/` (owned 65532, mode 0700), bind-mounted into the hub at
`/var/lib/devagotchi-updates`. A file is written whole and renamed into place, never edited.

- **`wish.json`, written by the hub** (the operator's choices; absent means "as installed"):
  `{"channel": "release"|"main"|"tag", "tag": "v0.2.0"|null, "paused": false,
  "update_now": "<nonce>"|null, "roll_back": "<nonce>"|null, "backup_now": "<nonce>"|null,
  "by": "<account id>", "at": <unix seconds>}`. A nonce asks once; the updater answers it in
  `status.json`'s `done`.
- **`status.json`, written by the updater at the end of every run:**
  `{"checked_at": <unix>, "track": "<image:tag>", "channel": "...", "tag": ...,
  "paused": bool, "running": {"digest", "revision", "since"},
  "newest": {"digest", "revision"}|null, "previous": {"digest", "revision"}|null,
  "last": {"at", "outcome", "digest", "revision",
  "reason"}, "done": {"update_now", "roll_back", "backup_now"},
  "history": [{"at", "outcome", "digest", "revision", "reason"}] (newest first, 50),
  "backups": [{"at", "ok", "db_bytes", "state_bytes", "reason"}] (newest first, 20),
  "notes": [{"revision", "title"}] (what `newest` changes over `running`, 50 at most)}`.
  `outcome` is `deployed`, `unchanged`, `rolled_back`, `failed` or `paused`.
  - A `digest` is `sha256:…`; a `revision` the 40-hex commit, or null when the image's label
    names none. `newest` is null when it is what runs; `previous` is what a roll back would
    deploy now: going back in the `deployed` log from the running image, the first other image
    not marked bad (null when there is none).
  - `channel` is `release`, `main` or `tag` (with `tag` its `vX.Y.Z`), read from the track;
    `track` when the track names an image outright (another tag, or a digest).
  - An event's `digest`/`revision` is the image it is about: what deployed; for
    `rolled_back`, the image it **returned to**, its `reason` naming the image undone and why
    (`undid sha256:… (rev 1a2b3c4): asked by the operator`, or `…: the hub did not answer
    healthy`); for `failed`, what was tried; for `unchanged` and `paused`, what runs.
    `history` keeps the runs that did something: not a quiet `unchanged`, and not an entry that
    repeats the newest one but for its time (a failure that persists, a pause that holds).
  - `done` holds the newest nonce of each ask the updater answered. A pause holds updates:
    an `update_now` waits until it ends; `roll_back` and `backup_now` still run.
- The channel picks the tag of the image repository `.env`'s `DEVAGOTCHI_TRACK` already names:
  `release` is `:latest` (moves only on a stable release), `main` is `:main`, `tag` is `:X.Y.Z`.
  A rollback deploys the digest that ran before (`deployed` log) and marks the current one bad.
- The hub knows the updater is alive from `checked_at`: older than 15 minutes, Cloud Admin says
  the updater has not run since then. No `control/` folder: updates are managed elsewhere, and the
  screen says so instead of offering controls.

## Milestones

| Id | Milestone | Depends on | Evidence that closes it | State |
|---|---|---|---|---|
| U1 | The updater keeps the handshake: `install.sh` makes `control/` and the bind mount, `update.sh` reads `wish.json` (channel, pause, update now, roll back, back up now) and writes `status.json` with history, backups and notes (GitHub's compare of the two revisions), `backup.sh` records each backup; a `.path` unit runs the updater as soon as `wish.json` changes | none | `tests/deploy_scripts.sh` drives each wish on a real stack and reads `status.json` back | built; proven on the real stack 2026-12-21 (CI `hub (deploy scripts)` on 4ea311f7, every check) |
| U2 | The hub's `updates` domain: typed endpoints `updates_get`, `updates_set` (channel, tag, paused), `updates_act` (update now, roll back, back up now), read with `service:read`, changed with `service:manage`, each change on the audit chain; a new rollback, failure or failed backup becomes an operator alert (push, and `operator_alerts` in `/healthz`) | U1's contract | HTTP tests over a control folder in a temp dir: every refusal, the wish written, the status read, the alert raised once | built 2026-12-21 (`apps/hub/src/deployment/updates/`: `service.rs`, `store.rs`, routes in `http.rs`, alerts in `/healthz` and pushed; its tests in `updates/tests/`); the end-to-end proof waits on U1 and U6 |
| U3 | Cloud Admin › Settings › Updates: the channel (Select), pause (Switch), Update now, Roll back (a confirm that names the version it returns to), Back up now, the running version and what changed, the history as a timeline, the backups; "managed elsewhere" and "the updater has not run since" states | U2 | the page's stories and tests for each state; seen at 390 px and on a computer | built 2026-12-21; seen at 390 px and on a computer: pending |
| U4 | The commercial edition's release channel: a tag `vX.Y.Z` on `devagotchi/devagotchi-cloud` builds `:X.Y.Z` and moves `:latest`, with a GitHub release whose notes are the commits since the last tag; core's release likewise | none | a release cut, `:latest` moved, its notes on GitHub and in `status.json` | built 2026-12-21 in devagotchi-cloud cb01d8a (its main path ran green); a real tag: pending |
| U5 | Backups proven: the nightly backup and Back up now recorded; a restore performed on a scratch stack from a real backup | U1 | the restore's log and a hub answering with the restored data | pending |
| U6 | On devagotchi.com: the screen shows `main` with its history; a pause holds an update; Back up now runs; a forced bad image rolls back and the alert reaches the operator's phone | U1 to U3 | the operator sees each on the server | pending |

## Progress

- 2026-12-21: ADR 0010 written from the operator's words; this plan and its handshake; POA&M 93.
- 2026-12-21: U1 built in `deploy/compose/` (`install.sh`: `control/`, jq, the `.path` unit;
  `compose.yaml`: the mount and `DEVAGOTCHI_UPDATES_DIR`; `update.sh`: every wish, `status.json`
  with `previous`; `backup.sh`: its record), and `tests/deploy_scripts.sh` drives each wish on
  the real stack and holds `status.json` to the contract. Run here: `bash -n`, `shellcheck -S
  warning` (clean), and a harness of `update.sh`'s functions and whole runs against stand-ins
  for docker and curl (Debian, jq 1.7): all pass. Not run yet: `tests/deploy_scripts.sh` itself
  (CI's `hub (deploy scripts)`, nightly or by hand), and the `.path` unit (no test runs systemd).
- 2026-12-21: U2 built. The hub finds the control folder (`DEVAGOTCHI_UPDATES_DIR`, else
  `/var/lib/devagotchi-updates`, used while it is a folder), reads `status.json` leniently (a field
  or entry of the wrong shape is left out, a file that does not read is as if absent), merges each
  change into `wish.json` (a new nonce per act, staged in the folder, put on the home tenant's audit
  chain as `updates.changed` / `updates.<act>`, then renamed into place), and answers
  `roll_back_to` from the report's new `previous` (`{"digest", "revision"}|null`, the version before
  what runs, bad ones skipped); a `rolled_back` event's digest is the version it returned to.
  Every minute it reads the report: a rollback, failed update or failed backup that is the newest
  stands in `/healthz`'s `operator_alerts` (reported, not counted) and is pushed once to the owner
  and `service:manage` holders, remembered in `<state>/updates-alerted.json` across restarts.
- 2026-12-21: an update brings the handshake to servers installed before it (devagotchi.com)
  with no `install.sh` re-run: `update.sh` mends `control/`, installs `jq` and writes the path
  unit itself (one definition, which `install.sh` now calls). `tests/deploy_scripts.sh` runs
  that upgrade on the real stack behind stand-ins (a root-owned `control/`, no jq on PATH, a
  systemd directory of its own) and refuses a linked `control/`; the harness adds a missing
  folder, a file for one, and a failed `apt-get`. Run here: `bash -n`, `shellcheck -S warning`
  (clean), the harness (all pass). Not run: `tests/deploy_scripts.sh` (CI); a real systemd.

- 2026-12-21: U3 built: Cloud Admin › Settings › Updates (`apps/web/src/routes/(cloud)/cloud/settings/updates/`)
  and ColdLight's `Timeline`; the rollback dialog names `roll_back_to`, and Roll back waits while
  there is nothing to return to. 596 UI tests, build and Storybook pass, against fixtures.
- 2026-12-21: U4 built in `devagotchi/devagotchi-cloud` (cb01d8a): a tag `vX.Y.Z` builds `:X.Y.Z`,
  moves `:latest` only for the newest stable, and makes a GitHub release whose notes are the
  commits since the last tag (and core's, when its pin moved); a push to main runs as before
  (verified green). Found on the way, open: core's `:latest` still moves on every main build (an
  operator exception of 2026-11-20, "drop when the next release is cut"); `install.sh --channel`
  names core's image, so a hosted hub follows `--track <cloud image>:latest`; a release image
  still reports channel `main` in `/healthz` (`DEVAGOTCHI_BUILD=main-…`).

- 2026-12-21: on devagotchi.com. The commercial edition (devagotchi-cloud 549d581, core e985f43c)
  lists Updates in its own Settings menu, which replaces core's; its image deployed and
  `/healthz` reports `main-e985f43`, `ok`, `operator_alerts: []`; signed out, `/api/v1/updates`
  answers `sign_in_required` (back to Settings › Updates) and the page answers 200. The updater
  that deployed it (425ae38's) swapped in the new compose.yaml, so the hub has the control mount;
  the new update.sh mends the folder and writes `status.json` on its next run. Not seen yet: the
  screen with the live report, which needs the owner signed in (after the claim).

- 2026-12-21: devagotchi.com's `.env` predates `ops.` (b95c934d, POA&M 55a): no certificate for
  `ops.devagotchi.com`, and the hub does not route it. `update.sh` now holds the hosts' one
  definition (`site_caddy_sites`, `site_hub_hosts`; `install.sh` calls it) and, at the start of
  each run, adds what an older `.env` lacks (names added by hand kept; a stack without
  `DEVAGOTCHI_HOSTS_SITE` untouched), makes the hub and Caddy again with `--force-recreate`
  (their configs come from `.env`), and keeps it only once the hub is healthy and each new name
  answers through Caddy with a certificate; else `.env` goes back, the run fails with why, and the
  same change waits 6 hours. `tests/deploy_scripts.sh` runs that upgrade on the real stack (its
  `.env` stripped of `ops.`, then `/cloud` on the app sent to `ops.` once the run made the hub
  again). Run here: `bash -n`, `shellcheck -S warning` (clean), the harness (32 checks, all
  pass). Not run: `tests/deploy_scripts.sh` (CI); the certificate check against a real Caddy and
  ACME (the test stack's edge is external).

- 2026-12-21: U1 proven. CI's real-stack test (`tests/deploy_scripts.sh`, as root, on 4ea311f7)
  passed every check: install, control/ and status.json, the upgrade from a stack installed before
  it, each wish (pause, channel, update now, roll back, back up now, the tag channel, one that does
  not read), backup and restore, and ops. added to a stack installed before it. On the way it found
  and fixed three: an install re-run left the hub and Caddy on their old config (cdbad5f6); the
  test shared a project name with other jobs' leftover volumes (bf1e35a9); a backup from a folder
  with no stack backed up whichever stack compose found by name (4ea311f7).

- 2026-12-21: devagotchi.com's `.env` predates `DEVAGOTCHI_HUB_PUBLIC_IPV4` (POA&M 96, c6cab96b),
  so the DNS screen would have no address. `update.sh` holds the one definition of finding it
  (`derive_public_ipv4`: the site's name, else the app's, resolves with `getent ahostsv4` to exactly
  one address of this server's own interfaces, `ip -4 addr` global scope, and it is public: not RFC
  1918, loopback, link-local, CGNAT, multicast or reserved), which `install.sh` uses on a first
  install without `--ip` (saying what it found, or why not). Each run, beside the hosts mend, a
  `.env` with no line gets it when certain: written, the hub alone made again, kept once healthy,
  in `status.json`'s history; else `.env` goes back and the same address waits 6 hours. In `.env`,
  no line is never set, an empty one cleared (`--ip none`): both that and an address are left
  alone, so `install.sh` now writes no line when nothing was given or found. IPv6 is never found.
  `tests/deploy_scripts.sh`: on the CI stack (names that resolve nowhere) none is written and why
  is said; behind stand-ins for `getent` and `ip`, the real hub made again with it and healthy;
  a cleared one left alone. The harness adds an address elsewhere, a private one, one of two, and
  the rollback (38 checks, all pass). Run here: `bash -n`, `shellcheck -S warning` (clean). Not
  run: `tests/deploy_scripts.sh` (CI); a server whose name truly resolves to its own interface.

- 2026-12-23: the hub image no longer needs the macOS builds on main (POA&M 04, task 0.5).
  That day GitHub's hosted macOS runners picked jobs up late or never: Release 51282265808
  (9b1995ca) had its macOS builds at 10:24 UTC, 95 minutes after Windows, and its macOS
  install-check was never picked up; in 51343137155 (f7f77d75) `x86_64-apple-darwin` got no
  runner and was cancelled after 15 minutes. `custom-hub-image` needed both halves of the
  matrix, so such a commit published no image, follow-core had no `sha-` image to pin, and
  devagotchi.com stayed behind for hours. Now: release.yml's `custom-hub-image` runs when
  `plan` and the Linux and Windows builds succeed, whatever the macOS half did (`always()` and
  explicit results; a tag still needs every build); image.yml stages whichever archives the run
  made; `deploy/scripts/stage-downloads.sh` requires Linux and Windows, takes macOS when present, and
  writes each missing Mac archive to the downloads' `MISSING` with the release page
  (`$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/releases/latest`), saying so in one log line. The hub
  reads `MISSING` (`machines/downloads.rs`): a Mac that runs the `/join/<code>` or `/add` line is
  told "this hub's build X has no Mac download, so nothing was installed; get one for your Mac
  from <page>" before anything downloads; `/dist/<that archive>` answers 404 with the same;
  `/healthz` lists it under `downloads.missing`; and a Mac already joined is not asked to update
  to that build (by hand it is told why; the hourly round passes it by), so its person is not
  told every hour that an update failed. `tests/compose_join.py` accepts seven files with the two
  Mac archives listed as missing. The GitHub release itself (`build-global-artifacts`,
  installers, install-check, `host`, `announce`) still waits for macOS, and `--release` staging
  still requires all six. The hosted edition's trigger (image.yml `hosted`) already followed the
  image's own publish, not the whole Release; only its comment changed. Still open for item 04:
  when the macOS runners do start but late, the image still waits for them to end (9b1995ca's
  95 minutes); and the image is built on GitHub's runners, not the operator's.

## Decision log

- 2026-12-23: the image waits for the macOS half to end rather than not waiting at all, so an
  image carries the Mac builds whenever they succeed (a Mac joining devagotchi.com gets its own
  build in the usual case) and lacks them only when that half failed or was never picked up. Not
  waiting would leave almost every image without them, as the macOS builds finish last. The
  release page, not a guessed download, is what a Mac is sent to: it is where a release's Mac
  installer is, and the hub writes nothing it was not given.

- 2026-12-21: a shared folder, not an HTTP call from the updater to the hub: it works while the hub
  is unhealthy (the moment a rollback matters most), adds no route reachable through the edge
  proxy, and needs no token.
- 2026-12-21: the updater is root and the folder the hub's: it copies `wish.json` out without
  following a link, writes `status.json` as a new file it gives the hub's user and renames into
  place, and keeps its own records (the answered nonces, the history, the backups) where only
  root writes. A wish written while a run goes on starts one more run when it ends.
- 2026-12-21: `update.sh` needs `jq` for the handshake. Existing servers (devagotchi.com) get
  everything from the update itself, with no `install.sh` re-run: each run, before any
  container starts, makes or mends `control/` (65532, 0700; a link or a file is refused),
  installs `jq` with `apt-get` when it is missing (a failure retried after an hour), and writes
  and enables `devagotchi-hub-update.path` when the timer's service for this stack is there
  and it is not. `update.sh` holds the one definition of the folder and the unit;
  `install.sh` calls it. Without the folder or `jq` the updates go on as before.

## Outcome

Filled when it is done.
