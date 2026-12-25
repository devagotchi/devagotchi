#!/bin/sh
# CI driver for deploy/macos/install-devagotchi.sh on a real Mac (.github/workflows/ci.yml,
# host-install's macOS leg). Runs as the runner's own user, logged in at the screen (the
# gui/<uid> launchd domain), with the debug build in target/debug. It installs into that
# user's real home directory and LaunchAgents, so it runs only on a GitHub-hosted runner.
#
# Checks, in order: the release build this Mac takes; install from the build, the broker's
# LaunchAgent loaded and running (RunAtLoad, KeepAlive, AbandonProcessGroup); a real operation
# through the broker; the broker comes back after kill -9; a re-run that changes nothing leaves
# its pid; an upgrade keeps the config and restarts it from the new version; with a hub (when
# DEVAGOTCHI_HUB_STORAGE_URL names an empty Postgres database) the link joins with a code piped
# through the installer, its agent runs, a real operation runs through the hub and the link,
# and a revoke makes the link exit 2 and stay down; an update the link asks for
# (update-request.json) is applied by com.devagotchi.update; uninstall unloads every agent and
# leaves no process. Exit 0 only when every step holds. POSIX sh (macOS ships bash 3.2).
set -eu

[ "$(uname -s)" = Darwin ] || { echo "ci-install-check: macOS only" >&2; exit 1; }
{ [ "${GITHUB_ACTIONS:-}" = true ] && [ "${RUNNER_ENVIRONMENT:-}" = github-hosted ]; } \
    || { echo "ci-install-check: installs into this user's real home; it runs only on a GitHub-hosted runner" >&2; exit 1; }

BIN=$(cd target/debug && pwd -P)
INSTALL=$(cd deploy/macos && pwd -P)/install-devagotchi.sh
PREFIX=$HOME/.local/share/devagotchi
STATE=$HOME/.local/state/devagotchi
LINK_STATE=$HOME/.local/state/devagotchi-link
SOCKET=$STATE/broker.sock
CONFIG=$HOME/.config/devagotchi/broker.json
AGENTS=$HOME/Library/LaunchAgents
DOMAIN=gui/$(id -u)
WORKSPACE=$HOME/workspace
GIT=$(command -v git)
WORK=$(mktemp -d)
HUB_PID='' PORT=''

ok() { echo "ok   $*"; }
fail() { echo "FAIL $*"; exit 1; }
cleanup() {
    [ -z "$HUB_PID" ] || kill "$HUB_PID" 2>/dev/null || true
    rm -rf "$WORK"
}
trap cleanup EXIT

# wait_for SECONDS DESCRIPTION CHECK...: poll every half second until CHECK succeeds.
wait_for() {
    wf_seconds=$1 wf_what=$2; shift 2
    wf_n=0
    while [ $wf_n -lt $((wf_seconds * 2)) ]; do
        if "$@" >/dev/null 2>&1; then return 0; fi
        sleep 0.5
        wf_n=$((wf_n + 1))
    done
    fail "$wf_what (waited ${wf_seconds}s)"
}
loaded() { launchctl print "$DOMAIN/$1" >/dev/null 2>&1; }
running() { launchctl print "$DOMAIN/$1" 2>/dev/null | grep -q 'state = running'; }
pid_of() { launchctl print "$DOMAIN/$1" 2>/dev/null | sed -n 's/^[[:space:]]*pid = \([0-9][0-9]*\).*/\1/p' | head -n 1; }
broker_up() { running com.devagotchi.broker && [ -S "$SOCKET" ]; }
new_pid() { np_now=$(pid_of "$1"); [ -n "$np_now" ] && [ "$np_now" != "$2" ] && running "$1"; }
not_running() { ! running "$1"; }
hub_ready() { grep -q 'devagotchi hub ready:' "$WORK/hub.log"; }
link_connected() {
    curl -s "http://127.0.0.1:$PORT/healthz" | python3 -c \
        'import json,sys; b=[x for x in json.load(sys.stdin)["brokers"] if x["name"]=="ci-mac"]; sys.exit(0 if b and b[0].get("connected") else 1)'
}
config_hash() { shasum -a 256 "$CONFIG" | cut -d' ' -f1; }
no_processes_left() { ! pgrep -u "$(id -u)" -f 'devagotchi (broker|link) '; }

echo "--- the installer parses as POSIX sh"
sh -n "$INSTALL" || fail "sh -n rejects the installer"
ok "sh -n"

echo "--- the release build this Mac takes"
want=$(rustc -vV | sed -n 's/^host: //p')
got=$(sh "$INSTALL" --print-target)
[ "$got" = "$want" ] || fail "the installer picks $got; this Mac's toolchain builds $want"
ok "the installer picks $got, the same target this runner builds"

echo "--- install from the build"
sh "$INSTALL" --bin-dir "$BIN" --grant "$GIT"
broker_up || fail "the broker is not running with its socket"
for agent in com.devagotchi.broker com.devagotchi.update; do
    [ -f "$AGENTS/$agent.plist" ] || fail "no $AGENTS/$agent.plist"
    plutil -lint "$AGENTS/$agent.plist" >/dev/null || fail "$agent.plist is not a valid plist"
    loaded "$agent" || fail "$agent is not loaded in $DOMAIN"
done
for key in RunAtLoad KeepAlive AbandonProcessGroup; do
    [ "$(plutil -extract "$key" raw "$AGENTS/com.devagotchi.broker.plist")" = true ] || fail "the broker's $key is not true"
done
[ ! -e "$AGENTS/com.devagotchi.link.plist" ] || fail "a link agent before the Mac joined a hub"
[ "$(stat -f '%Lp' "$CONFIG")" = 600 ] || fail "the config is not private"
[ "$(readlink "$HOME/.local/bin/devagotchi")" = "$PREFIX/current/devagotchi" ] || fail "no devagotchi on ~/.local/bin"
case $(uname -m) in arm64) codesign --verify "$PREFIX/current/devagotchi" || fail "the installed binary's signature does not verify" ;; esac
ok "broker running from its LaunchAgent; plists valid; config 0600; no link before joining"

echo "--- a real operation through the broker"
python3 tests/adapter_probe.py "$SOCKET" --adapter "$PREFIX/current/devagotchi" mcp --git "$GIT" --cwd "$WORKSPACE"
ok "git --version through the installed broker"

echo "--- the broker comes back after kill -9"
pid=$(pid_of com.devagotchi.broker)
[ -n "$pid" ] || fail "no broker pid"
kill -9 "$pid"
wait_for 30 "the broker restarted under a new pid" new_pid com.devagotchi.broker "$pid"
wait_for 20 "the broker listening again" broker_up
ok "restarted by launchd (pid $pid -> $(pid_of com.devagotchi.broker))"

echo "--- a re-run that changes nothing leaves the broker running"
pid=$(pid_of com.devagotchi.broker)
# An argument, so it is not the one line (which would run setup).
sh "$INSTALL" --prefix "$PREFIX" >/dev/null
[ "$(pid_of com.devagotchi.broker)" = "$pid" ] || fail "a re-run with nothing changed restarted the broker"
ok "same pid $pid"

echo "--- an upgrade keeps the config and restarts the broker on the new version"
before=$(config_hash)
old=$(readlink "$PREFIX/current")
pid=$(pid_of com.devagotchi.broker)
sh "$INSTALL" --bin-dir "$BIN"
[ "$(readlink "$PREFIX/current")" != "$old" ] || fail "current did not move to the new version"
[ -x "$PREFIX/$old/devagotchi" ] || fail "the previous version is gone; no rollback target"
[ "$before" = "$(config_hash)" ] || fail "the upgrade changed the config"
wait_for 30 "the broker restarted on the new version" new_pid com.devagotchi.broker "$pid"
wait_for 20 "the broker listening after the upgrade" broker_up
ok "upgraded to $(readlink "$PREFIX/current"); $old kept; config kept"

if [ -n "${DEVAGOTCHI_HUB_STORAGE_URL:-}" ]; then
    echo "--- the link joins a hub"
    PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
    TOKEN=ci-mac-$(python3 -c 'import secrets; print(secrets.token_hex(16))')
    (umask 077; printf '{"%s":"ci"}' "$TOKEN" > "$WORK/tokens.json")
    printf '{"listen": "127.0.0.1:%s", "public_url": "http://127.0.0.1:%s",\n "auth": {"mode": "dev", "tokens_file": "%s"},\n "brokers": [{"name": "ci-mac", "link": true}],\n "grants": [{"subject": "ci", "brokers": ["ci-mac"]}]}\n' \
        "$PORT" "$PORT" "$WORK/tokens.json" > "$WORK/hub.json"
    "$BIN/devagotchi" hub serve --state-dir "$WORK/hub-state" --config "$WORK/hub.json" 2> "$WORK/hub.log" &
    HUB_PID=$!
    wait_for 30 "hub ready" hub_ready
    pid=$(pid_of com.devagotchi.broker)
    code=$("$BIN/devagotchi" hub enroll --state-dir "$WORK/hub-state" --device ci-mac 2>/dev/null)
    case $code in dvg-*) ;; *) fail "no enrollment code" ;; esac
    printf '%s\n' "$code" | sh "$INSTALL" --hub "http://127.0.0.1:$PORT" --device ci-mac --enroll
    code=''
    wait_for 30 "the hub sees the link" link_connected
    running com.devagotchi.link || fail "the link's agent is not running"
    plutil -lint "$AGENTS/com.devagotchi.link.plist" >/dev/null || fail "com.devagotchi.link.plist is not a valid plist"
    [ "$(pid_of com.devagotchi.broker)" = "$pid" ] || fail "enrolling restarted the broker"
    python3 tests/hub_probe.py "http://127.0.0.1:$PORT" --token "$TOKEN" --broker ci-mac --git "$GIT" --cwd "$WORKSPACE"
    ok "link connected from its LaunchAgent; the broker was left running; git --version through the hub"

    echo "--- the link comes back after kill -9"
    link_pid=$(pid_of com.devagotchi.link)
    pkill -9 -f 'devagotchi link run' || fail "no link process"
    wait_for 30 "the link's agent restarted" new_pid com.devagotchi.link "$link_pid"
    wait_for 30 "the link reconnected" link_connected
    ok "restarted by launchd and reconnected"
fi

echo "--- an update the link asks for: com.devagotchi.update applies it"
# What the link writes (services/machines/link/src/update/handoff.rs): the checked download in its state,
# then update-request.json. The update agent sees it and runs the installed installer.
target=$(sh "$INSTALL" --print-target)
mkdir -p "$WORK/ci-path/devagotchi-$target"
cp "$BIN/devagotchi" "$WORK/ci-path/devagotchi-$target/"
(cd "$WORK/ci-path" && tar -cJf "devagotchi-$target.tar.xz" "devagotchi-$target")
mkdir -p "$LINK_STATE/updates/ci-path"
cp "$WORK/ci-path/devagotchi-$target.tar.xz" "$LINK_STATE/updates/ci-path/"
(cd "$WORK/ci-path" && shasum -a 256 "devagotchi-$target.tar.xz") > "$LINK_STATE/updates/ci-path/devagotchi-$target.tar.xz.sha256"
pid=$(pid_of com.devagotchi.broker)
printf '{"dir":"%s","version":"ci-path"}' "$LINK_STATE/updates/ci-path" > "$LINK_STATE/.update-request.json.tmp"
mv "$LINK_STATE/.update-request.json.tmp" "$LINK_STATE/update-request.json"
on_version() { [ "$(readlink "$PREFIX/current")" = "versions/$1" ]; }
update_done() { grep -q "devagotchi update to $1 done" "$PREFIX/update/update-$1.log"; }
wait_for 120 "the update agent put ci-path in place" update_done ci-path
on_version ci-path || fail "current is $(readlink "$PREFIX/current"), want versions/ci-path"
[ ! -e "$LINK_STATE/update-request.json" ] || fail "the request was not used up"
wait_for 30 "the broker restarted on ci-path" new_pid com.devagotchi.broker "$pid"
ok "the request made the update agent install ci-path from its checked download"

echo "--- a broken update rolls back"
mkdir -p "$LINK_STATE/updates/ci-broken"
cp "$WORK/ci-path/devagotchi-$target.tar.xz" "$LINK_STATE/updates/ci-broken/"
echo "0000000000000000000000000000000000000000000000000000000000000000  devagotchi-$target.tar.xz" \
    > "$LINK_STATE/updates/ci-broken/devagotchi-$target.tar.xz.sha256"
printf '{"dir":"%s","version":"ci-broken"}' "$LINK_STATE/updates/ci-broken" > "$LINK_STATE/.update-request.json.tmp"
mv "$LINK_STATE/.update-request.json.tmp" "$LINK_STATE/update-request.json"
update_failed() { grep -q "devagotchi update to ci-broken failed: checksum mismatch" "$PREFIX/update/update-ci-broken.log"; }
wait_for 120 "the update agent reported the broken build" update_failed
on_version ci-path || fail "current is $(readlink "$PREFIX/current") after a failed update, want versions/ci-path"
wait_for 20 "the broker running after the rollback" broker_up
ok "a checksum mismatch said so in the log and left ci-path current"

if [ -n "$HUB_PID" ]; then
    echo "--- a revoked Mac stays down"
    "$BIN/devagotchi" hub revoke --state-dir "$WORK/hub-state" --device ci-mac
    wait_for 30 "the link's agent unloaded after the revoke" not_running com.devagotchi.link
    sleep 8
    not_running com.devagotchi.link || fail "launchd restarted a refused link"
    grep -q 'the hub refused this Mac (exit 2)' "$HOME/Library/Logs/devagotchi/link.log" || fail "the link's log does not say it was refused"
    ok "exit 2 and not restarted"
fi

echo "--- uninstall"
sh "$INSTALL" --uninstall
for agent in com.devagotchi.broker com.devagotchi.link com.devagotchi.update; do
    loaded "$agent" && fail "$agent is still loaded"
    [ ! -e "$AGENTS/$agent.plist" ] || fail "$agent.plist is still there"
done
wait_for 20 "no devagotchi process left" no_processes_left
[ ! -e "$HOME/.local/bin/devagotchi" ] || fail "$HOME/.local/bin/devagotchi is still there"
ok "every agent unloaded and removed; no process left"
echo "MACOS INSTALL CHECK PASSED"
