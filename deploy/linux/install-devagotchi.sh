#!/usr/bin/env bash
# install-devagotchi.sh: Devagotchi on a Linux server, reached by AI through a hub.
#
# Role machine (default): the broker (owns this machine's jobs) and the link (one outbound
# connection to the hub). Nothing listens on the network. Two scopes:
#   --scope user (the default without root; no sudo): for the user who runs it, binaries in
#     ~/.local/share/devagotchi (devagotchi on ~/.local/bin), the services as systemd user
#     units that start with the computer (at boot when lingering is on, which loginctl turns
#     on without root where the system allows it; otherwise at the user's login). With no
#     systemd user manager (a container, WSL without systemd) they run in the background now
#     and the installer says they do not start by themselves.
#   --scope system (the default as root, for servers): systemd user services of a dedicated
#     non-root account, started at boot by lingering, its binaries root's.
# Role hub (system scope only): the hub itself (the bastion: /mcp for agents, /link for
# machines, the project boards), listening on loopback behind Caddy for TLS. The services
# never run as root.
#
#   ./install-devagotchi.sh --version 0.1.0 --hub https://hub.example.com --device lab --connect   # no sudo
#   sudo ./install-devagotchi.sh --version 0.1.0                  # from a GitHub release (sha256 checked)
#   sudo ./install-devagotchi.sh --bin-dir ./target/release       # from a local build
#   sudo ./install-devagotchi.sh --hub https://hub.example.com --device wi1 --enroll < code
#   sudo ./install-devagotchi.sh --exec-policy account ...       # the broker runs commands as its account
#   sudo ./install-devagotchi.sh --developer ...                 # also print the local MCP command
#   sudo env DEVAGOTCHI_HUB_STORAGE_URL=postgres://devagotchi@/devagotchi?host=/var/run/postgresql \
#        ./install-devagotchi.sh --role hub --version 0.1.0 --public-url https://devagotchi.com \
#        --auth-config ./auth.json --person 395290028818825218 --board devagotchi --caddy
#   sudo env DEVAGOTCHI_HUB_STORAGE_URL=… ./install-devagotchi.sh --role hub --public-url http://127.0.0.1:8787 --person jesse --agent claude   # dev tokens: tests only
#   sudo ./install-devagotchi.sh --root-helper                   # root steps: see below
#   sudo ./install-devagotchi.sh --uninstall                     # ./install-devagotchi.sh --uninstall: the user scope's
#   ./install-devagotchi.sh --print-target                       # the release build this machine takes
#
# The one line (free-edition D8), this script as a release asset, with no arguments:
#   curl -fsSL https://github.com/devagotchi/devagotchi/releases/latest/download/install-devagotchi.sh | sh
# installs that release for the user who runs it (no sudo), starts the broker now and with the
# computer, and runs `devagotchi setup` for every AI client it finds. The release's copy knows
# its own version (RELEASE below, set by deploy/scripts/stage-downloads.sh --release), fetches the
# archive for this machine from the same release and checks it against the release's
# SHA256SUMS. DEVAGOTCHI_DOWNLOAD_URL replaces the release's download address (tests).
#
# --root-helper (system scope, a machine that has joined a hub): root steps. A root service
# that runs a command as root only when the hub this machine joined signed it, after its person
# approved that exact command with a passkey; for this machine, once. It pins the hub's key, read
# here over TLS from the hub's own URL, and prints its fingerprint. --remove-root-helper takes
# it away. Plan: .ai/machines/archive/root-steps.md.
#
# --connect joins with no code: the machine shows a code and the hub's /device page, its
# person approves it there in the browser where they are signed in, and the link enrolls with
# the join code the hub then issues their account (`devagotchi link connect`).
# A hub keeps its accounts and boards in Postgres (ADR 0001): the first --role hub run
# takes the database's URL from DEVAGOTCHI_HUB_STORAGE_URL in its environment (never the
# command line, which other users can read) and writes it into hub.json (0600) as
# "storage.url"; a re-run keeps what hub.json holds. Postgres itself is yours to run.
# --auth-config is a JSON file with the hub's "auth" object (mode nomen or oidc; see
# apps/hub/README.md) and, for nomen, "owner"; --person/--agent are then account IDs, let
# in by grant. Without it the hub runs on dev tokens, minted for each --person/--agent and
# printed once — for tests only, so --public-url must be loopback http (plan D21).
# The one-time enrollment code (from `devagotchi hub enroll --device NAME`) is read from stdin,
# never from the command line, and reaches the link on its stdin. Re-running upgrades the
# binaries and keeps the config and the enrollment. Binaries live in <prefix>/versions/<version>
# (root-owned in the system scope); <prefix>/current points at one of them, so a rollback is one
# re-run with the previous --version. Releases exist for x86_64 and aarch64 (64-bit ARM).
# shellcheck disable=SC2016  # the `sh -c '...'` scripts take their arguments as $1 and $2
# The release this copy belongs to: empty in the repository; the version on a release's copy.
RELEASE=''
# `curl … | sh`: sh may be dash, which cannot run the rest of this file, and a script read from
# a pipe is no file the self-update can keep. So this much is POSIX sh: a file of this script
# runs again under bash; one that came through a pipe fetches its release's own copy, checks it
# against SHA256SUMS and runs that.
# On a Mac the one line is the same: this part hands it to the macOS installer (POSIX sh,
# LaunchAgents; deploy/macos), the file beside this one in a checkout, else this release's own
# install-devagotchi-macos.sh, fetched and checked against the release's SHA256SUMS.
if [ "$(uname -s 2>/dev/null)" = Darwin ]; then
    piped=0
    if [ ! -f "$0" ] || case ${0##*/} in sh|bash|dash|zsh|ksh|-sh|-bash|-zsh) true ;; *) false ;; esac; then piped=1; fi
    if [ -z "$RELEASE" ]; then
        mac=${0%/*}/../macos/install-devagotchi.sh
        if [ $piped = 0 ] && [ -f "$mac" ]; then exec sh "$mac" "$@"; fi
        echo "install-devagotchi: on a Mac, run deploy/macos/install-devagotchi.sh" >&2
        exit 1
    fi
    for tool in curl shasum mktemp; do
        command -v "$tool" >/dev/null 2>&1 || { echo "install-devagotchi: needs $tool" >&2; exit 1; }
    done
    base=${DEVAGOTCHI_DOWNLOAD_URL:-https://github.com/devagotchi/devagotchi/releases/download/v$RELEASE}
    proto='=https'
    case $base in http://127.0.0.1[:/]*|http://localhost[:/]*) proto='=http,https' ;; esac
    fetched=$(mktemp -d) || exit 1
    if ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/install-devagotchi-macos.sh" "$base/install-devagotchi-macos.sh" \
        || ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/SHA256SUMS" "$base/SHA256SUMS"; then
        rm -rf "$fetched"
        echo "install-devagotchi: could not download the macOS installer of $RELEASE from $base" >&2
        exit 1
    fi
    want=$(awk '$2 == "install-devagotchi-macos.sh" || $2 == "*install-devagotchi-macos.sh" { print $1 }' "$fetched/SHA256SUMS")
    got=$(shasum -a 256 "$fetched/install-devagotchi-macos.sh" | cut -d' ' -f1)
    if [ -z "$want" ] || [ "$want" != "$got" ]; then
        rm -rf "$fetched"
        echo "install-devagotchi: the macOS installer from $base does not match its SHA256SUMS; nothing installed" >&2
        exit 1
    fi
    # Through a pipe, stdin is this script's own text: the installer reads from the terminal.
    input=/dev/stdin
    if [ $piped = 1 ]; then
        if (exec </dev/tty) 2>/dev/null; then input=/dev/tty; else input=/dev/null; fi
    fi
    sh "$fetched/install-devagotchi-macos.sh" "$@" <"$input"
    status=$?
    rm -rf "$fetched"
    exit "$status"
fi
if [ -z "${BASH_VERSION:-}" ] || [ ! -f "$0" ] || case ${0##*/} in sh|bash|dash|ash|ksh|-sh|-bash) true ;; *) false ;; esac; then
    if [ -f "$0" ] && ! { case ${0##*/} in sh|bash|dash|ash|ksh|-sh|-bash) true ;; *) false ;; esac; }; then
        command -v bash >/dev/null 2>&1 || { echo "install-devagotchi: needs bash" >&2; exit 1; }
        exec bash "$0" "$@"
    fi
    [ -n "$RELEASE" ] || { echo "install-devagotchi: save this script as a file and run it with bash" >&2; exit 1; }
    for tool in bash curl sha256sum mktemp; do
        command -v "$tool" >/dev/null 2>&1 || { echo "install-devagotchi: needs $tool" >&2; exit 1; }
    done
    base=${DEVAGOTCHI_DOWNLOAD_URL:-https://github.com/devagotchi/devagotchi/releases/download/v$RELEASE}
    proto='=https'
    case $base in http://127.0.0.1[:/]*|http://localhost[:/]*) proto='=http,https' ;; esac
    fetched=$(mktemp -d) || exit 1
    if ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/install-devagotchi.sh" "$base/install-devagotchi.sh" \
        || ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/SHA256SUMS" "$base/SHA256SUMS"; then
        rm -rf "$fetched"
        echo "install-devagotchi: could not download the installer of $RELEASE from $base" >&2
        exit 1
    fi
    if ! (cd "$fetched" && grep '[ *]install-devagotchi\.sh$' SHA256SUMS | sha256sum -c --status -); then
        rm -rf "$fetched"
        echo "install-devagotchi: the installer from $base does not match its SHA256SUMS; nothing installed" >&2
        exit 1
    fi
    # The pipe is this script's own text: the installer reads from the terminal, if any.
    if (exec </dev/tty) 2>/dev/null; then input=/dev/tty; else input=/dev/null; fi
    bash "$fetched/install-devagotchi.sh" "$@" <"$input"
    status=$?
    rm -rf "$fetched"
    exit "$status"
fi
set -euo pipefail
umask 022
# No arguments: the one line, for a person (setup at the end).
ONE_LINE=0
[ $# -gt 0 ] || ONE_LINE=1

REPO=devagotchi/devagotchi
# The release build for this machine: the kernel's architecture, and a 64-bit userland (a
# 32-bit ARM system on a 64-bit kernel reports aarch64 but cannot run aarch64 binaries).
case $(uname -m) in
    x86_64|amd64) TARGET=x86_64-unknown-linux-gnu ;;
    aarch64|arm64) TARGET=aarch64-unknown-linux-gnu ;;
    *) TARGET='' ;;
esac
[ "$(getconf LONG_BIT 2>/dev/null || echo 64)" = 64 ] || TARGET=''
PREFIX=/opt/devagotchi
ACCOUNT=devagotchi
ACCOUNT_HOME=/var/lib/devagotchi
VERSION='' BIN_DIR='' ARTIFACT_DIR='' WORKSPACE='' HUB='' DEVICE='' ENROLL=0 DEVELOPER=0 UNINSTALL=0 EXEC_POLICY=''
SCOPE='' CONNECT=0 USER_GIVEN=0 PREFIX_GIVEN=0
APPLY_UPDATE=0 SELF=$(readlink -f "$0") ROOT_HELPER=0
ROLE=machine PUBLIC_URL='' LISTEN=127.0.0.1:8787 CADDY=0 AUTH_CONFIG=''
GRANTS=() BOARDS=() PEOPLE=() AGENTS=()

die() { echo "install-devagotchi: $*" >&2; exit 1; }
step() { printf '\n==> %s\n' "$*"; }
usage() { sed -n '2,/^# shellcheck/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; }
need_target() {
    [ -n "$TARGET" ] || die "no Devagotchi release for this machine ($(uname -m), $(getconf LONG_BIT 2>/dev/null || echo '?')-bit userland); releases cover 64-bit x86_64 and aarch64. Build it here and use --bin-dir"
}

while [ $# -gt 0 ]; do
    case $1 in
        --version) VERSION=${2:?--version needs a value}; shift 2 ;;
        --bin-dir) BIN_DIR=${2:?--bin-dir needs a value}; shift 2 ;;
        --artifact-dir) ARTIFACT_DIR=${2:?--artifact-dir needs a value}; shift 2 ;;
        --prefix) PREFIX=${2:?--prefix needs a value}; PREFIX_GIVEN=1; shift 2 ;;
        --user) ACCOUNT=${2:?--user needs a value}; USER_GIVEN=1; shift 2 ;;
        --scope) SCOPE=${2:?--scope needs user or system}; shift 2 ;;
        --connect) CONNECT=1; shift ;;
        --home) ACCOUNT_HOME=${2:?--home needs a value}; shift 2 ;;
        --workspace) WORKSPACE=${2:?--workspace needs a value}; shift 2 ;;
        --grant) GRANTS+=("${2:?--grant needs a value}"); shift 2 ;;
        --hub) HUB=${2:?--hub needs a value}; shift 2 ;;
        --device) DEVICE=${2:?--device needs a value}; shift 2 ;;
        --enroll) ENROLL=1; shift ;;
        --developer) DEVELOPER=1; shift ;;
        --exec-policy) EXEC_POLICY=${2:?--exec-policy needs granted or account}; shift 2 ;;
        --uninstall) UNINSTALL=1; shift ;;
        --root-helper) ROOT_HELPER=1; shift ;;
        --remove-root-helper) ROOT_HELPER=remove; shift ;;
        --apply-update) APPLY_UPDATE=1; shift ;;  # devagotchi-update.service only
        --repo) REPO=${2:?--repo needs a value}; shift 2 ;;
        --role) ROLE=${2:?--role needs machine or hub}; shift 2 ;;
        --public-url) PUBLIC_URL=${2:?--public-url needs a value}; shift 2 ;;
        --listen) LISTEN=${2:?--listen needs host:port}; shift 2 ;;
        --board) BOARDS+=("${2:?--board needs a project NAME}"); shift 2 ;;
        --person) PEOPLE+=("${2:?--person needs a name}"); shift 2 ;;
        --agent) AGENTS+=("${2:?--agent needs a name}"); shift 2 ;;
        --caddy) CADDY=1; shift ;;
        --auth-config) AUTH_CONFIG=${2:?--auth-config needs a file}; shift 2 ;;
        --print-target) need_target; echo "$TARGET"; exit 0 ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown option $1 (see --help)" ;;
    esac
done

# ------------------------------------------------------------------ preconditions
# The system scope (a dedicated account, root's binaries, from boot) needs root; the user
# scope (this user's home, no sudo) is what runs without it.
if [ -z "$SCOPE" ]; then
    if [ "$(id -u)" = 0 ]; then SCOPE=system; else SCOPE=user; fi
fi
case $SCOPE in user|system) ;; *) die "--scope must be user or system" ;; esac
if [ "$SCOPE" = system ]; then
    [ "$(id -u)" = 0 ] || die "--scope system installs for a dedicated account and needs root (sudo); without sudo, --scope user installs for you"
    [ -d /run/systemd/system ] || die "systemd is not running as init here; this installer needs it"
    for tool in runuser loginctl systemctl getent install; do
        command -v "$tool" >/dev/null || die "missing $tool"
    done
    case $ACCOUNT in root|'') die "--user must be a dedicated non-root account" ;; esac
    [[ $ACCOUNT =~ ^[a-z_][a-z0-9_-]{0,31}$ ]] || die "--user $ACCOUNT is not a valid account name"
else
    [ "$ROLE" = machine ] || die "--role hub installs system-wide: run it as root (--scope system)"
    [ $USER_GIVEN = 0 ] || die "--user names the dedicated account of --scope system; --scope user installs for $(id -un)"
    ACCOUNT=$(id -un)
    { [ -n "${HOME:-}" ] && [ -d "$HOME" ]; } || die "--scope user installs into HOME, which is not set to a directory"
    case $HOME in /*) ;; *) die "HOME must be absolute" ;; esac
    [ $PREFIX_GIVEN = 1 ] || PREFIX=$HOME/.local/share/devagotchi
    command -v install >/dev/null || die "missing install"
fi
case $PREFIX in /*) ;; *) die "--prefix must be absolute" ;; esac
[[ $PREFIX =~ ^/[A-Za-z0-9._/-]+$ ]] || die "--prefix may hold only letters, digits and ._-/ (it goes into unit files)"
[ -z "$DEVICE" ] || [[ $DEVICE =~ ^[a-z0-9][a-z0-9-]{0,62}$ ]] || die "--device must be [a-z0-9][a-z0-9-]{0,62}, the broker name in the hub config"
[ $ENROLL = 0 ] || { [ -n "$HUB" ] && [ -n "$DEVICE" ]; } || die "--enroll needs --hub and --device"
[ $CONNECT = 0 ] || { [ -n "$HUB" ] && [ -n "$DEVICE" ]; } || die "--connect needs --hub and --device"
[ $ENROLL = 0 ] || [ $CONNECT = 0 ] || die "--enroll joins with a code, --connect with an approval: give one"
[ -z "$VERSION" ] || [[ $VERSION =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || die "--version $VERSION is not a version"
case $ROLE in machine|hub) ;; *) die "--role must be machine or hub" ;; esac
case $EXEC_POLICY in ''|granted|account) ;; *) die "--exec-policy must be granted or account" ;; esac
# The one line's broker runs what its user can, as `devagotchi start`'s and the hub's /add
# line's do (a new config only; an existing broker.json is kept).
[ $ONE_LINE = 0 ] || EXEC_POLICY=account
if [ "$ROLE" = hub ]; then
    { [ -z "$HUB$DEVICE" ] && [ $ENROLL = 0 ] && [ $CONNECT = 0 ]; } || die "--hub, --device, --enroll and --connect belong to the machine role"
    [ -z "$PUBLIC_URL" ] || [[ $PUBLIC_URL =~ ^https?://[A-Za-z0-9.-]+(:[0-9]+)?$ ]] \
        || die "--public-url must be https://host or http://host:port, with no path"
    [[ $LISTEN =~ ^[]A-Za-z0-9.:[-]+:[0-9]+$ ]] || die "--listen must be host:port"
    for name in "${BOARDS[@]}"; do
        [[ $name =~ ^[a-z0-9][a-z0-9-]{0,62}$ ]] || die "--board $name: a project name is [a-z0-9][a-z0-9-]{0,62} (the board is in the hub's Postgres; there is no directory to give)"
    done
    for name in "${PEOPLE[@]}" "${AGENTS[@]}"; do
        [[ $name =~ ^[^[:space:][:cntrl:]\"\\]{1,256}$ ]] || die "--person/--agent $name: no spaces, quotes or control characters"
    done
    if [ -n "$AUTH_CONFIG" ]; then
        [ -r "$AUTH_CONFIG" ] || die "--auth-config $AUTH_CONFIG: cannot read it"
        command -v python3 >/dev/null || die "--auth-config needs python3 to check and embed the file"
        AUTH_MODE=$(python3 -c 'import json,sys; a=json.load(open(sys.argv[1])); print(a["auth"]["mode"])' "$AUTH_CONFIG" 2>/dev/null) \
            || die "--auth-config $AUTH_CONFIG: not JSON with an \"auth\" object that has a \"mode\""
        case $AUTH_MODE in nomen|oidc) ;; *) die "--auth-config: auth.mode must be nomen or oidc (dev tokens are minted by --person/--agent, for tests only)" ;; esac
    elif [ -n "$PUBLIC_URL" ] && [[ ! $PUBLIC_URL =~ ^http://(127\.0\.0\.1|localhost|\[::1\])(:[0-9]+)?$ ]]; then
        # Plan D21: dev tokens are for tests; the hub itself refuses to start with them at an
        # address people reach, so say so here, before anything is written.
        die "a hub at $PUBLIC_URL signs people in with Nomen or an OpenID Connect issuer: pass --auth-config FILE (dev tokens from --person/--agent are for tests only, with --public-url http://127.0.0.1:PORT)"
    fi
else
    { [ -z "$PUBLIC_URL" ] && [ ${#BOARDS[@]} = 0 ] && [ ${#PEOPLE[@]} = 0 ] && [ ${#AGENTS[@]} = 0 ] && [ $CADDY = 0 ] && [ -z "$AUTH_CONFIG" ]; } \
        || die "--public-url, --board, --person, --agent, --auth-config and --caddy belong to --role hub"
fi

uid_of() { getent passwd "$ACCOUNT" | cut -d: -f3; }
home_of() { getent passwd "$ACCOUNT" | cut -d: -f6; }
UNITS=(devagotchi-link.service devagotchi-broker.service devagotchi-hub.service)

# Everything that writes into the account's home runs as that account, so root never follows
# a link the account could have planted there. From /, so a working directory the account
# cannot read never trips a command.
as_user() {
    local uid; uid=$(uid_of)
    runuser -u "$ACCOUNT" -- env -i HOME="$(home_of)" USER="$ACCOUNT" LOGNAME="$ACCOUNT" \
        PATH=/usr/local/bin:/usr/bin:/bin XDG_RUNTIME_DIR="/run/user/$uid" \
        DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" sh -c 'cd / && exec "$@"' sh "$@"
}
user_systemctl() { as_user systemctl --user "$@"; }
if [ "$SCOPE" = user ]; then
    # Everything already runs as this user, in their own environment (the user manager's bus
    # included), from / as the system scope does.
    uid_of() { id -u; }
    home_of() { printf '%s\n' "$HOME"; }
    as_user() { (cd / && "$@"); }
    user_systemctl() { systemctl --user "$@"; }
fi
# install(1): root's ownership in the system scope, the user's own in the user scope.
own_install() {
    if [ "$SCOPE" = system ]; then install -o root -g root "$@"; else install "$@"; fi
}
# The user scope with no systemd user manager runs the broker and the link in the background:
# start_background NAME LOG COMMAND... (its pid kept in RUN_DIR), stop_background NAME.
RUN_DIR=${HOME:-/nonexistent}/.local/state/devagotchi-run
stop_background() {
    local pidfile="$RUN_DIR/$1.pid" pid
    [ -f "$pidfile" ] || return 0
    pid=$(cat "$pidfile")
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null && grep -qa devagotchi "/proc/$pid/cmdline" 2>/dev/null; then
        kill "$pid" 2>/dev/null || true
        for _ in $(seq 1 20); do kill -0 "$pid" 2>/dev/null || break; sleep 0.5; done
    fi
    rm -f "$pidfile"
}
start_background() {
    local name=$1 log=$2; shift 2
    stop_background "$name"
    (umask 077; mkdir -p "$RUN_DIR")
    nohup "$@" >>"$log" 2>&1 </dev/null &
    echo $! > "$RUN_DIR/$name.pid"
}
user_manager_answers() { systemctl --user show-environment >/dev/null 2>&1; }
# write_as_user PATH MODE < content: atomic replace, as the account.
write_as_user() {
    as_user sh -c 'umask 077; mkdir -p "$(dirname "$1")"; cat > "$1.tmp" && chmod "$2" "$1.tmp" && mv -f "$1.tmp" "$1"' sh "$1" "$2"
}
wait_for_user_manager() {
    local uid; uid=$(uid_of)
    for _ in $(seq 1 60); do
        if [ -S "/run/user/$uid/bus" ] && user_systemctl show-environment >/dev/null 2>&1; then return 0; fi
        sleep 0.5
    done
    die "the user manager for $ACCOUNT did not start (loginctl enable-linger $ACCOUNT)"
}
# find_tool NAME: the first executable NAME in the system paths and the account's cargo bin.
find_tool() {
    local dir
    for dir in /usr/local/bin /usr/bin /bin "$HOME_DIR/.cargo/bin"; do
        if [ -f "$dir/$1" ] && [ -x "$dir/$1" ]; then echo "$dir/$1"; return 0; fi
    done
    return 1
}

if [ $UNINSTALL = 1 ] && [ "$SCOPE" = user ]; then
    step "Uninstall (the user scope of $ACCOUNT)"
    if user_manager_answers; then
        systemctl --user disable --now devagotchi-update.path devagotchi-link.service devagotchi-broker.service 2>/dev/null || true
    fi
    for unit in devagotchi-broker.service devagotchi-link.service devagotchi-update.path devagotchi-update.service; do
        rm -f "$HOME/.config/systemd/user/$unit"
    done
    user_manager_answers && { systemctl --user daemon-reload || true; }
    stop_background link
    stop_background broker
    if [ -L "$HOME/.local/bin/devagotchi" ]; then rm -f "$HOME/.local/bin/devagotchi"; fi
    echo "    stopped and removed the services of $ACCOUNT"
    echo "    left in place: $HOME/.config/devagotchi, $HOME/.local/state/devagotchi* (configs, journals, keys), $PREFIX (binaries)"
    echo "    revoke this machine on its hub too (Machines, or devagotchi hub revoke --device <name>)"
    exit 0
fi
# The root helper (--root-helper): its unit, its config and the steps it kept.
remove_root_helper() {
    [ -f /etc/systemd/system/devagotchi-root-helper.service ] || return 0
    systemctl disable --now devagotchi-root-helper.service >/dev/null 2>&1 || true
    rm -f /etc/systemd/system/devagotchi-root-helper.service /etc/devagotchi/root-helper.json
    rm -rf /var/lib/devagotchi-root-helper
    systemctl daemon-reload || true
    echo "    removed the root helper: this machine takes no root steps"
}
if [ "$ROOT_HELPER" = remove ]; then
    step "Root helper"
    [ "$(id -u)" = 0 ] || die "--remove-root-helper is root's: sudo $0 --remove-root-helper"
    remove_root_helper
    exit 0
fi
if [ $UNINSTALL = 1 ]; then
    step "Uninstall"
    if getent passwd "$ACCOUNT" >/dev/null; then
        home=$(home_of)
        if [ -S "/run/user/$(uid_of)/bus" ]; then
            user_systemctl disable --now "${UNITS[@]}" 2>/dev/null || true
        fi
        as_user rm -f "$home/.config/systemd/user/devagotchi-broker.service" "$home/.config/systemd/user/devagotchi-link.service" \
            "$home/.config/systemd/user/devagotchi-hub.service"
        # The update units are this account's when their service names it.
        if grep -qs -- "--user $ACCOUNT --prefix" /etc/systemd/system/devagotchi-update.service; then
            systemctl disable --now devagotchi-update.path >/dev/null 2>&1 || true
            rm -f /etc/systemd/system/devagotchi-update.path /etc/systemd/system/devagotchi-update.service
            systemctl daemon-reload || true
        fi
        remove_root_helper
        [ -S "/run/user/$(uid_of)/bus" ] && { user_systemctl daemon-reload || true; }
        loginctl disable-linger "$ACCOUNT" || true
        echo "    stopped and removed the services of $ACCOUNT; lingering is off"
        echo "    left in place: the account $ACCOUNT, $home (configs, journals, keys, boards), $PREFIX (binaries)"
        echo "    a machine: revoke it on its hub too (devagotchi hub revoke --device <name>)"
        if [ -f /etc/caddy/devagotchi-hub.caddy ]; then
            echo "    a hub: /etc/caddy/devagotchi-hub.caddy and its import line in /etc/caddy/Caddyfile are left for you to remove"
        fi
    else
        echo "    no account $ACCOUNT; nothing to stop"
    fi
    exit 0
fi

# ------------------------------------------------------------------ apply an update
# devagotchi-update.service runs the root-owned copy of this installer here when the link
# asked for an update (.ai/machines/archive/spec-machine-update.md, U3): it writes update-request.json in its
# state, beside the installer and archive it downloaded and checked against the hub's list.
# The request and the archive are read as the account, so root never follows a link the
# account planted; the installer that runs is this root-owned one, never a downloaded one.
# If the new build does not come up, the version that was current is installed again. The
# log says how it ended ("… done", or "… failed: <reason>" before the rollback); the new
# link tells the hub.
if [ "$SCOPE" = system ]; then SCOPE_ARGS=(--scope system --user "$ACCOUNT"); else SCOPE_ARGS=(--scope user); fi
if [ $APPLY_UPDATE = 1 ]; then
    [ "$SCOPE" = user ] || getent passwd "$ACCOUNT" >/dev/null || die "no account $ACCOUNT"
    from_state=$(home_of)/.local/state/devagotchi-link
    request=$(as_user cat "$from_state/update-request.json" 2>/dev/null) || exit 0
    as_user rm -f "$from_state/update-request.json"
    [[ $request =~ \"version\":\"([A-Za-z0-9][A-Za-z0-9._-]{0,63})\" ]] || die "update-request.json names no plain version"
    version=${BASH_REMATCH[1]}
    from=$from_state/updates/$version
    [[ $request == *"\"dir\":\"$from\""* ]] || die "update-request.json names a directory other than $from"
    need_target
    archive=devagotchi-$TARGET.tar.xz
    work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
    for name in "$archive" "$archive.sha256"; do
        as_user cat "$from/$name" > "$work/$name" || die "cannot read $from/$name"
    done
    own_install -d -m 0755 "$PREFIX/update"
    log=$PREFIX/update/update-$version.log
    previous=$(readlink -f "$PREFIX/current")
    echo "devagotchi update to $version at $(date -u +%FT%TZ); current is $previous" > "$log"
    chmod 0644 "$log"
    if "$SELF" --version "$version" --artifact-dir "$work" "${SCOPE_ARGS[@]}" --prefix "$PREFIX" >> "$log" 2>&1 </dev/null; then
        echo "devagotchi update to $version done" >> "$log"
        exit 0
    fi
    reason=$(sed -n 's/^install-devagotchi: //p' "$log" | tail -n 1)
    [ -n "$reason" ] || reason="the installer failed"
    # Said before the rollback, which starts the link that reports it.
    echo "devagotchi update to $version failed: $reason" >> "$log"
    echo "rolling back to $previous" >> "$log"
    "$SELF" --bin-dir "$previous" "${SCOPE_ARGS[@]}" --prefix "$PREFIX" >> "$log" 2>&1 </dev/null \
        || echo "the rollback failed too" >> "$log"
    exit 1
fi

# A release's copy installs its own release unless told otherwise.
if [ -z "$VERSION" ] && [ -z "$BIN_DIR" ] && [ -n "$RELEASE" ]; then VERSION=$RELEASE; fi
[ -n "$VERSION" ] || [ -n "$BIN_DIR" ] || [ -L "$PREFIX/current" ] \
    || die "give --version or --bin-dir for the first install"

# The code is read before anything else runs, so no other command can consume stdin first.
CODE=''
if [ $ENROLL = 1 ]; then
    if [ -t 0 ]; then
        read -rsp "One-time enrollment code from the hub operator: " CODE; echo
    else
        IFS= read -r CODE || true
    fi
    [[ $CODE =~ ^dvg-[0-9a-f]{32}$ ]] || die "that is not an enrollment code (dvg- and 32 hex digits)"
fi

# ------------------------------------------------------------------ account
if [ "$SCOPE" = user ]; then
    step "For $ACCOUNT (no sudo): $PREFIX"
    [ "$(id -u)" != 0 ] || echo "    note: this is root's own install; anything an AI runs through this broker runs as root"
elif ! getent passwd "$ACCOUNT" >/dev/null; then
    step "Account $ACCOUNT"
    case $ACCOUNT_HOME in /*) ;; *) die "--home must be absolute" ;; esac
    useradd --system --create-home --home-dir "$ACCOUNT_HOME" --shell /bin/bash \
        --comment "Devagotchi broker and link" "$ACCOUNT"
    echo "    created system account $ACCOUNT (home $ACCOUNT_HOME, no password)"
else
    step "Account $ACCOUNT"
    echo "    using existing account $ACCOUNT (home $(home_of))"
fi
[ "$SCOPE" = user ] || [ "$(uid_of)" != 0 ] || die "$ACCOUNT has uid 0"
HOME_DIR=$(home_of)
[ "$SCOPE" = user ] || as_user chmod go-w "$HOME_DIR" || die "$ACCOUNT does not own its home $HOME_DIR"
if [ "$SCOPE" = system ] && id -nG "$ACCOUNT" | tr ' ' '\n' | grep -qxE 'sudo|wheel|admin'; then
    echo "    note: $ACCOUNT is in an admin group; anything an AI runs through this broker can use it"
fi
STATE=$HOME_DIR/.local/state/devagotchi
LINK_STATE=$HOME_DIR/.local/state/devagotchi-link
CONFIG=$HOME_DIR/.config/devagotchi/broker.json
UNIT_DIR=$HOME_DIR/.config/systemd/user
SOCKET=$STATE/broker.sock
as_user sh -c 'umask 077; mkdir -p "$1"' sh "$HOME_DIR/.local/state"

# ------------------------------------------------------------------ binaries
# One binary carries every role (`devagotchi broker run`, `mcp`, `link`, `hub`, `board`), so a
# host that runs both roles from one prefix always has `current` point at a whole set.
BINARIES=(devagotchi)
own_install -d -m 0755 "$PREFIX" "$PREFIX/versions"
if [ -n "$BIN_DIR" ]; then
    step "Binaries from build directory $BIN_DIR"
    if [ -z "$VERSION" ]; then
        VERSION=local-$(date -u +%Y%m%d%H%M%S)
        n=1; base=$VERSION
        while [ -e "$PREFIX/versions/$VERSION" ]; do VERSION=$base-$n; n=$((n + 1)); done
    fi
    dest=$PREFIX/versions/$VERSION
    own_install -d -m 0755 "$dest"
    for bin in "${BINARIES[@]}"; do
        [ -f "$BIN_DIR/$bin" ] || die "missing $BIN_DIR/$bin (cargo build --locked --bins)"
        own_install -m 0755 "$BIN_DIR/$bin" "$dest/$bin"
    done
elif [ -n "$VERSION" ]; then
    need_target
    step "Devagotchi $VERSION for $TARGET"
    dest=$PREFIX/versions/$VERSION
    work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
    # The release: its archives and SHA256SUMS, which lists every archive and both installers
    # (deploy/scripts/stage-downloads.sh --release). --artifact-dir: an archive and its .sha256, as
    # the hub's join script and the link's update hand them over.
    base=${DEVAGOTCHI_DOWNLOAD_URL:-https://github.com/$REPO/releases/download/v$VERSION}
    proto='=https'
    case $base in http://127.0.0.1[:/]*|http://localhost[:/]*) proto='=http,https' ;; esac
    for app in "${BINARIES[@]}"; do
        archive=$app-$TARGET.tar.xz
        if [ -n "$ARTIFACT_DIR" ]; then
            cp "$ARTIFACT_DIR/$archive" "$ARTIFACT_DIR/$archive.sha256" "$work/"
            expected=$(cut -d' ' -f1 < "$work/$archive.sha256" | tr 'A-F' 'a-f')
        else
            command -v curl >/dev/null || die "missing curl (or pass --artifact-dir)"
            if [ ! -f "$work/SHA256SUMS" ]; then
                curl --proto "$proto" --tlsv1.2 -fsSL -o "$work/SHA256SUMS" "$base/SHA256SUMS" \
                    || die "could not download SHA256SUMS from $base"
            fi
            curl --proto "$proto" --tlsv1.2 -fsSL -o "$work/$archive" "$base/$archive" \
                || die "could not download $archive from $base"
            expected=$(awk -v file="$archive" '$2 == file || $2 == "*" file { print $1 }' "$work/SHA256SUMS" | tr 'A-F' 'a-f')
            [ -n "$expected" ] || die "SHA256SUMS at $base lists no $archive"
        fi
        actual=$(sha256sum "$work/$archive" | cut -d' ' -f1)
        [ "$expected" = "$actual" ] || die "checksum mismatch for $archive: expected $expected, got $actual"
        echo "    sha256 ok: $archive"
        if [ -z "$ARTIFACT_DIR" ] && command -v gh >/dev/null; then
            if gh attestation verify "$work/$archive" --repo "$REPO" >/dev/null 2>&1; then
                echo "    provenance verified: $archive"
            else
                echo "    (provenance not verified for $archive)"
            fi
        fi
        mkdir -p "$work/$app" && tar -xJf "$work/$archive" -C "$work/$app"
    done
    own_install -d -m 0755 "$dest"
    for bin in "${BINARIES[@]}"; do
        found=$(find "$work" -type f -name "$bin" | head -n 1)
        [ -n "$found" ] || die "$bin is not in the release archives"
        own_install -m 0755 "$found" "$dest/$bin"
    done
else
    dest=$(readlink -f "$PREFIX/current")
    VERSION=$(basename "$dest")
    step "Keeping the installed version $VERSION"
fi
for bin in "${BINARIES[@]}"; do [ -x "$dest/$bin" ] || die "$dest/$bin is missing"; done
# A service restarts only when something it runs changed: on the subtree and process-group
# rungs a broker restart ends its jobs (plan section 5), so a re-run that only enrolls leaves
# the broker alone.
PREVIOUS=$(readlink "$PREFIX/current" 2>/dev/null || true)
BROKER_CHANGED=0; LINK_CHANGED=0
if [ "$PREVIOUS" != "versions/$VERSION" ]; then BROKER_CHANGED=1; LINK_CHANGED=1; fi
# In the system scope root-owned and not writable by the account: what runs as the account
# cannot replace itself. In the user scope it is the user's, as any per-user install is.
ln -sfn "versions/$VERSION" "$PREFIX/.current.new"
mv -Tf "$PREFIX/.current.new" "$PREFIX/current"
echo "    $PREFIX/current -> versions/$VERSION"
if [ "$SCOPE" = user ]; then
    mkdir -p "$HOME/.local/bin"
    ln -sfn "$PREFIX/current/devagotchi" "$HOME/.local/bin/devagotchi"
    case ":${PATH:-}:" in
        *":$HOME/.local/bin:"*) echo "    $HOME/.local/bin/devagotchi -> $PREFIX/current/devagotchi" ;;
        *) echo "    $HOME/.local/bin/devagotchi -> $PREFIX/current/devagotchi ($HOME/.local/bin is not on your PATH yet)" ;;
    esac
fi

# ------------------------------------------------------------------ user manager
# How the services start: systemd user units, or (the user scope with no user manager) in the
# background for now.
SERVICES=systemd
if [ "$SCOPE" = system ]; then
    step "User services for $ACCOUNT (lingering: they start at boot with nobody logged in)"
    loginctl enable-linger "$ACCOUNT"
    wait_for_user_manager
elif user_manager_answers; then
    step "User services for $ACCOUNT"
    if [ "$(loginctl show-user "$(id -u)" --property=Linger --value 2>/dev/null)" = yes ]; then
        echo "    lingering is on: they start at boot, with nobody logged in"
    elif loginctl enable-linger --no-ask-password "$ACCOUNT" >/dev/null 2>&1; then
        echo "    lingering turned on: they start at boot, with nobody logged in"
    else
        echo "    they start when $ACCOUNT logs in and stop at the last log out; to run them from boot,"
        echo "    an administrator turns lingering on once: sudo loginctl enable-linger $ACCOUNT"
    fi
else
    SERVICES=none
    [ "$ROLE" = machine ] || die "the hub needs a systemd user manager"
    step "No systemd user manager here (systemctl --user does not answer)"
    echo "    the broker and the link run now, in the background, until this machine restarts;"
    echo "    they do not start with the computer by themselves: run the same line again after a restart"
fi

json_string() {
    case $1 in *[[:cntrl:]]*) die "path with a control character: $1" ;; esac
    local s=${1//\\/\\\\}; s=${s//\"/\\\"}; printf '"%s"' "$s"
}
# put_unit NAME TEXT: write the unit when its text differs; returns 0 when it changed.
put_unit() {
    local now; now=$(as_user cat "$UNIT_DIR/$1" 2>/dev/null || true)
    [ "$now" != "$2" ] || return 1
    printf '%s\n' "$2" | write_as_user "$UNIT_DIR/$1" 0644
}

# ================================================================== role hub
if [ "$ROLE" = hub ]; then
    HUB_CONFIG=$HOME_DIR/.config/devagotchi/hub.json
    TOKENS=$HOME_DIR/.config/devagotchi/hub-tokens.json
    HUB_CHANGED=$BROKER_CHANGED

    # ---- boards: each a board in the hub's Postgres, made on its first use, shared by grant
    board_names=() board_entries=''
    if [ ${#BOARDS[@]} -gt 0 ]; then
        step "Boards"
        for name in "${BOARDS[@]}"; do
            board_names+=("$name")
            board_entries+="${board_entries:+, }{ \"project\": $(json_string "$name") }"
            echo "    $name: in the hub's Postgres, granted to every --person and --agent of this run"
        done
    fi
    board_list=''
    for name in "${board_names[@]}"; do board_list+="${board_list:+, }$(json_string "$name")"; done

    # ---- config: written once; afterwards it is the operator's file
    step "Hub config"
    grant_line() {  # grant_line NAME HUMAN
        printf '{ "subject": %s, "boards": [%s], "human": %s }' "$(json_string "$1")" "$board_list" "$2"
    }
    config_field() {  # config_field KEY: from the existing hub.json, or empty
        as_user python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$HUB_CONFIG" "$1" 2>/dev/null || true
    }
    if as_user test -e "$HUB_CONFIG"; then
        echo "    kept existing $HUB_CONFIG"
        # The running hub's addresses are the config's, whatever this run was given.
        LISTEN=$(config_field listen); [ -n "$LISTEN" ] || die "cannot read listen from $HUB_CONFIG (python3 missing or the file is not JSON)"
        PUBLIC_URL=$(config_field public_url)
        if [ ${#board_names[@]} -gt 0 ]; then
            echo "    add to \"boards\" there (then restart the hub): $board_entries"
        fi
        for name in "${PEOPLE[@]}"; do echo "    add to \"grants\": $(grant_line "$name" true)"; done
        for name in "${AGENTS[@]}"; do echo "    add to \"grants\": $(grant_line "$name" false)"; done
    else
        [ -n "$PUBLIC_URL" ] || die "--public-url https://… is required the first time: the hub's address as agents and machines see it"
        STORAGE_URL=${DEVAGOTCHI_HUB_STORAGE_URL:-}
        [[ $STORAGE_URL =~ ^postgres(ql)?:// ]] \
            || die "the hub keeps its accounts and boards in Postgres: run with DEVAGOTCHI_HUB_STORAGE_URL=postgres://… in the environment (sudo env …) the first time; it goes into $HUB_CONFIG as storage.url"
        if [ -z "$AUTH_CONFIG" ]; then
            as_user test -s "$TOKENS" || [ ${#PEOPLE[@]} -gt 0 ] || [ ${#AGENTS[@]} -gt 0 ] \
                || die "the first install needs at least one --person or --agent: the hub refuses to start with nobody to let in"
        fi
        grants=''
        for name in "${PEOPLE[@]}"; do grants+="${grants:+, }$(grant_line "$name" true)"; done
        for name in "${AGENTS[@]}"; do grants+="${grants:+, }$(grant_line "$name" false)"; done
        if [ -n "$AUTH_CONFIG" ]; then
            # The operator's auth object (and owner) verbatim, except the key: the hub's
            # API-application key named by auth.key_file is installed as the account's own
            # file (0600; the hub refuses one others can read) and the config points there.
            key_src=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["auth"].get("key_file", ""))' "$AUTH_CONFIG")
            key_dest=''
            if [ -n "$key_src" ]; then
                key_dest=$HOME_DIR/.config/devagotchi/idp-key.json
                [ -r "$key_src" ] || die "auth.key_file $key_src: cannot read it"
                write_as_user "$key_dest" 0600 < "$key_src"
                echo "    installed the identity provider key as $key_dest"
            fi
            auth_json=$(python3 - "$AUTH_CONFIG" "$key_dest" <<'PY'
import json, sys
a = json.load(open(sys.argv[1]))
auth = a["auth"]
if sys.argv[2]:
    auth["key_file"] = sys.argv[2]
owner = a.get("owner")
print(json.dumps(auth) + ("" if owner is None else ",\n  \"owner\": " + json.dumps(owner)))
PY
)
        else
            auth_json="{ \"mode\": \"dev\", \"tokens_file\": $(json_string "$TOKENS") }"
        fi
        {
            printf '{\n  "listen": %s,\n  "public_url": %s,\n' "$(json_string "$LISTEN")" "$(json_string "$PUBLIC_URL")"
            printf '  "auth": %s,\n' "$auth_json"
            printf '  "storage": { "url": %s },\n' "$(json_string "$STORAGE_URL")"
            printf '  "brokers": [],\n  "boards": [%s],\n  "grants": [%s]\n}\n' "$board_entries" "$grants"
        } | write_as_user "$HUB_CONFIG" 0600
        HUB_CHANGED=1
        echo "    wrote $HUB_CONFIG: listen $LISTEN, public_url $PUBLIC_URL, auth ${AUTH_MODE:-dev}, storage Postgres, ${#board_names[@]} boards, $(( ${#PEOPLE[@]} + ${#AGENTS[@]} )) grants"
        echo "    machines join by adding {\"name\": \"<device>\", \"link\": true} to \"brokers\" and a grant, then devagotchi hub enroll --config $HUB_CONFIG --device <device>"
    fi

    # ---- tokens: minted here, shown once, never logged (dev mode only; with an identity
    # provider --person/--agent are account IDs and sign in there)
    if [ -z "$AUTH_CONFIG" ] && { [ ${#PEOPLE[@]} -gt 0 ] || [ ${#AGENTS[@]} -gt 0 ]; }; then
        step "Tokens (shown once; put each in that agent's MCP config as the bearer token)"
        command -v python3 >/dev/null || die "minting tokens needs python3 (or add them to $TOKENS by hand: {\"<token>\": \"<subject>\"})"
        as_user test -e "$TOKENS" || printf '{}\n' | write_as_user "$TOKENS" 0600
        for name in "${PEOPLE[@]}" "${AGENTS[@]}"; do
            token=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
            as_user python3 - "$TOKENS" "$token" "$name" <<'PY' || die "could not update $TOKENS"
import json, os, sys
path, token, subject = sys.argv[1:4]
with open(path) as f:
    tokens = json.load(f)
if not isinstance(tokens, dict):
    sys.exit("tokens file is not a JSON object")
tokens[token] = subject
tmp = path + ".tmp"
with open(os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
    json.dump(tokens, f, indent=2)
    f.write("\n")
os.replace(tmp, path)
PY
            echo "    $name: $token"
        done
        echo "    the hub reads $TOKENS at each request; no restart needed"
    fi

    # ---- unit
    step "Unit in $UNIT_DIR"
    HUB_UNIT=$(cat <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi hub (the bastion: /mcp for agents, /link for machines, the boards)
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Service]
Type=simple
ExecStart=$PREFIX/current/devagotchi hub serve --state-dir %h/.local/state/devagotchi-hub --config %h/.config/devagotchi/hub.json
WorkingDirectory=%h
Restart=always
RestartSec=2
UMask=0077

[Install]
WantedBy=default.target
EOF
)
    if put_unit devagotchi-hub.service "$HUB_UNIT"; then HUB_CHANGED=1; echo "    wrote devagotchi-hub.service"; fi
    user_systemctl daemon-reload

    step "Starting the hub"
    user_systemctl enable devagotchi-hub.service >/dev/null
    if [ $HUB_CHANGED = 1 ]; then
        user_systemctl restart devagotchi-hub.service
    else
        user_systemctl start devagotchi-hub.service
        echo "    nothing it runs changed: left running"
    fi
    hub_healthy() {
        if command -v curl >/dev/null; then curl -fsS -m 2 "http://$LISTEN/healthz" >/dev/null 2>&1
        elif command -v python3 >/dev/null; then python3 -c "import urllib.request,sys; urllib.request.urlopen('http://$LISTEN/healthz', timeout=2)" >/dev/null 2>&1
        else user_systemctl is-active --quiet devagotchi-hub.service; fi
    }
    for _ in $(seq 1 40); do hub_healthy && break; sleep 0.5; done
    if ! hub_healthy; then
        journalctl --no-pager -n 20 _UID="$(uid_of)" _SYSTEMD_USER_UNIT=devagotchi-hub.service || true
        die "the hub did not come up (systemctl --user status devagotchi-hub as $ACCOUNT)"
    fi
    echo "    healthy: http://$LISTEN/healthz"

    # ---- Caddy: TLS at the edge, the hub stays on loopback
    if [ $CADDY = 1 ]; then
        public=$PUBLIC_URL
        [ -n "$public" ] || die "--caddy needs the hub's public_url (from the config, or --public-url)"
        step "Caddy at $public"
        if ! command -v caddy >/dev/null; then
            command -v apt-get >/dev/null || die "caddy is not installed; install it (https://caddyserver.com/docs/install), then re-run with --caddy"
            # apt's own output stays visible: when a mirror fails, it says which.
            DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=3 update -q >/dev/null || true
            DEBIAN_FRONTEND=noninteractive apt-get -o Acquire::Retries=3 install -y -q caddy >/dev/null \
                || die "could not install caddy with apt (its error is above); install it (https://caddyserver.com/docs/install), then re-run with --caddy"
            echo "    installed caddy from the distribution"
        fi
        case $public in
            https://*) site=${public#https://} ;;      # Caddy fetches and renews the certificate itself
            http://*) site=$public ;;                  # plain http, only for a loopback or test address
        esac
        site_file=/etc/caddy/devagotchi-hub.caddy
        printf '# Written by install-devagotchi.sh: the Devagotchi hub behind this edge.\n%s {\n    reverse_proxy %s\n}\n' "$site" "$LISTEN" > "$site_file.tmp"
        chmod 0644 "$site_file.tmp" && mv -f "$site_file.tmp" "$site_file"
        [ -f /etc/caddy/Caddyfile ] || install -m 0644 /dev/null /etc/caddy/Caddyfile
        grep -qx "import $site_file" /etc/caddy/Caddyfile || printf '\nimport %s\n' "$site_file" >> /etc/caddy/Caddyfile
        caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile >/dev/null || die "caddy validate failed on /etc/caddy/Caddyfile"
        systemctl enable --now caddy >/dev/null 2>&1 || true
        systemctl reload caddy || systemctl restart caddy
        echo "    $site_file: $site -> $LISTEN; Caddyfile imports it"
        case $public in https://*) echo "    DNS: point ${site%%:*} at this host (A/AAAA) and open 80/443; the certificate follows by itself" ;; esac
    fi

    step "Done"
    echo "    Version:   $VERSION ($PREFIX/current)"
    echo "    Account:   $ACCOUNT, service: systemctl --user status devagotchi-hub (as $ACCOUNT)"
    echo "    Hub:       http://$LISTEN (loopback) behind $PUBLIC_URL"
    echo "    Config:    $HUB_CONFIG (boards, brokers, grants; restart the hub after editing)"
    echo "    Agents:    MCP endpoint <public_url>/mcp with a bearer token; start with whoami, then board_prime"
    echo "    Telemetry: once a day the hub sends Devagotchi a report of counts and codes, never what anyone typed, read or ran,"
    echo "               and nothing in its first day; read each one on <public_url>/admin/telemetry (docs/telemetry.md)"
    exit 0
fi

# ================================================================== role machine
# ------------------------------------------------------------------ broker config
step "Broker config"
if as_user test -e "$CONFIG"; then
    echo "    kept existing $CONFIG"
else
    [ -n "$WORKSPACE" ] || WORKSPACE=$HOME_DIR/workspace
    case $WORKSPACE in /*) ;; *) die "--workspace must be absolute" ;; esac
    case $WORKSPACE in "$HOME_DIR"/*) as_user sh -c 'umask 077; mkdir -p "$1"' sh "$WORKSPACE" ;; esac
    as_user test -d "$WORKSPACE" -a -r "$WORKSPACE" -a -x "$WORKSPACE" \
        || die "$ACCOUNT cannot use the workspace $WORKSPACE"
    candidates=()
    for name in git rg python3 node cargo rustup go uv; do
        if found=$(find_tool "$name"); then candidates+=("$found"); fi
    done
    candidates+=("${GRANTS[@]}")
    grants=()
    for path in "${candidates[@]}"; do
        real=$(readlink -f -- "$path" || true)
        if [ -z "$real" ] || [ ! -f "$real" ] || [ ! -x "$real" ]; then
            die "grant $path is not an executable file"
        fi
        case " ${grants[*]} " in *" $real "*) ;; *) grants+=("$real") ;; esac
    done
    list=''
    for real in "${grants[@]}"; do list+="${list:+, }$(json_string "$real")"; done
    policy=''
    [ -z "$EXEC_POLICY" ] || policy=",\n  \"exec_policy\": \"$EXEC_POLICY\""
    printf '{\n  "workspace": %s,\n  "allowed_executables": [%s],\n  "output_limit_bytes": 262144,\n  "max_operations": 64,\n  "max_concurrent": 4%b\n}\n' \
        "$(json_string "$WORKSPACE")" "$list" "$policy" | write_as_user "$CONFIG" 0600
    BROKER_CHANGED=1
    echo "    wrote $CONFIG: workspace $WORKSPACE, ${#grants[@]} grants${EXEC_POLICY:+, exec_policy $EXEC_POLICY}"
    for real in "${grants[@]}"; do echo "      $real"; done
fi

# ------------------------------------------------------------------ units
step "Units in $UNIT_DIR"
BROKER_UNIT=$(cat <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi broker (owns this machine's jobs)
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Service]
Type=simple
ExecStart=$PREFIX/current/devagotchi broker run --state-dir %h/.local/state/devagotchi --config %h/.config/devagotchi/broker.json
WorkingDirectory=%h
# always, not on-failure: on-failure skips SIGTERM and clean exits.
Restart=always
RestartSec=1
# The broker's own cgroup subtree is delegated so each job can live in a child cgroup.
Delegate=yes
# Jobs are the broker's to settle; systemd kills the control group only if the broker fails to.
KillMode=mixed
TimeoutStopSec=30
UMask=0077

[Install]
WantedBy=default.target
EOF
)
LINK_UNIT=$(cat <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi link (one outbound connection to the hub; nothing listens here)
Documentation=https://github.com/$REPO/tree/main/deploy/linux
After=devagotchi-broker.service
Wants=devagotchi-broker.service
ConditionPathExists=%h/.local/state/devagotchi-link/link.json

[Service]
Type=simple
ExecStart=$PREFIX/current/devagotchi link run --state-dir %h/.local/state/devagotchi-link
# The link reconnects on its own with backoff; this only covers a crash.
Restart=always
RestartSec=5
# Exit 2: the hub refused this machine (revoked or unknown). Restarting would be refused again.
RestartPreventExitStatus=2
UMask=0077

[Install]
WantedBy=default.target
EOF
)
if [ "$SERVICES" = systemd ]; then
    if put_unit devagotchi-broker.service "$BROKER_UNIT"; then BROKER_CHANGED=1; echo "    wrote devagotchi-broker.service"; fi
    if put_unit devagotchi-link.service "$LINK_UNIT"; then LINK_CHANGED=1; echo "    wrote devagotchi-link.service"; fi
    user_systemctl daemon-reload
else
    echo "    none: no systemd user manager"
fi

step "Starting the broker"
if [ "$SERVICES" = systemd ]; then
    user_systemctl enable devagotchi-broker.service >/dev/null
    if [ $BROKER_CHANGED = 1 ]; then
        user_systemctl restart devagotchi-broker.service
    else
        user_systemctl start devagotchi-broker.service
        echo "    nothing it runs changed: left running"
    fi
else
    start_background broker "$RUN_DIR/broker.log" "$PREFIX/current/devagotchi" broker run --state-dir "$STATE" --config "$CONFIG"
fi
broker_up() {
    if [ "$SERVICES" = systemd ]; then
        user_systemctl is-active --quiet devagotchi-broker.service
    else
        kill -0 "$(cat "$RUN_DIR/broker.pid" 2>/dev/null)" 2>/dev/null
    fi
}
for _ in $(seq 1 40); do
    as_user test -S "$SOCKET" && broker_up && break
    sleep 0.5
done
if ! as_user test -S "$SOCKET"; then
    if [ "$SERVICES" = systemd ]; then
        journalctl --no-pager -n 20 _UID="$(uid_of)" _SYSTEMD_USER_UNIT=devagotchi-broker.service || true
        die "the broker did not come up (systemctl --user status devagotchi-broker as $ACCOUNT)"
    fi
    tail -n 20 "$RUN_DIR/broker.log" >&2 || true
    die "the broker did not come up (its log: $RUN_DIR/broker.log)"
fi
echo "    ready: $SOCKET"

# ------------------------------------------------------------------ link
if [ $ENROLL = 1 ]; then
    step "Enrolling this machine as '$DEVICE' on $HUB"
    # The code goes to the link on its stdin: never an argument, a file or a log line.
    if ! printf '%s\n' "$CODE" | as_user "$PREFIX/current/devagotchi" link enroll --state-dir "$LINK_STATE" \
        --hub "$HUB" --device "$DEVICE" --broker "$SOCKET"; then
        unset CODE
        die "enrollment failed; ask the hub operator for a fresh code"
    fi
    unset CODE
    LINK_CHANGED=1
elif [ $CONNECT = 1 ]; then
    step "Adding this machine to $HUB as '$DEVICE'"
    # The machine shows a code; its person approves it on the hub, signed in. An already
    # joined machine asks nothing.
    as_user "$PREFIX/current/devagotchi" link connect --state-dir "$LINK_STATE" \
        --hub "$HUB" --device "$DEVICE" --broker "$SOCKET" \
        || die "this machine did not join $HUB (the reason is above); run the same line again for a new code"
    LINK_CHANGED=1
elif [ -n "$HUB" ] || [ -n "$DEVICE" ]; then
    as_user test -f "$LINK_STATE/link.json" || die "this machine has not joined yet: add --connect, or --enroll and pipe the code once"
fi
if as_user test -f "$LINK_STATE/link.json"; then
    step "Starting the link"
    if [ "$SERVICES" = systemd ]; then
        user_systemctl enable devagotchi-link.service >/dev/null
        if [ $LINK_CHANGED = 1 ]; then
            user_systemctl restart devagotchi-link.service
        else
            user_systemctl start devagotchi-link.service
        fi
        sleep 1
        user_systemctl is-active --quiet devagotchi-link.service || die "the link is not running (journalctl _SYSTEMD_USER_UNIT=devagotchi-link.service)"
        echo "    running; it reconnects by itself and starts with the computer"
    else
        start_background link "$RUN_DIR/link.log" "$PREFIX/current/devagotchi" link run --state-dir "$LINK_STATE"
        sleep 1
        kill -0 "$(cat "$RUN_DIR/link.pid")" 2>/dev/null || { tail -n 20 "$RUN_DIR/link.log" >&2 || true; die "the link is not running (its log: $RUN_DIR/link.log)"; }
        echo "    running in the background (log $RUN_DIR/link.log); it reconnects by itself until this machine restarts"
    fi
else
    echo
    if [ "$SCOPE" = user ]; then
        echo "    No link yet. To join a hub: $0 --hub <url> --device <name> --connect"
    else
        echo "    No link yet. To join a hub: sudo $0 --hub <url> --device <name> --enroll < code"
    fi
fi

# ------------------------------------------------------------------ root helper
# Root steps (C6, .ai/machines/archive/root-steps.md): a root service that believes only the hub's
# signature on a step its person approved with a passkey. It pins the key the hub's own URL
# answers over TLS, and this machine's name; the broker finds it at root's socket.
if [ "$ROOT_HELPER" = 1 ]; then
    step "Root helper"
    [ "$SCOPE" = system ] || die "--root-helper is root's: sudo $0 --root-helper (the system scope)"
    [ "$SERVICES" = systemd ] || die "--root-helper runs as a systemd service, and this machine has none"
    link=$(as_user cat "$LINK_STATE/link.json" 2>/dev/null) \
        || die "this machine has not joined a hub: join it first (--enroll or --connect), then add --root-helper"
    link_field() { printf '%s' "$link" | tr -d '\n' | sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\"\([^\"]*\)\".*/\1/p"; }
    helper_hub=$(link_field hub)
    helper_machine=$(link_field device)
    if [ -z "$helper_hub" ] || [ -z "$helper_machine" ]; then
        die "$LINK_STATE/link.json names no hub or device"
    fi
    key_page=$(mktemp) || die "no temporary file for the hub's key"
    if ! curl --proto '=https,http' --tlsv1.2 -fsSL -o "$key_page" "$helper_hub/machines/root-steps/key"; then
        rm -f "$key_page"
        die "$helper_hub did not answer its root-step key (a hub with its own accounts and root steps)"
    fi
    if ! "$PREFIX/current/devagotchi" root-helper install --hub "$helper_hub" --machine "$helper_machine" \
        --key-page "$key_page" --uid "$(uid_of)" --gid "$(getent passwd "$ACCOUNT" | cut -d: -f4)"; then
        rm -f "$key_page"
        die "the root helper was not set up (the reason is above)"
    fi
    rm -f "$key_page"
    cat > /etc/systemd/system/devagotchi-root-helper.service.tmp <<EOF
# Written by install-devagotchi.sh --root-helper; --remove-root-helper takes it away.
[Unit]
Description=Devagotchi root helper: a root step the hub signed after its person approved it
Documentation=https://github.com/$REPO/blob/main/.ai/machines/archive/root-steps.md
After=network.target

[Service]
Type=simple
ExecStart=$PREFIX/current/devagotchi root-helper run
RuntimeDirectory=devagotchi-root-helper
RuntimeDirectoryMode=0750
StateDirectory=devagotchi-root-helper
StateDirectoryMode=0700
Restart=on-failure

[Install]
WantedBy=multi-user.target
EOF
    chmod 0644 /etc/systemd/system/devagotchi-root-helper.service.tmp
    mv -f /etc/systemd/system/devagotchi-root-helper.service.tmp /etc/systemd/system/devagotchi-root-helper.service
    systemctl daemon-reload
    systemctl enable devagotchi-root-helper.service >/dev/null 2>&1
    systemctl restart devagotchi-root-helper.service
    sleep 1
    systemctl is-active --quiet devagotchi-root-helper.service \
        || die "the root helper is not running (journalctl -u devagotchi-root-helper)"
    echo "    running as root for $ACCOUNT; every step it runs is in journalctl -u devagotchi-root-helper"
fi

# ------------------------------------------------------------------ self-update
# The link asks for an update with a file in its state and never gets root; this root .path
# unit sees the file and devagotchi-update.service applies it with the root-owned copy of
# this installer (--apply-update above). .ai/machines/archive/spec-machine-update.md, U3.
step "Self-update"
own_install -d -m 0755 "$PREFIX/libexec" "$PREFIX/update"
[ "$SELF" -ef "$PREFIX/libexec/install-devagotchi.sh" ] \
    || own_install -m 0755 "$SELF" "$PREFIX/libexec/install-devagotchi.sh"
if [ "$SCOPE" = user ] && [ "$SERVICES" = systemd ]; then
    # The user's own path unit: the link asks, and this user's copy of the installer applies it.
    UPDATE_PATH=$(cat <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi: an update the link asked for
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Path]
PathExists=%h/.local/state/devagotchi-link/update-request.json

[Install]
WantedBy=default.target
EOF
)
    UPDATE_SERVICE=$(cat <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi: apply the update the link asked for, or roll back
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Service]
Type=oneshot
ExecStart=$PREFIX/libexec/install-devagotchi.sh --apply-update --scope user --prefix $PREFIX
EOF
)
    put_unit devagotchi-update.path "$UPDATE_PATH" || true
    put_unit devagotchi-update.service "$UPDATE_SERVICE" || true
    user_systemctl daemon-reload
    user_systemctl enable devagotchi-update.path >/dev/null 2>&1
    user_systemctl start devagotchi-update.path
    echo "    devagotchi-update.path (yours) watches $LINK_STATE/update-request.json; $PREFIX/libexec/install-devagotchi.sh applies it"
elif [ "$SCOPE" = user ]; then
    echo "    with no systemd user manager an update the hub asks for is not applied here: run the same line again"
else
cat > /etc/systemd/system/devagotchi-update.path.tmp <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi: an update the link asked for
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Path]
PathExists=$LINK_STATE/update-request.json

[Install]
WantedBy=multi-user.target
EOF
cat > /etc/systemd/system/devagotchi-update.service.tmp <<EOF
# Written by install-devagotchi.sh; re-running the installer rewrites it.
[Unit]
Description=Devagotchi: apply the update the link asked for, or roll back
Documentation=https://github.com/$REPO/tree/main/deploy/linux

[Service]
Type=oneshot
ExecStart=$PREFIX/libexec/install-devagotchi.sh --apply-update --user $ACCOUNT --prefix $PREFIX
EOF
for unit in devagotchi-update.path devagotchi-update.service; do
    chmod 0644 "/etc/systemd/system/$unit.tmp" && mv -f "/etc/systemd/system/$unit.tmp" "/etc/systemd/system/$unit"
done
systemctl daemon-reload
# Not restarted: when this run is the update itself, the service that runs it is active.
systemctl enable devagotchi-update.path >/dev/null 2>&1
systemctl start devagotchi-update.path
echo "    devagotchi-update.path watches $LINK_STATE/update-request.json; $PREFIX/libexec/install-devagotchi.sh applies it"
fi

# ------------------------------------------------------------------ AI clients
# The one line ends with `devagotchi setup`: every AI client found here gets the MCP server
# `devagotchi`. Not finding one is said, not fatal: the machine is installed.
if [ $ONE_LINE = 1 ] && [ "$SCOPE" = user ]; then
    step "Your AI clients (devagotchi setup)"
    if ! "$PREFIX/current/devagotchi" setup </dev/null; then
        echo "    setup did not finish (above); once your AI client is installed, run: devagotchi setup"
    fi
elif [ $ONE_LINE = 1 ]; then
    echo
    echo "    As root this installed a server for the account $ACCOUNT; each person whose AI clients"
    echo "    should use a machine installs it as themselves (the same line, without sudo)."
fi

step "Done"
echo "    Version:   $VERSION ($PREFIX/current)"
if [ "$SERVICES" = systemd ]; then
    echo "    Account:   $ACCOUNT, services: systemctl --user status devagotchi-broker devagotchi-link (as $ACCOUNT)"
else
    echo "    Account:   $ACCOUNT, in the background (pids and logs in $RUN_DIR); not started with the computer"
fi
echo "    Broker:    $SOCKET"
if [ "$DEVELOPER" = 1 ]; then
    echo "    Local MCP: $PREFIX/current/devagotchi mcp --socket $SOCKET (as $ACCOUNT)"
fi
