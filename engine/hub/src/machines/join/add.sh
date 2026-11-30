#!/bin/sh
# devagotchi: add this Linux machine to @HUB@, for the person who approves it.
# No sudo: it installs for the user who runs it (~/.local/share/devagotchi, ~/.local/bin),
# starts with the computer through a systemd user service where there is one, and joins once
# its person approves the code it shows, on @HUB@/device in the browser where they are signed
# in. Every download is checked against the checksum written here by the hub. A server that
# should run it as a dedicated account from boot uses a join code's line with sudo.
# Extra arguments go to install-devagotchi.sh: curl -fsSL <url> | sh -s -- --workspace ~/work
set -eu
hub='@HUB@'
name='@NAME@'
version='@VERSION@'
say() { printf 'devagotchi: %s\n' "$*" >&2; }
[ "$(uname -s)" = Linux ] || { say "this one is for Linux; on Windows run in PowerShell: irm $hub/add.ps1 | iex"; exit 1; }
for tool in curl sha256sum tar xz bash; do
    command -v "$tool" >/dev/null 2>&1 || { say "needs $tool"; exit 1; }
done
if [ -z "$name" ]; then
    # No name in the line: this machine's host name, as a machine name (a-z, 0-9, dashes).
    name=$(uname -n)
    name=${name%%.*}
    name=$(printf '%s' "$name" | tr 'A-Z' 'a-z' | tr -c 'a-z0-9-' '-' | sed 's/^-*//' | cut -c1-40 | sed 's/-*$//')
    [ -n "$name" ] || name=linux
fi
case "$(uname -m)" in
    x86_64|amd64) target=x86_64-unknown-linux-gnu; sum='@SHA_LINUX_X86_64@' ;;
    aarch64|arm64) target=aarch64-unknown-linux-gnu; sum='@SHA_LINUX_AARCH64@' ;;
    *) say "no devagotchi build for $(uname -m)"; exit 1 ;;
esac
[ -n "$sum" ] || { say "$hub has no $target build"; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
get() {
    curl --proto '@PROTO@' -fsSL -o "$work/$1" "$hub/dist/$1" || { say "could not download $1 from $hub"; exit 1; }
    echo "$2  $work/$1" | sha256sum -c --status - || { say "$1 does not match the checksum $hub gave; nothing installed"; exit 1; }
}
archive=devagotchi-$target.tar.xz
get install-devagotchi.sh '@SHA_INSTALLER@'
get "$archive" "$sum"
echo "$sum  $archive" > "$work/$archive.sha256"
say "installing devagotchi $version for $(id -un) and adding this machine to $hub as $name"
# Not this script's stdin: under `curl | sh` that is the rest of this script.
bash "$work/install-devagotchi.sh" --scope user --version "$version" --artifact-dir "$work" \
    --hub "$hub" --device "$name" --connect --exec-policy account "$@" </dev/null
say "done: $name is connected to $hub. Tell your AI to use \"$name\"."
