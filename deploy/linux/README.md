# Devagotchi on a Linux server

`install-devagotchi.sh` puts the broker and the link on a Linux machine so AI reaches it through
a Devagotchi hub, the same way on every Linux machine (plan §11b, step 1), and
with `--role hub` puts the hub itself on a server (below). It is tested on Ubuntu 24.04 in CI,
on x86_64 and on 64-bit ARM (aarch64), and targets Debian 12 and 13 too. It picks the release
build from the machine (`--print-target` shows which); release binaries need glibc 2.35 or newer.
On a Mac it hands over to [`deploy/macos/install-devagotchi.sh`](../macos/install-devagotchi.sh)
(POSIX sh, LaunchAgents for the user, no system scope); the release publishes that one as
`install-devagotchi-macos.sh`, and the same one line and the hub's `/add` and `/join` lines
pick it on Darwin.

It has two scopes (free-edition plan, D2):

- **`--scope user`**, the default without root, **no sudo**: it installs for the user who runs
  it, as Desktop Commander's remote device does. The binary goes under
  `~/.local/share/devagotchi/versions/<version>/` (the user's own, so it can replace itself),
  with `~/.local/bin/devagotchi` pointing at it; the config and state in `~/.config/devagotchi`
  and `~/.local/state`. The broker and the link are the user's `systemd --user` units, which
  start with the computer: from boot when lingering is on (the installer turns it on with
  `loginctl enable-linger` where the system lets a user do that without root; otherwise they
  start at the user's login, and an administrator can turn lingering on once). With no systemd
  user manager (a container, WSL without systemd) they run in the background now, the
  installer says they do not start by themselves, and the same line starts them again. An
  update the hub asks for is applied by the user's own `devagotchi-update.path` unit.
- **`--scope system`**, the default as root, for servers: everything below. It needs systemd as
  init.

The hub's lines: `curl -fsSL <hub>/add/<name> | sh` (no code: the machine shows one, and its
person approves it on `<hub>/device` in the browser where they are signed in; the installer's
`--connect`), and `curl -fsSL <hub>/join/<code> | sh` (a one-time code, the user scope), which
with `| sudo sh` is the system scope.

| `--scope system` | |
|---|---|
| Account | a dedicated system account (default `devagotchi`, home `/var/lib/devagotchi`), no password, never root |
| Services | `devagotchi-broker` and `devagotchi-link` as that account's `systemd --user` units; lingering starts them at boot with nobody logged in |
| Binary | one `devagotchi` under `/opt/devagotchi/versions/<version>/`, root-owned 0755; `/opt/devagotchi/current` points at one. What runs as the account cannot replace it |
| Config | `~/.config/devagotchi/broker.json` (0600): the workspace and the executables the broker may start, detected once (`git`, `rg`, `python3`, `node`, `cargo`, `rustup`, `go`, `uv`) plus `--grant` paths; kept on every re-run |
| Network | nothing listens; the link dials out to the hub and reconnects by itself |

## Install, join a hub, upgrade, remove

```bash
sudo ./install-devagotchi.sh --version 0.1.0 --grant /usr/bin/journalctl   # release archives, sha256 checked
# on the hub host: devagotchi hub enroll --state-dir … --config … --device wi1   (prints a one-time code)
sudo ./install-devagotchi.sh --hub https://hub.example.com --device wi1 --enroll   # paste the code
# or, from "Add a machine" on the hub's /account page, one line that does all of the above:
#   curl -fsSL https://hub.example.com/join/dvg-… | sudo sh   (extra installer flags: | sudo sh -s -- --workspace /srv)
# the same for the user who runs it, no sudo (--scope user):
#   curl -fsSL https://hub.example.com/join/dvg-… | sh
#   curl -fsSL https://hub.example.com/add/laptop | sh        # no code: approve the one it shows on /device
./install-devagotchi.sh --uninstall                   # the user scope's, no sudo
sudo ./install-devagotchi.sh --version 0.1.1          # upgrade; --version 0.1.0 again rolls back
sudo ./install-devagotchi.sh --uninstall              # stops and removes the services; files stay
```

The code is read from stdin (a hidden prompt on a terminal) before anything else runs, and
reaches the link on its stdin: never an argument other users could list, a file or a log line.
`--bin-dir target/release` installs a local build instead of a release. `--exec-policy account`
writes a new broker config whose broker runs any command its account can (the `run` tool);
the hub's join line passes it.

A re-run restarts a service only when what it runs changed (a new version, its unit, the config,
a new enrollment): on the subtree and process-group supervision rungs a broker restart ends its
jobs. The link restarts after a crash; when the hub refuses the machine (revoked, unknown) the
link exits 2 and systemd leaves it down (`RestartPreventExitStatus=2`) instead of retrying.

Status and logs, as root:

```bash
sudo -u devagotchi XDG_RUNTIME_DIR=/run/user/$(id -u devagotchi) systemctl --user status devagotchi-broker devagotchi-link
journalctl _SYSTEMD_USER_UNIT=devagotchi-link.service -n 50
```

## The hub role: devagotchi.com, or any hub host

The same installer, `--role hub`, puts the hub on a server: the bastion agents reach at
`<public_url>/mcp`, machines dial into at `/link`, and the project boards live on
(`docs/agent-board.md`). The hub listens on loopback; Caddy terminates TLS in front of it and
fetches the certificate itself once DNS points at the host.

```bash
sudo env DEVAGOTCHI_HUB_STORAGE_URL=postgres://devagotchi@/devagotchi?host=/var/run/postgresql \
     ./install-devagotchi.sh --role hub --version 0.1.0 --public-url https://devagotchi.com \
     --board devagotchi --person jesse --agent claude-on-desktop --agent codex-on-laptop --caddy
sudo ./install-devagotchi.sh --role hub --agent gemini-on-wi1     # one more token, printed once
sudo ./install-devagotchi.sh --role hub --version 0.1.1            # upgrade; config, tokens, boards kept
```

| | |
|---|---|
| Service | `devagotchi-hub` as the account's `systemd --user` unit; `Restart=always`, lingering |
| Config | `~/.config/devagotchi/hub.json` (0600): `listen`, `public_url`, dev-token sign-in, `storage.url`, `brokers`, `boards`, `grants`. Written once; afterwards yours — a re-run prints the lines to add, and the hub restarts only when something it runs changed |
| Storage | The hub keeps its accounts and boards in Postgres ([ADR 0001](../../.ai/agenticff/decisions/0001-hosted-board-postgres-and-clickhouse.md)), which you run: the first `--role hub` run takes `DEVAGOTCHI_HUB_STORAGE_URL` from its environment (`sudo env …`, never the command line) and writes it as `storage.url`; a database holds one hub |
| Tokens | `~/.config/devagotchi/hub-tokens.json` (0600): `--person NAME` and `--agent NAME` mint a bearer token each, shown once and never logged; the hub reads the file on every request, so a new token needs no restart. A person may force-release and move tickets by hand; an agent never |
| Boards | `--board NAME` lists a board in the config, kept in the hub's Postgres and made on its first use, and grants it to every `--person` / `--agent` of the same run. No directory: a repository's agents reach it through the hub (`devagotchi board bind --hub`) |
| Edge | `--caddy` installs Caddy from the distribution when missing, writes `/etc/caddy/devagotchi-hub.caddy` (`<host> { reverse_proxy 127.0.0.1:8787 }`), imports it from the Caddyfile, validates and reloads. An `http://host:port` public URL serves plain HTTP (tests, loopback) |
| Machines | add `{ "name": "<device>", "link": true }` to `brokers` and a grant, restart the hub, `devagotchi hub enroll --state-dir ~/.local/state/devagotchi-hub --config <hub config> --device <device>` as the account, and run the machine role there with `--enroll` |

An agent's MCP config then points at `https://devagotchi.com/mcp` with its token as the bearer
token; `whoami` shows what it may reach, `board_prime` is where a session starts. Shippin
sign-in (`auth.mode` nomen/oidc, `web`) replaces dev tokens by editing the config; the installer
does not write those sections.

## Root steps (`--root-helper`)

`sudo ./install-devagotchi.sh --root-helper`, on a machine that joined a hub, adds the root
helper: a root service (`devagotchi-root-helper.service`) that runs one command as root when an
AI asked for it with `run` `as_root` and its person approved that exact command on the hub with
a passkey. It pins the hub's key, fetched over TLS from the hub's own URL (its fingerprint is
printed), and this machine's name; it runs a step only when the hub signed it for this machine,
within ten minutes of the approval, once. Each step is in `journalctl -u devagotchi-root-helper`.
`--remove-root-helper` takes it away (so does `--uninstall`). The hub's key changing means
running `--root-helper` again. Design: [.ai/machines/plans/root-steps.md](../../.ai/machines/plans/root-steps.md).

## What it does not do

Without `--root-helper` it grants no root. Root changes on a server go through gold-policy
(plan §11b, step 6), and the break-glass path is separate (step 7). If the account is in an
admin group the installer says so, because anything an AI runs through the broker can then use
it.

## Check

`deploy/linux/ci-install-check.sh` ran in CI until 2026-12-26 (no CI now, AGENTS.md) on a real systemd host, x86_64 and aarch64: the release build it picks matches the runner, install, a real operation
through the broker, recovery after `kill -9`, joining a hub with a piped code and a real
operation through the hub and the link, an upgrade that keeps the config and the enrollment,
recovery of the link, a revoke that leaves the link down with exit 2, the hub role on the same
host behind Caddy (a board initialised, tokens minted, a ticket created by the person and claimed
and completed by the agent through Caddy, a re-run that only mints a token), and uninstall.
