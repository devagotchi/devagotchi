# A self-hosted Devagotchi hub with Docker Compose

The hub, its own Postgres, and Caddy for TLS, from one command on any Linux box with Docker:

```bash
git clone https://github.com/devagotchi/devagotchi && cd devagotchi/deploy/compose
cp .env.example .env        # set DEVAGOTCHI_DOMAIN to the name that points at this box
docker compose up -d
```

Then claim it (ADR 0020): the hub hands out its claim link on this box, and the AI that ran the
install pastes it to you in the chat. Open it within the hour. First choose the password of the
hub's **built-in account** (username `admin`): it is the way back in if your own sign-in is ever
lost, and it is reset only from this box. Then, on the same page, make your **master account**
(your username, email, name and password): it owns the hub, and it is what you sign in with every
day. Neither needs a Google account or a mail server. A passkey is offered afterwards on your
Home and your account page, never required.

```bash
docker compose exec -T hub devagotchi hub claim-link --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json
#   https://<DEVAGOTCHI_DOMAIN>/claim#XXXX-XXXX-XXXX-XXXX-XXXX-XXXX
```

Until then, `https://<DEVAGOTCHI_DOMAIN>/` offers only the claim, and only the code in that link
claims it. The link lives one hour and works once: it is spent the moment the built-in account
is made. `claim-link` prints the live one again, or a fresh one once its hour is past (`--new`
for a fresh one now); each start of the hub prints the live link to its log too, for a platform
without a shell. Once the hub is claimed, `claim-link` prints nothing.

No shell needed when the link lapses: installed with `--owner-email you@example.com` and a mail
account (`--email-from`, or the catalog's SMTP entry: `devagotchi hub providers connect smtp`, then
`docker compose restart hub`), the claim page's "Email me a fresh claim link" mails a new one-hour
link to that address and to no other, beside the live ones (at most three; the first used ends the
rest; `claim-link --new` revokes them all), a few an hour (ADR 0020, amended 2026-12-23). Without either,
the page says which one it needs.

The way back from this box, never by email:

- `docker compose exec hub devagotchi hub owner --state-dir /var/lib/devagotchi --config
  /etc/devagotchi/hub.json` prints a one-time link that gives the master account (the hub's
  owner) a new sign-in: a passkey or a local email and password (`apps/hub/README.md`).
- `docker compose exec -T hub devagotchi hub builtin-password --password-stdin --state-dir
  /var/lib/devagotchi --config /etc/devagotchi/hub.json` sets a new password on the built-in
  account, read from standard input; every session of it ends.

AI clients connect to `https://<DEVAGOTCHI_DOMAIN>/mcp`: they register themselves, you approve
each one once while signed in, and the hub issues and checks their tokens itself
(`apps/hub/README.md`, "AI clients sign in with the hub itself"). From a terminal,
`devagotchi login --hub https://<DEVAGOTCHI_DOMAIN>` shows a link and a code; approve it on
the hub's `/device` page, signed in to your account, and the CLI (and `devagotchi mcp --hub`)
works as your account.

## Development acceptance

During development, test the self-hosted edition: one environment with its owner and local
users. Set `DEVAGOTCHI_HUB_TENANCY=single` explicitly in this deployment's `.env`; do not use
`multi` to make local users available. With the installer, pass `--tenancy single` explicitly:
reruns otherwise preserve a previous hosted setting. Keep existing data and accounts; do
not repurpose a populated multi-tenant deployment by simply flipping this setting. Use a
separate Compose project and volumes for the self-hosted development instance in that case.

Use an image built from the integrated `main` revision and record its resolved digest and
source commit. An image tagged `main` alone is not a record of which build was tested.
Development credentials are supplied by the operator for that instance. They are not image
defaults and are not committed in `.env.example`, Compose, source, logs or release assets.

On a fresh deployment, use the claim flow above: the built-in account's password, then the master
account. For an existing master account, `hub owner` prints a one-time link from the server; open
it to give that account a new sign-in through the normal account flow. To reset a known existing account from the
host, use `hub set-password --password-stdin` with its actual account ID. Do not put the
password in command arguments. `hub test-accounts` rotates both test accounts' passwords;
it is not an idempotent bootstrap command and is not run automatically at startup.

Record the following on the running self-hosted build:

1. `/healthz`, source SHA and image digest; deployment is in single mode with hub accounts.
2. Owner login, logout and login again; normal authentication remains enabled.
3. A second local user belongs to the same environment. Granted resources work; owner-only
   settings and ungranted resources are refused. Disabling the user removes its access.
4. Customer tenant provisioning, hosted operator and billing surfaces are unavailable,
   including their API and MCP paths, not merely hidden navigation.
5. Restart the containers without removing volumes. Credentials, users, grants, machines
   and boards remain; startup has not reset the password.
6. Link a machine and use a supported AI client against this hub, then exercise a board
   workflow from the desktop and phone.

The owner manages local users in **Hub settings ? Local users ? Manage users**: add an
email/password login, edit a name, disable access or reset a password. Users share this
environment; organization management stays unavailable. Disabling ends browser sessions
and OAuth connections and revokes API keys. Re-enabling requires fresh sign-in. Password
reset ends browser sessions and OAuth connections; API keys keep their separate lifecycle.
Give newly created or reset passwords to their users privately; the hub does not email them.

These are acceptance requirements. Build separation remains incomplete; the test-account
command alone does not satisfy them. Track
results in [release readiness](../../.ai/deployment/archive/v0.1-release-readiness.md#self-hosted-baseline-2026-11-20).

## Connect a GitHub issue repository to the shared board

After claiming the hub, set these optional JSON values in `.env` (examples are in
[.env.example](.env.example)):

```dotenv
DEVAGOTCHI_HUB_BOARDS='[{"project":"demo","dir":"/var/lib/devagotchi/unused-demo"}]'
DEVAGOTCHI_GITHUB_REPOSITORIES='[{"repository_id":123,"repository":"acme/demo","project":"demo"}]'
```

Replace `123` with GitHub's immutable numeric repository ID, not an issue number.
The `dir` field is required by the legacy configuration format but is not opened:
the hosted board, source mapping, delivery receipts, notes and analytics outbox use
the hub's Postgres. Do not change a repository's project mapping to migrate live work.
That requires an explicit migration; moving the config does not move its records.

Generate a random secret of at least 32 bytes and set `DEVAGOTCHI_GITHUB_WEBHOOK_SECRET`.
Keep `.env` owner-readable only and never put that secret in a repository or URL.
Set the same secret on a GitHub webhook with content type `application/json`, the
**Issues** event, and payload URL `https://YOUR_DOMAIN/webhooks/github/issues`.
Apply with `docker compose up -d hub`. A configured repository without a valid secret
stops startup rather than enabling unsigned ingress.
The installer also reads these variables from its environment or `--env-file` and
preserves existing values on a re-run, including an explicit JSON `[]` to disable a mapping.

The owner already has access. For another account, add
`DEVAGOTCHI_HUB_GRANTS='[{"subject":"ACCOUNT_SUBJECT","boards":["demo"]}]'`
using its `whoami` subject, not its email. Restart the hub to apply config changes.
The signature authenticates GitHub, not an account; reading or writing shared context
still requires the account's normal grant.

Open/edit/close/reopen events create or update one canonical ticket. Redelivery with
the same delivery ID and bytes does not create another effect. Older updates cannot
roll back source state; equal-time conflicting updates show reconciliation required.
GitHub closure never completes board work or releases an agent's lease.
The existing ticket page shows the source link/state and pending finalization.
There is not yet a reconciliation/finalization worker: pending means pending.

Clients use `board_issue_context` and `board_issue_checkpoint` on the existing MCP
connection. To point this checkout's CLI/native hooks at the same shared board:

```text
devagotchi login --hub https://YOUR_DOMAIN
devagotchi board bind --hub https://YOUR_DOMAIN --project demo --shared
devagotchi board hooks --for all
```

Merge the printed hook entries into the clients' existing config, preserving unrelated
hooks. Codex requires project trust and review of the exact definitions through `/hooks`;
do not bypass it. Client installation/real-client acceptance is still a release gate.
The native handler works without a POSIX shell; compatibility `.sh` launchers only
delegate to it. Keep `devagotchi` on the client's PATH.

GitHub expects a response within ten seconds. This ingress bounds the projection
transaction to eight seconds and acknowledges only after commit; a timeout or storage
failure returns a retryable 503. Check GitHub's delivery log and explicitly redeliver
failed deliveries using the original delivery identity. GitHub does not promise automatic
retry. See the [API and consistency contract](../../apps/hub/README.md#issue-context).

## On a server, kept current by itself

Before it, `preflight.sh` (run as the SSH user, changing nothing) says whether the server is ready:
root or passwordless sudo, the processor and system, Docker and Compose, ports 80 and 443 free,
the firewall, SSH by key, unattended updates, and the registry reachable, each as a `key=value`
line, then `preflight=ready` or `preflight=missing` ([the runbook](../SETUP.md), "The preflight
check"; a VM made from [`../cloud-init.yaml`](../cloud-init.yaml) is ready).

`install.sh` does the steps above on a Debian or Ubuntu server, and more: Docker from
Docker's repository if it is missing, `.env` from its flags (Postgres sized for the box), the
image pinned by digest, and two systemd timers:

- `devagotchi-hub-update.timer`, every 5 minutes, runs `update.sh`. When the track
  (`DEVAGOTCHI_TRACK`; the release channel, `:latest`, unless `--channel`, `--tag` or
  `--track` said otherwise) points at a new digest, it backs the database up,
  deploys that digest and keeps it only if `/healthz` answers healthy. Otherwise it goes back
  to the digest that ran before, which migrations allow (they add; an older hub opens a
  newer store), and never tries that digest again. What it did is in
  `journalctl -u devagotchi-hub-update`. The one exception is the tenant migration (0007):
  going back across it takes the backup made before that deploy (below).
- The deploy files come from GitHub with the image. Each image GitHub builds is labelled
  with its commit (`org.opencontainers.image.revision`); `update.sh` fetches `compose.yaml`,
  `update.sh` and `backup.sh` of that same commit from
  `raw.githubusercontent.com/<DEVAGOTCHI_REPO>/<commit>/deploy/compose/`, checks the new
  `compose.yaml` reads with this `.env`, and swaps them in with the image. If the hub is not
  healthy, the files that ran before go back with the image that ran before. When the
  commit's files cannot be fetched, the image is not deployed. `.env` records the commit in
  `DEVAGOTCHI_REVISION`. An image with no commit label (a local build) keeps the files here.
- `devagotchi-hub-backup.timer`, nightly, runs `backup.sh`: a `pg_dump` of the database and
  an archive of the state volume in `/var/backups/devagotchi-hub`, 14 days kept. Copy them
  off the host too.
- Postgres runs the official image with pgvector added (`pgvector/pgvector:pg<major>-bookworm`,
  pinned by digest; their one definition is `update.sh`'s, `POSTGRES_19` and `POSTGRES_18`), so
  the hub's database can search by meaning. A stack whose `.env` still names the stock image the
  project wrote before (`postgres:<major>-bookworm`, by its digest) is moved to the pgvector image
  of the same major once, as carefully as a deploy: the image pulled and the database backed up,
  `.env` changed, Postgres and the hub made again from it, and kept once the hub answers healthy
  and `/healthz` names pgvector (`store.extensions.vector.version`); else `.env` goes back and the
  move waits 6 hours. It is the same PostgreSQL, data directory and user with the extension's
  files added, so the data opens as it was (`tests/postgres_vector_in_place.sh` proves it in
  Docker). A pause holds it; an image of your own in `.env` is never changed. The hub adds the
  `vector` extension to its database itself, at each start, wherever the server has it; where it
  may not (a managed Postgres whose role cannot add it), it starts all the same and says why in
  `/healthz` and Cloud Admin › Settings › Database.

A self-hosted install follows the release channel: `ghcr.io/devagotchi/devagotchi:latest`.
`:latest` moves when a stable tag is published (a `v*` tag with no prerelease suffix). A
prerelease such as `v0.1.0-alpha.1` is published as `:0.1.0-alpha.1` and does not move
`:latest`. While no release is current (pre-release, 2026-11-20), every build of main moves
`:latest` too. The release channel still takes its compose files from the newest release tag,
so install with `--channel main` until the next release: it follows `:main` and main's files,
so every merge reaches that hub within minutes. `--track IMAGE` names an image outright.

The stack's own files (`compose.yaml`, `update.sh`, `backup.sh`) come from the same place as the
image, so they always match it: the newest release's tag for the release channel, the tag for
`--tag`, `main` for `--channel main` (`--ref` names another). `install.sh --print-ref` prints that
ref and installs nothing; `deploy/proxmox/hub-up.sh` pushes the files of the same ref.

ClickHouse is started with the stack and never waited for, so a sick ClickHouse cannot undo a
healthy deploy. The boards work without it and `/healthz` reports `analytics` as degraded.
On a stack where ClickHouse was never started (or stopped), start it from the stack's directory
with its own `.env`; the events waiting in Postgres go out once it answers:

```bash
docker compose up -d --wait --wait-timeout 120 clickhouse
docker compose ps clickhouse
```

A healthy container is not proof the export runs: `/healthz` (`analytics`, the pending count)
and `check.sh` are.

To restore a backup, on a stack `install.sh` made (on a new server, run `install.sh` first):

```bash
sudo ./backup.sh --restore /var/backups/devagotchi-hub/db-TIME.dump /var/backups/devagotchi-hub/state-TIME.tgz
docker compose exec hub devagotchi hub analytics-resend --config /etc/devagotchi/hub.json
```

The first line replaces the database and the state volume with the backup's, and anything
since is lost. The second refills ClickHouse.

```bash
sudo ./install.sh --domain hub.example.com                   # with this stack's Caddy
sudo ./install.sh --domain hub.example.com --edge external   # behind a proxy you run; it
                                                             # reaches the hub on --hub-bind:--hub-port
sudo ./install.sh --domain app.example.com --tenancy multi --hosts example.com
                                   # a hosted service on hosts of its own: the site at example.com,
                                   # the app at app., sign-in at auth., AI apps at mcp.example.com/mcp,
                                   # the API at api.; each needs a DNS record to this box
```

In a Proxmox VE container, `deploy/proxmox/hub-up.sh` runs it for you (`deploy/proxmox/README.md`).

### Updates from Cloud Admin

The operator steers the updater from Cloud Admin › Settings › Updates: the channel the hub
follows (`release`, `main`, or one pinned version), a pause, Update now, Roll back (to the image
that ran before; the one undone is not deployed again) and Back up now. The hub and the
updater share one folder and nothing else: `control/` beside `.env`, owned by the hub's user
(uid 65532, mode 0700), mounted into the hub at `/var/lib/devagotchi-updates`.

- `control/wish.json` is the hub's: the operator's choices, written whole and renamed into
  place. A systemd path unit, `devagotchi-hub-update.path`, runs `update.sh` as soon as it
  changes, so a choice acts within seconds (the timer still runs every 5 minutes). A wish that
  does not read is ignored; `journalctl -u devagotchi-hub-update` says why.
- `control/status.json` is the updater's, written at the end of every run: what runs and since
  when, what a roll back would return to, the channel's newest image and the commits between
  them (GitHub's compare), each update and rollback with its reason (the newest 50), and each
  backup with its sizes (the newest 20: `backup.sh` records every run, nightly or asked for).
  Its `checked_at` tells the hub the updater is alive.
- The channel picked is written to `.env` as `DEVAGOTCHI_TRACK` and `DEVAGOTCHI_CHANNEL`: the
  same image repository, with the tag the channel picks (`release` is `:latest`, `main` is
  `:main`, `tag` `vX.Y.Z` is `:X.Y.Z`). It wins over `install.sh --channel`, `--tag` and
  `--track` on a re-run, which says so: change it on the screen, or delete `control/wish.json`.
- A pause holds the image that runs, and an Update now waits for it to end; Roll back and Back
  up now still run. Rolling back to an image from before this screen brings back its deploy
  files, so the screen waits for the next newer image.
- `update.sh` reads and writes these with `jq`, which `install.sh` installs. A host installed
  before this needs nothing run by hand: the first `update.sh` an update brings makes or mends
  `control/` (refusing one that is a link), installs `jq` with `apt-get` when it is missing (a
  failure is tried again an hour later), and writes and enables the path unit beside the
  timer's service. Without the folder or `jq`, updates go on as before and the screen says the
  updater has not run.

The handshake, field by field: `.ai/deployment/plans/operator-controlled-updates.md`.

### Claiming a hosted service, and starting over

A hosted service (`--tenancy multi`) whose config names no operators is claimed in the browser
by whoever installed it. The install ends by printing its claim link:
1. Open the link.
2. Choose a password (or a passkey).
3. Give your username, name and email, or fill them from Google.

Whoever claims it runs it: Cloud Admin is in their menu, and from its Staff page they add the
people who help (staff see everything there; only an operator changes things).

The code in the link is only an installation formality: it proves you installed the hub, and it
works once. The installer asks the hub for it (`devagotchi hub claim-link`), and prints the
command that hands out a new one while nobody has claimed it.

```bash
sudo ./install.sh --domain app.example.com --tenancy multi --operators none   # hosted, claimed in the browser
sudo ./install.sh --reset app.example.com --operators none                    # start over, then claim it again
```

What `--reset` does:
- Takes a last backup (kept with the others) and then deletes the hub's data: its Postgres, its
  state and ClickHouse.
- Installs fresh and unclaimed, following the same image as before.
- Keeps the TLS certificates.

The domain you pass it must be the hub's own: that is the confirmation. `--operators none` clears
operators an earlier install set, so the hub can be claimed. A re-run that names no image keeps
the one the hub already follows.

### The hub's site

What the hub's pages say and look like (its name, copy, colours, pictures, the sign-in email
and the name AI clients see) is its site, a directory (`apps/hub/README.md`, "The site"):

```bash
sudo ./install.sh --domain hub.example.com --site /srv/hub-site    # install with it
sudo ./install.sh --site /srv/hub-site --site-only                 # later: the site alone
sudo ./install.sh --domain hub.example.com --no-site               # back to the built-in one
```

`--site DIR` copies DIR beside the live site, readable by the hub's unprivileged user, and
checks it with the hub image itself (`devagotchi hub check-site`). One that does not check
out is refused with what is wrong and where, and never reaches the hub. One that does goes
into `site/` under `--dir` (changed in place, so the running container sees it), and `.env`
names it in `DEVAGOTCHI_SITE_DIR`. A re-run without `--site` keeps it. `--site-only` puts a
site in place on a hub already installed and touches nothing else; `--no-site` goes back to
the site built into the image.

The hub follows the directory: edit a file in `site/` (or put a new site in with
`--site-only`) and it is served within a few seconds once it checks out, with no rebuild and
no restart. `docker compose up -d hub` applies it too, and picks up a changed
`DEVAGOTCHI_SITE_DIR`. A change that does not check out is refused: the hub keeps serving
the site it had and says why in `docker compose logs hub`.

### Rolling back across the tenant migration (0007)

Migration 0007 (increment 60) moves the hub's tables into the `devagotchi` schema, renames
them and puts each tenant's rows behind row-level security (`apps/hub/README.md`, "The
store"). It is the one migration that does not only add: a hub image from before it cannot
read the store after it. If the first image with 0007 is not healthy, `update.sh` puts the
image before it back, which then cannot start either. The journal says "nothing healthy to
roll back to". Restore the database from the backup `update.sh` took just before that
deploy, with the hub stopped:

```bash
cd /opt/devagotchi-hub
sudo systemctl stop devagotchi-hub-update.timer
docker compose stop hub
dump=$(ls -t /var/lib/devagotchi-hub-update/pre-deploy/db-*.dump | head -1)   # just before the deploy
docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi \
  -c 'DROP SCHEMA devagotchi CASCADE'
docker compose exec -T postgres pg_restore -h /var/run/postgresql -U devagotchi -d devagotchi \
  --clean --if-exists < "$dump"
docker compose up -d hub              # .env already names the image before (update.sh set it)
curl -fsS https://<DEVAGOTCHI_DOMAIN>/healthz
sudo systemctl start devagotchi-hub-update.timer
```

Dropping `devagotchi` first matters: `pg_restore --clean` removes only what the backup holds
(the tables before 0007, in `public`). The digest that failed stays in
`/var/lib/devagotchi-hub-update/bad` and is not tried again. The next image runs 0007 afresh
on the restored store. Anything written between the backup and the restore is lost: on a
deploy that never became healthy, that is at most the minutes it ran.

### A hosted hub, its operators and its sign-ins

```bash
sudo ./install.sh --domain app.example.com --rp-id example.com --tenancy multi \
  --operators email:you@example.com \
  --google --github --nomen https://id.example.com \
  --email-from "Devagotchi <sign-in@example.com>" \
  --env-file /root/hub-secrets.env
```

- `--tenancy multi` makes it a hosted hub: everyone who connects gets an account and a tenant
  of their own, and it is never claimed (`apps/hub/README.md`, "A hosted hub").
- `--operators` lists who operates it: `email:<verified address>`, or `<provider>:<subject>`
  (`google:`, `github:`, `nomen:`). Their sign-in is the hub's owner, with no claim. A
  one-owner hub with operators set is not claimed either.
- Your own account can run it instead, with nothing but email and password: sign up on the
  hub, then on the server run
  `docker compose exec hub devagotchi hub role-link --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json`
  and open the link it prints (15 minutes, once) while signed in. Your account page then leads
  to the operator page and the hub's settings; you keep your own space. More staff and
  operators come from the operator page's Staff section (`--role staff` makes a staff link
  here).
- `--google`, `--github`, `--nomen ISSUER` (OpenID Connect at the issuer you pass) and `--email-from ADDRESS`
  (sign-in links by email) turn on each way in. Their ids and secrets come from `--env-file`
  (KEY=VALUE lines, as the secret store writes them) or from the environment, and stay in
  `.env` (0600): `DEVAGOTCHI_GOOGLE_CLIENT_ID`/`_SECRET`, `DEVAGOTCHI_GITHUB_CLIENT_ID`/`_SECRET`,
  `DEVAGOTCHI_NOMEN_CLIENT_ID` (and `_SECRET` if its application has one),
  `DEVAGOTCHI_SMTP_URL` (`smtps://user@host:465` or `smtp://user@host:587`, never a password)
  and `DEVAGOTCHI_SMTP_PASSWORD`. A re-run keeps the values `.env` already has for any flag it
  is not given, including `--tenancy`, `--operators` and the sign-in providers. Passing
  `--google`, `--github` or `--nomen` replaces the provider list with the ones named that run.
  Each provider's redirect URI is `https://<domain>/auth/provider/<google|github|nomen>/callback`.
- `--trusted-proxies` lists the proxies whose `X-Forwarded-For` names the client (for the
  per-address limit on new accounts); by default private and loopback addresses, which is
  what Caddy on the compose network and an edge proxy on the host are.

### Mail: sign-in links and notices

The hub needs no mail server: it is claimed with the built-in account's password and the master
account, signs people in with a password or a passkey, and recovers from the server without one
(`devagotchi hub owner` for the master account, `devagotchi hub builtin-password` for the built-in
account). Mail adds sign-in links by email, the "you're in" notice a hosted
hub's tenant gets when let in, and, once built, approvals and recovery by email. Turn it on
after the hub is up, in this order:

1. Put the two values in the env file the secret store writes (never in a shell history):
   `DEVAGOTCHI_SMTP_URL=smtps://sign-in@smtp.example.com:465` and
   `DEVAGOTCHI_SMTP_PASSWORD=…`. `smtps://` is TLS from the first byte (port 465);
   `smtp://…:587` is STARTTLS, which the server must offer. The URL never carries the
   password; one with a password in it is refused. Without a user (`smtps://smtp.example.com`)
   the hub sends unauthenticated, which only a relay of your own should accept.
2. Re-run the installer with the sender: `sudo ./install.sh --domain … --email-from
   "Devagotchi <sign-in@example.com>" --env-file /root/hub-secrets.env` (the other flags as
   before; a re-run keeps what `.env` already holds). It writes `DEVAGOTCHI_HUB_EMAIL`, brings
   the hub up and then runs the hub's own check: connect, TLS, sign in, send nothing. A
   refusal is printed (the server's reply code or the step that failed, never the password)
   and does not stop the hub.
3. Read a check email yourself:

   ```bash
   cd /opt/devagotchi-hub && docker compose run --rm --no-deps -T hub \
     hub check-mail --config /etc/devagotchi/hub.json --to you@example.com
   ```

   It says plainly that it is a check, so nobody takes it for a sign-in link. Then
   `curl -fsS https://<DEVAGOTCHI_DOMAIN>/healthz` shows `"mail": {"configured": true, …,
   "last_send": {"ok": true, …}}`.
4. Sign out and use **Forgot password?** on `/auth/login`, which mails a sign-in link (the
   link appears only when mail is configured): five links per address an hour.

Examples of the URL: Google Workspace `smtps://you@example.com@smtp.gmail.com:465` with an
app password; Fastmail `smtps://you@fastmail.com@smtp.fastmail.com:465` with an app password;
your own Postfix `smtp://hub@mail.example.com:587` (STARTTLS, submission port). The `@` in a
user that is itself an address is fine: the hub splits at the last one.

A hub whose `.env` names a variable that is not set does not start, and says which
(`auth.email: DEVAGOTCHI_SMTP_URL is not set`): fix the env file and re-run the installer. A
mail server that is down later never marks the hub unhealthy; `/healthz` `mail.last_send`
shows the failure, and people keep signing in by password, passkey and provider.

## The image

GitHub builds the hub image from every commit that lands on `main` (and every release tag),
natively on x86_64 and ARM64, and publishes one multi-arch image to GHCR
(`.github/workflows/image.yml`, run by `release.yml` once the release builds are done): `:main` and `:sha-<commit>` for main, the version for every `v*` tag, and
`:latest` only for a stable tag (no prerelease suffix). Each carries a signed build-provenance attestation, so you can check
the image you pulled was built by this repository's workflow from a given commit:

```bash
gh attestation verify oci://ghcr.io/devagotchi/devagotchi:main --owner devagotchi
```

The image also carries the builds the hub hands to the machines that join it: the Linux and
Windows archives of the same commit, x86_64 and ARM64, and both installers, in
`/usr/share/devagotchi/downloads`. A hub from it serves them at `/dist` with nothing
configured, so the lines an AI gets from `machine_add` (`curl -fsSL <hub>/add/<name> | sh`,
or `irm <hub>/add/<name>.ps1 | iex` on Windows, approved on `<hub>/device`; and the server's
`curl -fsSL <hub>/join/<code> | sudo sh`) work on a fresh stack; `/healthz` names the
version under `downloads`. CI builds each arch, brings this stack up from it and joins a
machine with that line before anything is pushed.

Pin a commit with `DEVAGOTCHI_IMAGE=ghcr.io/devagotchi/devagotchi:sha-<commit>`, or build
from this checkout with `docker compose up --build` (such a build carries no builds to hand
out: `/join` is off until the hub's config names a directory of them).

## What runs

| Service | What it is | Reached from |
|---|---|---|
| `postgres` | Postgres with pgvector (`pgvector/pgvector`, the official image with the extension added, by digest): 19 for a new stack, the major a stack was installed with otherwise. The hub's store: accounts, passkeys, sessions, AI connections, and vectors for search by meaning | Nothing over the network: it has no network (`network_mode: none`) and listens on a Unix socket in a volume only the hub mounts. With no TCP port there is no password to keep. Data checksums are on. |
| `clickhouse` | ClickHouse 25.8, the board events for statistics (ADR 0001): the hub exports each event from its Postgres outbox, at least once, and ClickHouse keeps one row per event | The hub alone, on the compose network, as user `devagotchi` with the password `install.sh` made in `.env`; no published port |
| `hub` | The one `devagotchi` binary (D20), built by GitHub from a known commit; no shell, runs as `nonroot` with no capabilities and no privilege escalation, writing only to its state volume | Caddy, on the compose network |
| `caddy` | TLS for every name the hub lists, each space's address and domain, and the server's IP address, on its first visit (on-demand, behind the hub's `/tls/ask`); certificates from Let's Encrypt (the IP's short-lived), names under `localhost` on Caddy's own CA | Ports 80 and 443 (and 443/udp for HTTP/3) |

State lives in named volumes: `postgres-data` (the database), `clickhouse-data` (the
statistics), `hub-state` (the hub's keys and machine enrolments), `caddy-data`
(certificates). Back up `postgres-data` and `hub-state` (`backup.sh` does, nightly).
ClickHouse holds nothing Postgres does not: after a restore, or with an empty
`clickhouse-data`, send every event again and ClickHouse keeps one row per event:

```bash
docker compose exec hub devagotchi hub analytics-resend --config /etc/devagotchi/hub.json
```

While ClickHouse is down the boards work as before; the events wait in Postgres and
`/healthz` reports `analytics` with `degraded: true`, how many wait (`pending`) and since
when (`oldest_pending_secs`). The hub sends them when ClickHouse is back. A board's
statistics are `GET /api/v1/projects/{project}/stats?days=30` (or
`/api/v1/orgs/{org}/projects/{project}/stats`) for anyone who reads the board.

## Settings

Everything is in `.env`; each has a default (`.env.example` lists them).

| Variable | Default | |
|---|---|---|
| `DEVAGOTCHI_DOMAIN` | (required) | The name the hub is reached at; Caddy gets its certificate for it. `localhost` works for a try-out, with Caddy's own certificate. |
| `DEVAGOTCHI_PUBLIC_URL` | `https://<DEVAGOTCHI_DOMAIN>` | The URL clients use, when it differs (another port, another proxy in front). Passkeys and AI clients are bound to it. |
| `DEVAGOTCHI_HUB_HOSTS` | `null` | The hub's names for its parts (`apps/hub/src/engine/config/hosts/mod.rs`): `{"site":…,"auth":…,"mcp":…,"api":…,"ops":…}`, any names, the app at `DEVAGOTCHI_DOMAIN`; where the hub's list of names starts (ADR 0011). `install.sh --hosts SITE` writes it (`DEVAGOTCHI_HOSTS_SITE`), with `DEVAGOTCHI_RP_ID` the site's domain. |
| `DEVAGOTCHI_HUB_PUBLIC_IPV4` | (no line) | The server's public IPv4 address: every host's A record points there, and the hub keeps them at its DNS provider (`apps/hub/src/deployment/dns`). `install.sh --ip ADDRESS` sets it; `--ip none` clears it (an empty line). No line means never set: `install.sh` (a first install without `--ip`) and each `update.sh` run find it only when certain (the site's name, else `DEVAGOTCHI_DOMAIN`, resolves to exactly one public address of this server's own interfaces), write it and make the hub again, kept once it answers healthy; otherwise it stays unset and the reason is logged (behind NAT or a proxy, give it with `--ip`). An address or an empty line is never changed. |
| `DEVAGOTCHI_HUB_PUBLIC_IPV6` | (empty) | Its public IPv6 address, for an AAAA record beside each A record: `install.sh --ipv6` only, never found. |
| `DEVAGOTCHI_HUB_EDGE` | `caddy:443` | The edge the hub checks its own names through (`apps/hub/src/deployment/hosts/proof`): this stack's Caddy. |
| `DEVAGOTCHI_HUB_RESOLVERS` | (the container's) | The DNS resolvers a space's domain is checked with, comma separated (`1.1.1.1,9.9.9.9:53`). |
| `DEVAGOTCHI_IMAGE` | `ghcr.io/devagotchi/devagotchi:latest` | The hub image. `install.sh` writes a digest pin. `docker compose up --build` builds it from this checkout instead. |
| `DEVAGOTCHI_HTTP_PORT`, `DEVAGOTCHI_HTTPS_PORT` | `80`, `443` | Where Caddy listens on the host. |
| `DEVAGOTCHI_PG_SHARED_BUFFERS` | `256MB` | About a quarter of the box's RAM. |
| `DEVAGOTCHI_PG_EFFECTIVE_CACHE_SIZE` | `768MB` | About three quarters of the box's RAM. |
| `DEVAGOTCHI_PG_MAX_CONNECTIONS` | `50` | Each hub instance holds up to 16. |
| `DEVAGOTCHI_PG_SLOW_MS` | `500` | Statements slower than this are logged. |
| `DEVAGOTCHI_HUB_TENANCY` | `single` | `multi` for a hosted hub. |
| `DEVAGOTCHI_HUB_OPERATORS` | (none) | Who operates the hub, comma separated. |
| `DEVAGOTCHI_HUB_ANALYTICS` | `on` | A hosted hub counts visits to its public pages and its accounts' milestones for its operator page, itself: no cookie, no script, nothing third-party. `off` stops it; `install.sh --analytics off` writes it. |
| `DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS` | `90` | Days raw visits are kept before only daily totals remain; `install.sh --analytics-retention-days N`. |
| `DEVAGOTCHI_HUB_PROVIDERS` | `[]` | The sign-in providers, JSON as `auth.providers` takes it; `install.sh` writes it from `--google`, `--github`, `--nomen`. |
| `DEVAGOTCHI_HUB_EMAIL` | `null` | The email link's mail server, JSON as `auth.email` takes it; `install.sh` writes it from `--email-from`. |
| `DEVAGOTCHI_HUB_TRUSTED_PROXIES` | private and loopback | JSON list of addresses or CIDR ranges. |
| `DEVAGOTCHI_GOOGLE_CLIENT_ID` … `DEVAGOTCHI_SMTP_PASSWORD` | (none) | The providers' ids and secrets, from the secret store. |
| `DEVAGOTCHI_SITE_DIR` | (none: the built-in site) | The hub's site directory on this host, mounted read-only; `install.sh --site` sets it. |
| `DEVAGOTCHI_CLICKHOUSE_PASSWORD` | made by `install.sh` | The stack's ClickHouse password, made once and kept in `.env`. |
| `DEVAGOTCHI_CLICKHOUSE_URL` | `http://clickhouse:8123` | Another ClickHouse instead of the stack's, with its own password above. |
| `DEVAGOTCHI_CLICKHOUSE_IMAGE` | `clickhouse/clickhouse-server:25.8@sha256:…` | The ClickHouse image, pinned by digest. |

### Names, paths and certificates (ADR 0011)

Every part answers under its path on every name the hub answers to, the server's IP address
included: the site at `/`, the app at `/app` (and `/home`, `/machines`, ...), sign-in at `/auth`,
the AI address at `/mcp`, the API at `/api`, Cloud Admin at `/ops`. The names are one list the
hub keeps (Cloud Admin › Settings › Domains, `apps/hub/src/deployment/hosts`): `DEVAGOTCHI_DOMAIN`,
`DEVAGOTCHI_HUB_HOSTS` and the public address start it at every start (a name missing from it is
written again, so an install keeps its names), and the operator adds any other name there, any
ending, with the part it serves at its root. A part's requests are sent to its own name only once
the hub has proven that name (its certificate one a browser trusts, its DNS here when the address
is known). It checks every name half a minute after it starts and every ten minutes, through this
stack's Caddy (`DEVAGOTCHI_HUB_EDGE`, `caddy:443`), so a router that does not loop the public
address back does not matter. Sessions are each name's own (`__Host-` cookies).

Caddy holds no list of names. Every name gets its certificate on its first visit (on-demand TLS):
a TLS handshake for it makes Caddy ask `http://hub:8787/tls/ask?domain=<name>` first, and it asks
the certificate authority only when the hub answers 200, which it does for a name on its list
whose DNS does not point elsewhere, for a space's live domain and for a live space's address under
the spaces' suffix (both below). The hub answers the first two from memory and the third with one
lookup, at most 50 questions a second (429 past that), so a name nobody holds costs next to nothing.
Every certificate comes from Let's Encrypt: its usual one, else its short-lived one (the
`shortlived` profile, 160 hours, renewed by Caddy), the only kind it issues for an IP address
(generally available since 2026-01-15). The server's IP address (`DEVAGOTCHI_HUB_PUBLIC_IPV4`) is
served so: a browser on the IP sends no name, so Caddy takes the IP as the name (`default_sni`)
and asks for it on demand like any other, and the hub says yes for the server's public address on
its list (POA&M 108). Nothing falls back to Caddy's own CA: in this policy a fallback would also
replace a trusted certificate whenever one renewal failed. Where Let's Encrypt cannot certify the
IP (a private or loopback address, or none set, when loopback stands in), the hub says no and the
handshake fails at once: Chrome shows "This site can't provide a secure connection"
(`ERR_SSL_PROTOCOL_ERROR`), not a certificate warning; use a name. Names under `localhost` (a stack
on this machine) get Caddy's own CA, still only once the hub says yes.
Passkeys work only on the relying party's domain and the names under it: on the IP, sign in with
a password (or the claim).

A stack installed before this had `DEVAGOTCHI_CADDY_SITES` and `DEVAGOTCHI_CUSTOM_DOMAINS` in
`.env`; nothing reads them now, and the next `update.sh` run takes them out, once.

### Each space's own address (hosted hubs)

On a hosted hub every space answers at an address of its own the moment it is made:
`<name>.hub.example.com`, a friendly random name (`quiet-falcon-17`), and the owner's own space
at their username too (`ada.hub.example.com`; a username for other plans is ADR 0027's
entitlement). Its AI address is `https://<name>.hub.example.com/mcp`, whose discovery names that
address and whose tokens are good there alone. The suffix is `DEVAGOTCHI_HUB_TENANCY_DOMAINS`
(the hub's `tenancy.domains`, comma separated): `install.sh` writes `hub.<the install's domain>`
for a hosted hub (`hub.<SITE>` with `--hosts`), `--tenancy-domains` names others or `none`, a
re-run keeps it, and `update.sh` writes the default once on a hosted stack installed before it.

Each suffix needs one DNS record, the wildcard `*.hub.example.com` to the server's address, which
`devagotchi hub dns status` lists (role `spaces`) and `dns fix` sets at the provider the operator
connected, as Cloud Admin › Settings › DNS does. Each space's name then gets its own certificate
on its first visit, once `/tls/ask` says it is a live space's address; no other name under the
suffix gets one (not the suffix itself, not a name nobody holds). Let's Encrypt issues at most 50
new certificates a week per registered domain, which it reads from the Public Suffix List: until the
suffix is on that list, every space's first certificate counts against the install's own domain
(its override form is the way past that; the list refuses entries made to get around it). Put the
suffix on the Public Suffix List once, for what the list is for (`deploy/SETUP.md`, step 9): browsers
then keep every space's cookies and storage its own, apart from its neighbours' and the service's.

### A space's own domain (hosted hubs)

A space on a hosted hub can bring its own domain (`/account/address`;
`apps/hub/src/commercial/tenancy/address`). The hub gives it two records to set, a TXT record at
`_hub-verify.<domain>` with a token of the space's own and an A record (an AAAA too when
`DEVAGOTCHI_HUB_PUBLIC_IPV6` is set) to `DEVAGOTCHI_HUB_PUBLIC_IPV4`, checks both in DNS, and makes
the domain the space's only when both check out. Without `DEVAGOTCHI_HUB_PUBLIC_IPV4` no space can
add one.

Its certificate comes on demand as above, once the hub's `/tls/ask` says it is a space's live
domain (the live domains are read again every minute). A domain that is removed gets no new
certificate; the one Caddy has stays in `caddy-data` until it expires.

`update.sh` holds the one definition of the product's hosts for `--hosts` (`site_hub_hosts`) and
of finding the public address (`derive_public_ipv4`); `install.sh` calls them. On a stack
installed before the public address joined `.env` (2026-12-21), each run, before any container
starts, writes it only when certain, makes the hub again from `.env`, and keeps it only once the
hub answers healthy. Otherwise `.env` goes back as it was and the run fails, with why, in
`status.json`; the same change is tried again 6 hours later. No `install.sh` run by hand.

The defaults suit a 2 GB box. The hub's own settings (token lifetimes, the claim code's, limits) go in its config,
`configs.hub` in `compose.yaml` (`apps/hub/README.md`).

The hub's site is the directory `DEVAGOTCHI_SITE_DIR` names, mounted read-only; with it
unset, the empty `site/` beside `compose.yaml` stands in and the hub serves the site built
into the image ("The hub's site", above).

## Checking it

```bash
docker compose ps                                   # all healthy or running (the hub's own healthcheck asks /readyz)
curl -fsS https://<DEVAGOTCHI_DOMAIN>/healthz       # the hub answers
docker compose logs hub | grep "ready"              # "devagotchi hub ready: … auth hub accounts"
curl -fsS https://<DEVAGOTCHI_DOMAIN>/ | grep -o "Claim this hub\|Get started\|Sign in" | head -1
curl -fsS https://<DEVAGOTCHI_DOMAIN>/healthz | grep -o '"mail":{[^}]*}'   # with --email-from: configured, last send
docker compose run --rm --no-deps -T hub hub check-mail --config /etc/devagotchi/hub.json --to you@example.com
```

CI brings this stack up on every change (`hub (compose)` in `.github/workflows/ci.yml`) and
checks the hub answers through Caddy, keeps its tables in this Postgres, and is claimed with
the code from its log; `e2e` claims a fresh hub in Chromium with a virtual passkey
(`tests/claim_browser.py`).
