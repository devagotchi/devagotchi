#!/bin/sh
# devagotchi: join this Linux machine or Mac to @HUB@ as "@DEVICE@".
# Served by the hub for one join code; the code works once and expires 15 minutes after it
# was issued. Every download is checked against the checksum written here by the hub.
# As yourself (no sudo) it installs for you and starts with the computer (Linux: a systemd
# user service where there is one; macOS: a LaunchAgent); on Linux with sudo it installs for a
# dedicated account that runs from boot (a server). Extra arguments go to the installer:
#   curl -fsSL <url> | sh -s -- --workspace ~/work
set -eu
hub='@HUB@'
device='@DEVICE@'
version='@VERSION@'
say() { printf 'devagotchi join: %s\n' "$*" >&2; }
need() {
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { say "needs $tool"; exit 1; }
    done
}
case "$(uname -s)" in
    Linux) os=linux ;;
    Darwin) os=macos ;;
    *) say "this one is for Linux and macOS; on Windows run in PowerShell: irm <the same URL>.ps1 | iex"; exit 1 ;;
esac
if [ "$os" = macos ]; then
    # A Mac installs for the user who runs it: a LaunchAgent of theirs, no account of its own.
    [ "$(id -u)" != 0 ] || { say "on a Mac, run the same line without sudo: it installs for you"; exit 1; }
    scope=user
    # Stock macOS: shasum for SHA-256, and its tar unpacks .xz itself.
    need curl shasum tar
    installer=install-devagotchi-macos.sh; installer_sum='@SHA_INSTALLER_MACOS@'; runner='sh'
    arch=$(uname -m)
    # A shell under Rosetta says x86_64 on Apple silicon.
    [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" != 1 ] || arch=arm64
    case "$arch" in
        arm64) target=aarch64-apple-darwin; sum='@SHA_MACOS_AARCH64@' ;;
        x86_64) target=x86_64-apple-darwin; sum='@SHA_MACOS_X86_64@' ;;
        *) say "no devagotchi build for $arch"; exit 1 ;;
    esac
    # A build made while no macOS build ran has no Mac archive: said before anything downloads,
    # with the page to get one when the hub knows it.
    releases='@MACOS_RELEASES@'
    [ -n "$sum" ] || {
        say "this hub's build $version has no Mac download, so nothing was installed${releases:+; get one for your Mac from $releases}"
        exit 1
    }
else
    if [ "$(id -u)" = 0 ]; then scope=system; else scope=user; fi
    need curl sha256sum tar xz bash
    installer=install-devagotchi.sh; installer_sum='@SHA_INSTALLER@'; runner='bash'
    case "$(uname -m)" in
        x86_64|amd64) target=x86_64-unknown-linux-gnu; sum='@SHA_LINUX_X86_64@' ;;
        aarch64|arm64) target=aarch64-unknown-linux-gnu; sum='@SHA_LINUX_AARCH64@' ;;
        *) say "no devagotchi build for $(uname -m)"; exit 1 ;;
    esac
fi
[ -n "$installer_sum" ] || { say "$hub has no $os installer"; exit 1; }
[ -n "$sum" ] || { say "$hub has no $target build"; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
sha256_of() {
    if [ "$os" = macos ]; then shasum -a 256 "$1"; else sha256sum "$1"; fi | cut -d' ' -f1
}
get() {
    curl --proto '@PROTO@' -fsSL -o "$work/$1" "$hub/dist/$1" || { say "could not download $1 from $hub"; exit 1; }
    [ "$(sha256_of "$work/$1")" = "$2" ] || { say "$1 does not match the checksum $hub gave; nothing installed"; exit 1; }
}
archive=devagotchi-$target.tar.xz
get "$installer" "$installer_sum"
get "$archive" "$sum"
echo "$sum  $archive" > "$work/$archive.sha256"
say "installing devagotchi $version ($scope) and joining $hub as $device"
printf '%s\n' '@CODE@' | "$runner" "$work/$installer" --scope "$scope" --version "$version" --artifact-dir "$work" \
    --hub "$hub" --device "$device" --enroll --exec-policy account "$@"
say "done: @NAME@ is connected to $hub and starts with the computer. Tell your AI to use \"@NAME@\"."
