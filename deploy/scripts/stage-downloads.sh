#!/usr/bin/env bash
# Lay down the builds a hub hands to joining machines (`/join`, `/dist`) from one commit's
# release artifacts, in the layout downloads.rs reads: the archive for every target, the three
# installers (Linux, macOS as install-devagotchi-macos.sh, Windows), SHA256SUMS listing them
# all, VERSION, and MISSING when a macOS archive is not there. The same set is what a GitHub
# release publishes beside dist's files (release.yml, free-edition D8).
#
#   deploy/scripts/stage-downloads.sh [--release] ARTIFACTS_DIR VERSION OUT_DIR
#
# ARTIFACTS_DIR holds dist's archives and their .sha256 files, as the release workflow's
# `artifacts-build-local-*` artifacts unpack (image.yml, before the hub image is built); each
# archive is checked against its .sha256. The Linux and Windows archives must all be there. The
# macOS ones are taken when they are: the hub image does not need the macOS builds to succeed
# (release.yml `custom-hub-image`, 2026-12-23), because GitHub's macOS runners sometimes never
# start. Each macOS archive that is not there gets a line `<archive> <release page>` in MISSING,
# so the hub tells a Mac that this build has no Mac download and where to get one; the release
# page is $GITHUB_SERVER_URL/$GITHUB_REPOSITORY/releases/latest (GitHub Actions sets both in
# every job; a run elsewhere sets them by hand). The installers come from this checkout, the
# same commit. OUT_DIR is made, and must be new or empty.
#
# --release: every archive must be there, macOS's too, so a GitHub release is always complete.
# Its installers are the release's own, run with no arguments by the one line per OS
# (`curl -fsSL …/releases/latest/download/install-devagotchi.sh | sh` on Linux and macOS,
# `irm …ps1 | iex`). Each is stamped with VERSION (its `RELEASE=''` and `$Release = ''` lines), so it fetches the
# archive of that very release and checks it against that release's SHA256SUMS. A hub's copies
# are not stamped: its join script always names the version.
set -euo pipefail
release=0
if [ "${1:-}" = --release ]; then release=1; shift; fi
usage='usage: stage-downloads.sh [--release] ARTIFACTS_DIR VERSION OUT_DIR'
artifacts=${1:?$usage}
version=${2:?$usage}
out=${3:?$usage}
root=$(cd "$(dirname "$0")/../.." && pwd)
die() { echo "stage-downloads: $*" >&2; exit 1; }

# The version goes into the join script as is: downloads.rs holds it to the same rule.
[[ $version =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$ ]] || die "VERSION $version is not a plain version"
[ -d "$artifacts" ] || die "$artifacts is not a directory"
mkdir -p "$out"
[ -z "$(ls -A "$out")" ] || die "$out is not empty"

required="devagotchi-x86_64-unknown-linux-gnu.tar.xz devagotchi-aarch64-unknown-linux-gnu.tar.xz
devagotchi-x86_64-pc-windows-msvc.zip devagotchi-aarch64-pc-windows-msvc.zip"
macos="devagotchi-aarch64-apple-darwin.tar.xz devagotchi-x86_64-apple-darwin.tar.xz"
if [ $release = 1 ]; then required="$required $macos"; macos=""; fi

# Copy one archive into OUT_DIR once its .sha256 vouches for it; false when it is not there.
take() {
    local archive=$1 found expected actual
    found=$(find "$artifacts" -type f -name "$archive" | head -n 1)
    [ -n "$found" ] || return 1
    [ -f "$found.sha256" ] || die "no $archive.sha256 beside $found"
    expected=$(cut -d' ' -f1 < "$found.sha256" | tr 'A-F' 'a-f') || die "cannot read $found.sha256"
    actual=$(sha256sum "$found" | cut -d' ' -f1) || die "cannot hash $found"
    [ "$expected" = "$actual" ] || die "$archive has sha256 $actual, its .sha256 says $expected"
    cp "$found" "$out/$archive" || die "cannot copy $found"
}
for archive in $required; do
    take "$archive" || die "no $archive in $artifacts"
done
missing=()
for archive in $macos; do
    take "$archive" || missing+=("$archive")
done
if [ ${#missing[@]} -gt 0 ]; then
    [ -n "${GITHUB_SERVER_URL:-}" ] && [ -n "${GITHUB_REPOSITORY:-}" ] \
        || die "no ${missing[*]} in $artifacts, and GITHUB_SERVER_URL and GITHUB_REPOSITORY are not set to say where the release page is"
    page="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/releases/latest"
    # The page goes into the join script as is: downloads.rs holds it to the same rule.
    [[ $page =~ ^https://[A-Za-z0-9.:/_~-]{1,192}$ ]] || die "the release page $page is not a plain https URL"
    printf "%s $page\n" "${missing[@]}" > "$out/MISSING"
    echo "stage-downloads: this run has no macOS build (${missing[*]}), so a Mac that joins this hub is sent to $page" >&2
fi
cp "$root/deploy/linux/install-devagotchi.sh" "$root/deploy/windows/install-devagotchi.ps1" "$out/"
# The Mac's installer under its own name: the Linux one hands a Mac to it (and the hub's
# scripts fetch it on Darwin).
cp "$root/deploy/macos/install-devagotchi.sh" "$out/install-devagotchi-macos.sh"
if [ $release = 1 ]; then
    # The version is plain (checked above), so it goes into sed's replacement as is.
    sed -i "s/^RELEASE=''\$/RELEASE='$version'/" "$out/install-devagotchi.sh" "$out/install-devagotchi-macos.sh"
    sed -i "s/^\\\$Release = ''/\$Release = '$version'/" "$out/install-devagotchi.ps1"
    grep -qx "RELEASE='$version'" "$out/install-devagotchi.sh" || die "install-devagotchi.sh has no RELEASE='' line to stamp"
    grep -qx "RELEASE='$version'" "$out/install-devagotchi-macos.sh" || die "install-devagotchi-macos.sh has no RELEASE='' line to stamp"
    grep -q "^\\\$Release = '$version'" "$out/install-devagotchi.ps1" || die "install-devagotchi.ps1 has no \$Release = '' line to stamp"
fi
printf '%s\n' "$version" > "$out/VERSION"
(cd "$out" && sha256sum -- devagotchi-* install-devagotchi* > SHA256SUMS)
chmod 0755 "$out"
chmod 0644 "$out"/*
echo "stage-downloads: $(wc -l < "$out/SHA256SUMS") files for $version in $out" >&2
cat "$out/SHA256SUMS" >&2
