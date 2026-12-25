#!/bin/sh
# install-devagotchi.sh (macOS): Devagotchi on a Mac, for the user who runs it (no sudo).
#
# The broker (owns this machine's jobs) and, once the Mac joins a hub, the link (one outbound
# connection to the hub). Nothing listens on the network. Everything is the user's own:
#   binaries     ~/.local/share/devagotchi/versions/<version>, `current` pointing at one,
#                devagotchi linked on ~/.local/bin
#   config       ~/.config/devagotchi/broker.json (0600), kept on every re-run
#   state        ~/.local/state/devagotchi (the broker), ~/.local/state/devagotchi-link
#   services     LaunchAgents in ~/Library/LaunchAgents: com.devagotchi.broker, com.devagotchi.link
#                (RunAtLoad, KeepAlive, AbandonProcessGroup), loaded with
#                `launchctl bootstrap gui/<uid>`: they run now and start again at every login.
#                com.devagotchi.update applies an update the hub asks for.
#   logs         ~/Library/Logs/devagotchi
# Running before anyone logs in would need a root LaunchDaemon; this installer makes none.
#
#   ./install-devagotchi.sh --version 0.1.0                       # from a GitHub release (sha256 checked)
#   ./install-devagotchi.sh --bin-dir ./target/release            # from a local build
#   ./install-devagotchi.sh --version 0.1.0 --hub https://hub.example.com --device mac --connect
#   ./install-devagotchi.sh --hub https://hub.example.com --device mac --enroll < code
#   ./install-devagotchi.sh --exec-policy granted ...           # only the programs it grants
#   ./install-devagotchi.sh --uninstall
#   ./install-devagotchi.sh --print-target                      # the release build this Mac takes
#
# The one line (free-edition D8): `curl -fsSL …/releases/latest/download/install-devagotchi.sh | sh`
# fetches the Linux installer, whose first part, on a Mac, fetches this one from the same
# release (install-devagotchi-macos.sh), checks it against the release's SHA256SUMS and runs it
# with no arguments: it installs that release, starts the broker now and at every login, and
# runs `devagotchi setup` for every AI client it finds. The release's copy knows its own version
# (RELEASE below, set by deploy/scripts/stage-downloads.sh --release). DEVAGOTCHI_DOWNLOAD_URL replaces
# the release's download address (tests).
#
# --connect joins with no code: the Mac shows a code and the hub's /device page, its person
# approves it there, and the link enrolls with the join code the hub then issues their account
# (`devagotchi link connect`). --enroll reads a one-time code from stdin, never the command
# line. Re-running upgrades the binaries and keeps the config and the enrollment; the previous
# version stays in versions/, so a rollback is one re-run with --version. Releases exist for
# Apple silicon (aarch64) and Intel (x86_64). It is POSIX sh: macOS's /bin/sh, bash 3.2 or dash.
# The release this copy belongs to: empty in the repository; the version on a release's copy.
RELEASE=''
set -u
umask 022

die() { echo "install-devagotchi: $*" >&2; exit 1; }
step() { printf '\n==> %s\n' "$*"; }
usage() { sed -n '2,/^# The release this copy/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; }

[ "$(uname -s)" = Darwin ] || die "this installer is for macOS; on Linux use deploy/linux/install-devagotchi.sh"

# A script read from a pipe is no file the self-update can keep: a release's copy fetches its
# own file from its release, checks it against SHA256SUMS and runs that.
if [ ! -f "$0" ] || case ${0##*/} in sh|bash|dash|zsh|ksh|-sh|-bash|-zsh) true ;; *) false ;; esac; then
    [ -n "$RELEASE" ] || die "save this script as a file and run it with sh"
    base=${DEVAGOTCHI_DOWNLOAD_URL:-https://github.com/devagotchi/devagotchi/releases/download/v$RELEASE}
    proto='=https'
    case $base in http://127.0.0.1[:/]*|http://localhost[:/]*) proto='=http,https' ;; esac
    fetched=$(mktemp -d) || exit 1
    if ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/install-devagotchi-macos.sh" "$base/install-devagotchi-macos.sh" \
        || ! curl --proto "$proto" --tlsv1.2 -fsSL -o "$fetched/SHA256SUMS" "$base/SHA256SUMS"; then
        rm -rf "$fetched"
        die "could not download the installer of $RELEASE from $base"
    fi
    want=$(awk '$2 == "install-devagotchi-macos.sh" || $2 == "*install-devagotchi-macos.sh" { print $1 }' "$fetched/SHA256SUMS")
    got=$(shasum -a 256 "$fetched/install-devagotchi-macos.sh" | cut -d' ' -f1)
    if [ -z "$want" ] || [ "$want" != "$got" ]; then
        rm -rf "$fetched"
        die "the installer from $base does not match its SHA256SUMS; nothing installed"
    fi
    if (exec </dev/tty) 2>/dev/null; then input=/dev/tty; else input=/dev/null; fi
    sh "$fetched/install-devagotchi-macos.sh" "$@" <"$input"
    status=$?
    rm -rf "$fetched"
    exit "$status"
fi

# No arguments: the one line, for a person (setup at the end).
ONE_LINE=0
[ $# -gt 0 ] || ONE_LINE=1

REPO=devagotchi/devagotchi
# The release build for this Mac: Apple silicon even from a shell under Rosetta, which reports
# x86_64.
case $(uname -m) in
    arm64|aarch64) TARGET=aarch64-apple-darwin ;;
    x86_64)
        if [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" = 1 ]; then
            TARGET=aarch64-apple-darwin
        else
            TARGET=x86_64-apple-darwin
        fi
        ;;
    *) TARGET='' ;;
esac
NL='
'
SELF_DIR=$(cd "$(dirname "$0")" && pwd -P) || die "cannot find this script's directory"
SELF=$SELF_DIR/$(basename "$0")
PREFIX='' VERSION='' BIN_DIR='' ARTIFACT_DIR='' WORKSPACE='' HUB='' DEVICE='' EXEC_POLICY=''
ENROLL=0 CONNECT=0 DEVELOPER=0 UNINSTALL=0 APPLY_UPDATE=0 RUN_LINK=0 GRANTS=''

need_target() {
    [ -n "$TARGET" ] || die "no Devagotchi release for this Mac ($(uname -m)); releases cover Apple silicon and Intel. Build it here and use --bin-dir"
}
# matches ERE VALUE: VALUE is one line that matches ERE whole.
matches() {
    case $2 in *"$NL"*) return 1 ;; esac
    printf '%s\n' "$2" | grep -Eq "$1"
}

while [ $# -gt 0 ]; do
    case $1 in
        --version) VERSION=${2:?--version needs a value}; shift 2 ;;
        --bin-dir) BIN_DIR=${2:?--bin-dir needs a value}; shift 2 ;;
        --artifact-dir) ARTIFACT_DIR=${2:?--artifact-dir needs a value}; shift 2 ;;
        --prefix) PREFIX=${2:?--prefix needs a value}; shift 2 ;;
        # The hub's scripts give every installer a scope; a Mac has only this one.
        --scope) [ "${2:-}" = user ] || die "--scope: a Mac installs for the user who runs it (--scope user)"; shift 2 ;;
        --workspace) WORKSPACE=${2:?--workspace needs a value}; shift 2 ;;
        --grant) GRANTS="$GRANTS${2:?--grant needs a value}$NL"; shift 2 ;;
        --hub) HUB=${2:?--hub needs a value}; shift 2 ;;
        --device) DEVICE=${2:?--device needs a value}; shift 2 ;;
        --connect) CONNECT=1; shift ;;
        --enroll) ENROLL=1; shift ;;
        --developer) DEVELOPER=1; shift ;;
        --exec-policy) EXEC_POLICY=${2:?--exec-policy needs granted or account}; shift 2 ;;
        --uninstall) UNINSTALL=1; shift ;;
        --apply-update) APPLY_UPDATE=1; shift ;;  # com.devagotchi.update only
        --run-link) RUN_LINK=1; shift ;;          # com.devagotchi.link only
        --repo) REPO=${2:?--repo needs a value}; shift 2 ;;
        --print-target) need_target; echo "$TARGET"; exit 0 ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown option $1 (see --help)" ;;
    esac
done

# ------------------------------------------------------------------ preconditions
[ "$(id -u)" != 0 ] || die "on a Mac it installs for the user who runs it: run it without sudo"
{ [ -n "${HOME:-}" ] && [ -d "$HOME" ]; } || die "HOME is not set to a directory"
case $HOME in /*) ;; *) die "HOME must be absolute" ;; esac
[ -n "$PREFIX" ] || PREFIX=$HOME/.local/share/devagotchi
case $PREFIX in /*) ;; *) die "--prefix must be absolute" ;; esac
case $PREFIX$HOME in *[[:cntrl:]]*|*'"'*|*\\*) die "the prefix and HOME may hold no control characters, quotes or backslashes" ;; esac
[ -z "$DEVICE" ] || matches '^[a-z0-9][a-z0-9-]{0,62}$' "$DEVICE" || die "--device must be [a-z0-9][a-z0-9-]{0,62}, the broker name in the hub config"
[ $ENROLL = 0 ] || { [ -n "$HUB" ] && [ -n "$DEVICE" ]; } || die "--enroll needs --hub and --device"
[ $CONNECT = 0 ] || { [ -n "$HUB" ] && [ -n "$DEVICE" ]; } || die "--connect needs --hub and --device"
[ $ENROLL = 0 ] || [ $CONNECT = 0 ] || die "--enroll joins with a code, --connect with an approval: give one"
[ -z "$VERSION" ] || matches '^[A-Za-z0-9][A-Za-z0-9._-]*$' "$VERSION" || die "--version $VERSION is not a version"
case $EXEC_POLICY in ''|granted|account) ;; *) die "--exec-policy must be granted or account" ;; esac
# The one line's broker runs what its user can, as `devagotchi start`'s and the hub's /add
# line's do (a new config only; an existing broker.json is kept).
[ $ONE_LINE = 0 ] || EXEC_POLICY=account

ACCOUNT=$(id -un)
UID_NUM=$(id -u)
STATE=$HOME/.local/state/devagotchi
LINK_STATE=$HOME/.local/state/devagotchi-link
CONFIG=$HOME/.config/devagotchi/broker.json
SOCKET=$STATE/broker.sock
AGENTS_DIR=$HOME/Library/LaunchAgents
LOGS=$HOME/Library/Logs/devagotchi
RUN_DIR=$HOME/.local/state/devagotchi-run
BROKER=com.devagotchi.broker
LINK=com.devagotchi.link
UPDATE=com.devagotchi.update
# The GUI session's launchd domain: the one ~/Library/LaunchAgents load into at login. Over
# SSH with nobody logged in at the screen there is none.
DOMAIN=gui/$UID_NUM
if launchctl print "$DOMAIN" >/dev/null 2>&1; then SERVICES=launchd; else SERVICES=none; fi

# ------------------------------------------------------------------ the link's own wrapper
# com.devagotchi.link runs the link through this: a link the hub refused (revoked or unknown)
# exits 2, and restarting it would be refused again, so the agent is unloaded until the next
# login or re-run (as systemd's RestartPreventExitStatus=2 on Linux).
if [ $RUN_LINK = 1 ]; then
    "$PREFIX/current/devagotchi" link run --state-dir "$LINK_STATE" </dev/null &
    child=$!
    trap 'kill -TERM "$child" 2>/dev/null' TERM INT HUP
    wait "$child"
    status=$?
    # A signal ends `wait` early: wait for the link itself.
    while kill -0 "$child" 2>/dev/null; do wait "$child"; status=$?; done
    if [ "$status" = 2 ]; then
        echo "devagotchi link: the hub refused this Mac (exit 2); not restarted until the next login or a re-run of the installer" >&2
        # In the background: bootout stops this very job and waits for it to end.
        launchctl bootout "$DOMAIN/$LINK" >/dev/null 2>&1 </dev/null &
    fi
    exit "$status"
fi

# ------------------------------------------------------------------ helpers
# The real path of $1, its links followed (readlink -f is missing before macOS 12.3).
real_path() {
    rp=$1 rn=0
    while [ -L "$rp" ] && [ $rn -lt 40 ]; do
        rl=$(readlink "$rp")
        case $rl in /*) rp=$rl ;; *) rp=$(dirname "$rp")/$rl ;; esac
        rn=$((rn + 1))
    done
    rd=$(cd "$(dirname "$rp")" 2>/dev/null && pwd -P) || return 1
    printf '%s/%s\n' "$rd" "$(basename "$rp")"
}
json_string() {
    case $1 in *[[:cntrl:]]*) die "path with a control character: $1" ;; esac
    printf '"%s"' "$(printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')"
}
xml() { printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g'; }
sha256_of() { shasum -a 256 "$1" | cut -d' ' -f1; }
# write_file PATH MODE < content: atomic replace, its directory private when it is new.
write_file() {
    (umask 077; mkdir -p "$(dirname "$1")") || return 1
    cat > "$1.tmp" && chmod "$2" "$1.tmp" && mv -f "$1.tmp" "$1"
}
loaded() { launchctl print "$DOMAIN/$1" >/dev/null 2>&1; }
running() { launchctl print "$DOMAIN/$1" 2>/dev/null | grep -q 'state = running'; }
pid_of() { launchctl print "$DOMAIN/$1" 2>/dev/null | sed -n 's/^[[:space:]]*pid = \([0-9][0-9]*\).*/\1/p' | head -n 1; }
unload() {
    loaded "$1" || return 0
    launchctl bootout "$DOMAIN/$1" >/dev/null 2>&1 || true
    for _ in $(seq 1 40); do loaded "$1" || return 0; sleep 0.25; done
    die "launchctl did not unload $1"
}
# load AGENT CHANGED RESTART: bootstrap a new or changed agent, restart one whose binaries
# changed (kickstart -k), start one that is loaded and not running.
load() {
    if loaded "$1" && [ "$2" = 0 ]; then
        if [ "$3" = 1 ]; then
            launchctl kickstart -k "$DOMAIN/$1" || die "launchctl kickstart -k $DOMAIN/$1 failed"
        else
            launchctl kickstart "$DOMAIN/$1" >/dev/null 2>&1 || true
            echo "    $1: nothing it runs changed, left running"
        fi
        return 0
    fi
    unload "$1"
    # A user who disabled it once (launchctl disable) re-ran the installer to have it back.
    launchctl enable "$DOMAIN/$1" 2>/dev/null || true
    launchctl bootstrap "$DOMAIN" "$AGENTS_DIR/$1.plist" \
        || die "launchctl bootstrap $DOMAIN $AGENTS_DIR/$1.plist failed"
}
# put_agent NAME TEXT: write the plist when its text differs; returns 0 when it changed.
put_agent() {
    pa_now=$(cat "$AGENTS_DIR/$1.plist" 2>/dev/null || true)
    [ "$pa_now" != "$2" ] || return 1
    mkdir -p "$AGENTS_DIR" || die "cannot create $AGENTS_DIR"
    printf '%s\n' "$2" | write_file "$AGENTS_DIR/$1.plist" 0644 || die "cannot write $AGENTS_DIR/$1.plist"
}
# The background, for a Mac with no GUI session: start_background NAME COMMAND..., its pid in RUN_DIR.
stop_background() {
    pidfile=$RUN_DIR/$1.pid
    [ -f "$pidfile" ] || return 0
    pid=$(cat "$pidfile")
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null && ps -p "$pid" -o command= 2>/dev/null | grep -q devagotchi; then
        kill "$pid" 2>/dev/null || true
        for _ in $(seq 1 20); do kill -0 "$pid" 2>/dev/null || break; sleep 0.5; done
    fi
    rm -f "$pidfile"
}
start_background() {
    sb_name=$1; shift
    stop_background "$sb_name"
    (umask 077; mkdir -p "$RUN_DIR" "$LOGS")
    nohup "$@" >>"$LOGS/$sb_name.log" 2>&1 </dev/null &
    echo $! > "$RUN_DIR/$sb_name.pid"
}
# The plist of an agent: plist LABEL KEEPALIVE(true|false) PROGRAM... (each argument one string).
plist() {
    pl_label=$1 pl_keep=$2; shift 2
    printf '%s\n' '<?xml version="1.0" encoding="UTF-8"?>' \
        '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
        '<!-- Written by install-devagotchi.sh; re-running the installer rewrites it. -->' \
        '<plist version="1.0">' '<dict>' \
        "  <key>Label</key><string>$pl_label</string>" \
        '  <key>ProgramArguments</key>' '  <array>'
    for pl_arg in "$@"; do printf '    <string>%s</string>\n' "$(xml "$pl_arg")"; done
    printf '%s\n' '  </array>' \
        "  <key>WorkingDirectory</key><string>$(xml "$HOME")</string>" \
        '  <key>EnvironmentVariables</key>' '  <dict>' \
        "    <key>HOME</key><string>$(xml "$HOME")</string>" \
        "    <key>PATH</key><string>$(xml "$HOME/.local/bin"):/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin</string>" \
        '  </dict>' \
        '  <key>RunAtLoad</key><true/>' \
        "  <key>KeepAlive</key><$pl_keep/>" \
        '  <key>AbandonProcessGroup</key><true/>' \
        '  <key>ThrottleInterval</key><integer>5</integer>' \
        '  <key>Umask</key><integer>63</integer>' \
        "  <key>StandardOutPath</key><string>$(xml "$LOGS/${pl_label#com.devagotchi.}.log")</string>" \
        "  <key>StandardErrorPath</key><string>$(xml "$LOGS/${pl_label#com.devagotchi.}.log")</string>"
    [ -z "${WATCH:-}" ] || printf '%s\n' '  <key>WatchPaths</key>' '  <array>' \
        "    <string>$(xml "$WATCH")</string>" '  </array>'
    printf '%s\n' '</dict>' '</plist>'
}

# ------------------------------------------------------------------ uninstall
if [ $UNINSTALL = 1 ]; then
    step "Uninstall (for $ACCOUNT)"
    # The update agent first: it re-runs this installer, which writes the other agents' plists,
    # so one already applying an update could put back a plist just removed. Every agent is
    # unloaded before any plist goes, as on Linux.
    for agent in $UPDATE $LINK $BROKER; do
        [ "$SERVICES" = none ] || unload "$agent"
    done
    for agent in $UPDATE $LINK $BROKER; do rm -f "$AGENTS_DIR/$agent.plist"; done
    stop_background link
    stop_background broker
    if [ -L "$HOME/.local/bin/devagotchi" ]; then rm -f "$HOME/.local/bin/devagotchi"; fi
    echo "    stopped and removed the LaunchAgents $BROKER, $LINK and $UPDATE"
    echo "    left in place: $HOME/.config/devagotchi, $HOME/.local/state/devagotchi* (configs, journals, keys), $LOGS, $PREFIX (binaries)"
    echo "    revoke this Mac on its hub too (Machines, or devagotchi hub revoke --device <name>)"
    exit 0
fi

# ------------------------------------------------------------------ apply an update
# com.devagotchi.update runs the installed copy of this installer here when the link asked for
# an update (.ai/machines/archive/spec-machine-update.md, U3): it writes update-request.json in its state,
# beside the installer and archive it downloaded and checked against the hub's list. The
# installer that runs is this installed one, never the downloaded one. If the new build does
# not come up, the version that was current is installed again. The log says how it ended
# ("… done", or "… failed: <reason>" before the rollback); the new link tells the hub.
if [ $APPLY_UPDATE = 1 ]; then
    request=$(cat "$LINK_STATE/update-request.json" 2>/dev/null) || exit 0
    rm -f "$LINK_STATE/update-request.json"
    version=$(printf '%s\n' "$request" | sed -n 's/.*"version":"\([A-Za-z0-9][A-Za-z0-9._-]*\)".*/\1/p' | head -n 1)
    { [ -n "$version" ] && [ ${#version} -le 64 ]; } || die "update-request.json names no plain version"
    from=$LINK_STATE/updates/$version
    case $request in *"\"dir\":\"$from\""*) ;; *) die "update-request.json names a directory other than $from" ;; esac
    need_target
    archive=devagotchi-$TARGET.tar.xz
    work=$(mktemp -d) || exit 1
    trap 'rm -rf "$work"' EXIT
    for name in "$archive" "$archive.sha256"; do
        cp "$from/$name" "$work/$name" || die "cannot read $from/$name"
    done
    mkdir -p "$PREFIX/update"
    log=$PREFIX/update/update-$version.log
    previous=$(cd "$PREFIX/current" && pwd -P)
    echo "devagotchi update to $version at $(date -u +%Y-%m-%dT%H:%M:%SZ); current is $previous" > "$log"
    # The run that applies it leaves this agent alone: it is the one running it.
    if DEVAGOTCHI_UPDATING=1 sh "$SELF" --version "$version" --artifact-dir "$work" --prefix "$PREFIX" >> "$log" 2>&1 </dev/null; then
        echo "devagotchi update to $version done" >> "$log"
        exit 0
    fi
    reason=$(sed -n 's/^install-devagotchi: //p' "$log" | tail -n 1)
    [ -n "$reason" ] || reason="the installer failed"
    # Said before the rollback, which starts the link that reports it.
    echo "devagotchi update to $version failed: $reason" >> "$log"
    echo "rolling back to $previous" >> "$log"
    DEVAGOTCHI_UPDATING=1 sh "$SELF" --version "$(basename "$previous")" --bin-dir "$previous" --prefix "$PREFIX" >> "$log" 2>&1 </dev/null \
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
        printf 'One-time enrollment code from the hub operator: '
        stty -echo 2>/dev/null; IFS= read -r CODE; stty echo 2>/dev/null; echo
    else
        IFS= read -r CODE || true
    fi
    matches '^dvg-[0-9a-f]{32}$' "$CODE" || die "that is not an enrollment code (dvg- and 32 hex digits)"
fi

step "For $ACCOUNT (no sudo): $PREFIX"
(umask 077; mkdir -p "$HOME/.local/state" "$LINK_STATE" "$LOGS") || die "cannot create $HOME/.local/state"

# ------------------------------------------------------------------ binaries
# One binary carries every role (`devagotchi broker run`, `mcp`, `link`).
mkdir -p "$PREFIX/versions" || die "cannot create $PREFIX"
if [ -n "$BIN_DIR" ]; then
    step "Binaries from build directory $BIN_DIR"
    [ -f "$BIN_DIR/devagotchi" ] || die "missing $BIN_DIR/devagotchi (cargo build --locked --bins)"
    if [ -z "$VERSION" ]; then
        VERSION=local-$(date -u +%Y%m%d%H%M%S)
        n=1 vbase=$VERSION
        while [ -e "$PREFIX/versions/$VERSION" ]; do VERSION=$vbase-$n; n=$((n + 1)); done
    fi
    dest=$PREFIX/versions/$VERSION
    # A rollback names the version directory itself: it is in place already.
    if [ "$(cd "$BIN_DIR" && pwd -P)" != "$(cd "$dest" 2>/dev/null && pwd -P)" ]; then
        { mkdir -p "$dest" && install -m 0755 "$BIN_DIR/devagotchi" "$dest/devagotchi"; } \
            || die "cannot install $dest/devagotchi"
    fi
elif [ -n "$VERSION" ]; then
    need_target
    step "Devagotchi $VERSION for $TARGET"
    dest=$PREFIX/versions/$VERSION
    work=$(mktemp -d) || exit 1
    trap 'rm -rf "$work"' EXIT
    # The release: its archive and SHA256SUMS, which lists every archive and the installers
    # (deploy/scripts/stage-downloads.sh --release). --artifact-dir: an archive and its .sha256, as
    # the hub's join script and the link's update hand them over.
    archive=devagotchi-$TARGET.tar.xz
    base=${DEVAGOTCHI_DOWNLOAD_URL:-https://github.com/$REPO/releases/download/v$VERSION}
    proto='=https'
    case $base in http://127.0.0.1[:/]*|http://localhost[:/]*) proto='=http,https' ;; esac
    if [ -n "$ARTIFACT_DIR" ]; then
        cp "$ARTIFACT_DIR/$archive" "$ARTIFACT_DIR/$archive.sha256" "$work/" || die "no $archive and its .sha256 in $ARTIFACT_DIR"
        expected=$(cut -d' ' -f1 < "$work/$archive.sha256" | tr 'A-F' 'a-f')
    else
        command -v curl >/dev/null || die "missing curl (or pass --artifact-dir)"
        curl --proto "$proto" --tlsv1.2 -fsSL -o "$work/SHA256SUMS" "$base/SHA256SUMS" \
            || die "could not download SHA256SUMS from $base"
        curl --proto "$proto" --tlsv1.2 -fsSL -o "$work/$archive" "$base/$archive" \
            || die "could not download $archive from $base"
        expected=$(awk -v file="$archive" '$2 == file || $2 == "*" file { print $1 }' "$work/SHA256SUMS" | tr 'A-F' 'a-f')
        [ -n "$expected" ] || die "SHA256SUMS at $base lists no $archive"
    fi
    actual=$(sha256_of "$work/$archive")
    [ "$expected" = "$actual" ] || die "checksum mismatch for $archive: expected $expected, got $actual"
    echo "    sha256 ok: $archive"
    if [ -z "$ARTIFACT_DIR" ] && command -v gh >/dev/null; then
        if gh attestation verify "$work/$archive" --repo "$REPO" >/dev/null 2>&1; then
            echo "    provenance verified: $archive"
        else
            echo "    (provenance not verified for $archive)"
        fi
    fi
    # macOS's tar (bsdtar) unpacks .xz itself.
    { mkdir -p "$work/unpacked" && tar -xJf "$work/$archive" -C "$work/unpacked"; } || die "cannot unpack $archive"
    found=$(find "$work/unpacked" -type f -name devagotchi | head -n 1)
    [ -n "$found" ] || die "devagotchi is not in $archive"
    { mkdir -p "$dest" && install -m 0755 "$found" "$dest/devagotchi"; } || die "cannot install $dest/devagotchi"
else
    dest=$(cd "$PREFIX/current" && pwd -P) || die "$PREFIX/current points nowhere"
    VERSION=$(basename "$dest")
    step "Keeping the installed version $VERSION"
fi
[ -x "$dest/devagotchi" ] || die "$dest/devagotchi is missing"
# Apple silicon runs only signed code: the release's binaries carry an ad-hoc signature
# (release.yml) and a local build its linker's. One that does not verify would be killed the
# moment it runs, so it is refused here, before anything points at it. (An Intel build from a
# local toolchain may be unsigned, which Intel Macs run.)
if [ "$TARGET" = aarch64-apple-darwin ] && ! codesign --verify "$dest/devagotchi" 2>/dev/null; then
    die "$dest/devagotchi has no valid code signature (codesign --verify $dest/devagotchi)"
fi
# A service restarts only when something it runs changed: a broker restart ends the jobs that
# live in its process group, so a re-run that only joins leaves the broker alone.
PREVIOUS=$(readlink "$PREFIX/current" 2>/dev/null || true)
BROKER_CHANGED=0 LINK_CHANGED=0
if [ "$PREVIOUS" != "versions/$VERSION" ]; then BROKER_CHANGED=1; LINK_CHANGED=1; fi
ln -sfn "versions/$VERSION" "$PREFIX/.current.new" || die "cannot write $PREFIX/.current.new"
# mv -h renames the link over `current` without following it into the version it names;
# where mv lacks -h, the old link goes first.
if ! mv -fh "$PREFIX/.current.new" "$PREFIX/current" 2>/dev/null; then
    { rm -f "$PREFIX/current" && mv -f "$PREFIX/.current.new" "$PREFIX/current"; } || die "cannot point $PREFIX/current at versions/$VERSION"
fi
[ "$(readlink "$PREFIX/current")" = "versions/$VERSION" ] || die "$PREFIX/current does not point at versions/$VERSION"
echo "    $PREFIX/current -> versions/$VERSION"
mkdir -p "$HOME/.local/bin"
ln -sfn "$PREFIX/current/devagotchi" "$HOME/.local/bin/devagotchi"
case ":${PATH:-}:" in
    *":$HOME/.local/bin:"*) echo "    $HOME/.local/bin/devagotchi -> $PREFIX/current/devagotchi" ;;
    *) echo "    $HOME/.local/bin/devagotchi -> $PREFIX/current/devagotchi ($HOME/.local/bin is not on your PATH yet)" ;;
esac
# The installed copy of this installer: the link agent's wrapper and the update agent run it.
mkdir -p "$PREFIX/libexec" "$PREFIX/update"
if [ "$(real_path "$SELF")" != "$(real_path "$PREFIX/libexec/install-devagotchi.sh" 2>/dev/null || true)" ]; then
    install -m 0755 "$SELF" "$PREFIX/libexec/install-devagotchi.sh" || die "cannot install $PREFIX/libexec/install-devagotchi.sh"
fi

# ------------------------------------------------------------------ broker config
step "Broker config"
if [ -e "$CONFIG" ]; then
    echo "    kept existing $CONFIG"
else
    [ -n "$WORKSPACE" ] || WORKSPACE=$HOME/workspace
    case $WORKSPACE in /*) ;; *) die "--workspace must be absolute" ;; esac
    case $WORKSPACE in "$HOME"/*) (umask 077; mkdir -p "$WORKSPACE") ;; esac
    { [ -d "$WORKSPACE" ] && [ -r "$WORKSPACE" ] && [ -x "$WORKSPACE" ]; } || die "$ACCOUNT cannot use the workspace $WORKSPACE"
    candidates=''
    for name in git rg python3 node cargo rustup go uv; do
        for dir in /opt/homebrew/bin /usr/local/bin /usr/bin /bin "$HOME/.cargo/bin"; do
            # /usr/bin/git and python3 are stubs that offer the Command Line Tools when they are
            # missing: granted only when the tools are there.
            if [ -f "$dir/$name" ] && [ -x "$dir/$name" ]; then
                case $dir/$name in
                    /usr/bin/git|/usr/bin/python3) xcode-select -p >/dev/null 2>&1 || continue ;;
                esac
                candidates="$candidates$dir/$name$NL"
                break
            fi
        done
    done
    candidates=$candidates$GRANTS
    list='' count=0 granted=''
    old_ifs=$IFS IFS=$NL
    # One path a line: split on newlines alone.
    # shellcheck disable=SC2086
    for path in $candidates; do
        real=$(real_path "$path" 2>/dev/null || true)
        if [ -z "$real" ] || [ ! -f "$real" ] || [ ! -x "$real" ]; then
            IFS=$old_ifs; die "grant $path is not an executable file"
        fi
        case "$NL$granted" in *"$NL$real$NL"*) continue ;; esac
        granted=$granted$real$NL
        list="$list${list:+, }$(json_string "$real")"
        count=$((count + 1))
    done
    IFS=$old_ifs
    policy=''
    [ -z "$EXEC_POLICY" ] || policy=",
  \"exec_policy\": \"$EXEC_POLICY\""
    printf '{\n  "workspace": %s,\n  "allowed_executables": [%s],\n  "output_limit_bytes": 262144,\n  "max_operations": 64,\n  "max_concurrent": 4%s\n}\n' \
        "$(json_string "$WORKSPACE")" "$list" "$policy" | write_file "$CONFIG" 0600 || die "cannot write $CONFIG"
    BROKER_CHANGED=1
    echo "    wrote $CONFIG: workspace $WORKSPACE, $count grants${EXEC_POLICY:+, exec_policy $EXEC_POLICY}"
    printf '%s' "$granted" | sed 's/^/      /'
fi

# ------------------------------------------------------------------ the broker
if [ "$SERVICES" = launchd ]; then
    step "LaunchAgents in $AGENTS_DIR (they run now and start again at every login)"
else
    step "No GUI session here ($DOMAIN does not answer: nobody is logged in at the screen)"
    echo "    the broker and the link run now, in the background, until this Mac restarts; the"
    echo "    LaunchAgents are in place and start them at the next login"
fi
BROKER_PLIST=$(plist $BROKER true "$PREFIX/current/devagotchi" broker run --state-dir "$STATE" --config "$CONFIG")
if put_agent $BROKER "$BROKER_PLIST"; then BROKER_AGENT=1; echo "    wrote $BROKER.plist"; else BROKER_AGENT=0; fi

step "Starting the broker"
if [ "$SERVICES" = launchd ]; then
    load $BROKER $BROKER_AGENT $BROKER_CHANGED
else
    start_background broker "$PREFIX/current/devagotchi" broker run --state-dir "$STATE" --config "$CONFIG"
fi
broker_up() {
    if [ "$SERVICES" = launchd ]; then running $BROKER; else kill -0 "$(cat "$RUN_DIR/broker.pid" 2>/dev/null)" 2>/dev/null; fi
}
for _ in $(seq 1 40); do
    [ -S "$SOCKET" ] && broker_up && break
    sleep 0.5
done
if ! [ -S "$SOCKET" ] || ! broker_up; then
    tail -n 20 "$LOGS/broker.log" >&2 2>/dev/null || true
    die "the broker did not come up (its log: $LOGS/broker.log; launchctl print $DOMAIN/$BROKER)"
fi
echo "    ready: $SOCKET"

# ------------------------------------------------------------------ link
if [ $ENROLL = 1 ]; then
    step "Enrolling this Mac as '$DEVICE' on $HUB"
    # The code goes to the link on its stdin: never an argument, a file or a log line.
    if ! printf '%s\n' "$CODE" | "$PREFIX/current/devagotchi" link enroll --state-dir "$LINK_STATE" \
        --hub "$HUB" --device "$DEVICE" --broker "$SOCKET"; then
        CODE=''
        die "enrollment failed; ask the hub operator for a fresh code"
    fi
    CODE=''
    LINK_CHANGED=1
elif [ $CONNECT = 1 ]; then
    step "Adding this Mac to $HUB as '$DEVICE'"
    # The Mac shows a code; its person approves it on the hub, signed in. An already joined
    # Mac asks nothing.
    "$PREFIX/current/devagotchi" link connect --state-dir "$LINK_STATE" \
        --hub "$HUB" --device "$DEVICE" --broker "$SOCKET" \
        || die "this Mac did not join $HUB (the reason is above); run the same line again for a new code"
    LINK_CHANGED=1
elif [ -n "$HUB" ] || [ -n "$DEVICE" ]; then
    [ -f "$LINK_STATE/link.json" ] || die "this Mac has not joined yet: add --connect, or --enroll and pipe the code once"
fi
if [ -f "$LINK_STATE/link.json" ]; then
    step "Starting the link"
    LINK_PLIST=$(plist $LINK true /bin/sh "$PREFIX/libexec/install-devagotchi.sh" --run-link --prefix "$PREFIX")
    if put_agent $LINK "$LINK_PLIST"; then LINK_AGENT=1; echo "    wrote $LINK.plist"; else LINK_AGENT=0; fi
    if [ "$SERVICES" = launchd ]; then
        # A link the hub once refused was unloaded by its wrapper: loading it again is the re-run's point.
        load $LINK $LINK_AGENT $LINK_CHANGED
        sleep 1
        running $LINK || { tail -n 20 "$LOGS/link.log" >&2 2>/dev/null || true; die "the link is not running (its log: $LOGS/link.log)"; }
        echo "    running; it reconnects by itself and starts again at every login"
    else
        start_background link "$PREFIX/current/devagotchi" link run --state-dir "$LINK_STATE"
        sleep 1
        kill -0 "$(cat "$RUN_DIR/link.pid")" 2>/dev/null || { tail -n 20 "$LOGS/link.log" >&2 || true; die "the link is not running (its log: $LOGS/link.log)"; }
        echo "    running in the background (log $LOGS/link.log) until this Mac restarts"
    fi
else
    echo
    echo "    No link yet. To join a hub: $PREFIX/libexec/install-devagotchi.sh --hub <url> --device <name> --connect"
fi

# ------------------------------------------------------------------ self-update
# The link asks for an update with a file in its state; com.devagotchi.update sees it
# (WatchPaths) and applies it with the installed copy of this installer (--apply-update above).
# .ai/machines/archive/spec-machine-update.md, U3.
step "Self-update"
UPDATE_PLIST=$(WATCH=$LINK_STATE/update-request.json plist $UPDATE false /bin/sh "$PREFIX/libexec/install-devagotchi.sh" --apply-update --prefix "$PREFIX")
if put_agent $UPDATE "$UPDATE_PLIST"; then UPDATE_AGENT=1; else UPDATE_AGENT=0; fi
if [ "$SERVICES" = none ]; then
    echo "    $UPDATE is in place for the next login; until then an update the hub asks for is not applied here"
elif [ -n "${DEVAGOTCHI_UPDATING:-}" ]; then
    # This run is the update itself, which that agent runs: a changed agent loads at the next login.
    echo "    $UPDATE is running this update; left as it is"
elif [ $UPDATE_AGENT = 1 ] || ! loaded $UPDATE; then
    unload $UPDATE
    launchctl enable "$DOMAIN/$UPDATE" 2>/dev/null || true
    launchctl bootstrap "$DOMAIN" "$AGENTS_DIR/$UPDATE.plist" || die "launchctl bootstrap $DOMAIN $AGENTS_DIR/$UPDATE.plist failed"
    echo "    $UPDATE watches $LINK_STATE/update-request.json; $PREFIX/libexec/install-devagotchi.sh applies it"
else
    echo "    $UPDATE watches $LINK_STATE/update-request.json"
fi

# ------------------------------------------------------------------ AI clients
# The one line ends with `devagotchi setup`: every AI client found here gets the MCP server
# `devagotchi`. Not finding one is said, not fatal: the Mac is installed.
if [ $ONE_LINE = 1 ]; then
    step "Your AI clients (devagotchi setup)"
    if ! "$PREFIX/current/devagotchi" setup </dev/null; then
        echo "    setup did not finish (above); once your AI client is installed, run: devagotchi setup"
    fi
fi

step "Done"
echo "    Version:   $VERSION ($PREFIX/current)"
if [ "$SERVICES" = launchd ]; then
    echo "    Account:   $ACCOUNT, services: launchctl print $DOMAIN/$BROKER (and $LINK); logs in $LOGS"
else
    echo "    Account:   $ACCOUNT, in the background (pids in $RUN_DIR, logs in $LOGS); the LaunchAgents start them at the next login"
fi
echo "    Broker:    $SOCKET"
if [ "$DEVELOPER" = 1 ]; then
    echo "    Local MCP: $PREFIX/current/devagotchi mcp --socket $SOCKET"
fi
