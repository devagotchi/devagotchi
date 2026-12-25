#!/bin/sh
# Ad-hoc sign the macOS binaries in dist's archives, after dist's strip, and check them
# (release.yml, build-local-artifacts on a macOS runner; plans/macos.md MAC7).
#
#   deploy/scripts/macos-sign-archives.sh DISTRIB_DIR [MANIFEST...]
#
# Apple silicon runs only signed code. The linker signs what it links (ad hoc), but the dist
# profile strips symbols after linking (Cargo.toml [profile.dist] strip), and a binary changed
# after its signature no longer verifies. So every Mach-O file in each *-apple-darwin.tar.xz
# in DISTRIB_DIR is signed again ad hoc (`codesign --force --sign -`) and checked with
# `codesign --verify --strict`; the archive is packed again with the same entries in the same
# order, its .sha256 rewritten, and the old checksum replaced by the new one in each MANIFEST
# (dist's manifests name it). Nothing is Developer ID signed or notarized: a file fetched with
# curl carries no quarantine attribute, so Gatekeeper does not assess it. POSIX sh.
set -eu
dir=${1:?usage: macos-sign-archives.sh DISTRIB_DIR [MANIFEST...]}
shift
die() { echo "macos-sign-archives: $*" >&2; exit 1; }
[ "$(uname -s)" = Darwin ] || die "runs on macOS (it needs codesign)"
# Absolute: each archive is packed again from inside its unpacked copy (cd below).
absolute=$(cd "$dir" && pwd) || die "no directory $dir"
dir=$absolute
found=0
for archive in "$dir"/*-apple-darwin.tar.xz; do
    [ -f "$archive" ] || continue
    found=$((found + 1))
    name=$(basename "$archive")
    [ -f "$archive.sha256" ] || die "no $name.sha256 beside $archive"
    old=$(cut -d' ' -f1 < "$archive.sha256" | tr 'A-F' 'a-f')
    [ "$old" = "$(shasum -a 256 "$archive" | cut -d' ' -f1)" ] || die "$name does not match its .sha256 before signing"
    work=$(mktemp -d)
    tar -tJf "$archive" > "$work.entries"
    tar -xpJf "$archive" -C "$work"
    find "$work" -type f > "$work.files"
    signed=0
    while IFS= read -r file; do
        case $(file -b "$file") in
            Mach-O*)
                codesign --force --sign - "$file"
                codesign --verify --strict --verbose=2 "$file"
                echo "macos-sign-archives: $name: ${file#"$work"/} signed ad hoc and verified" >&2
                signed=$((signed + 1))
                ;;
        esac
    done < "$work.files"
    [ "$signed" -gt 0 ] || die "$name holds no Mach-O file"
    # The same entries in the same order, no recursion, and none of macOS's AppleDouble files.
    (cd "$work" && COPYFILE_DISABLE=1 tar -cJn -f "$archive.new" -T "$work.entries")
    [ "$(tar -tJf "$archive.new")" = "$(cat "$work.entries")" ] || die "$name packed again holds other entries"
    mv -f "$archive.new" "$archive"
    rm -rf "$work" "$work.entries" "$work.files"
    new=$(shasum -a 256 "$archive" | cut -d' ' -f1)
    # Only the line that names the old checksum: dist's .sha256 ends with a blank line, and a
    # pattern that also matches an empty start wrote the new checksum there a second time.
    sed "s/^$old/$new/" "$archive.sha256" > "$archive.sha256.new" && mv -f "$archive.sha256.new" "$archive.sha256"
    named=$(cut -d' ' -f1 < "$archive.sha256" | tr 'A-F' 'a-f' | grep .) || true
    if [ "$named" != "$new" ]; then
        die "$name.sha256 does not name $new alone after signing"
    fi
    for manifest in "$@"; do
        [ -f "$manifest" ] || continue
        sed "s/$old/$new/g" "$manifest" > "$manifest.new" && mv -f "$manifest.new" "$manifest"
    done
    echo "macos-sign-archives: $name sha256 $old -> $new" >&2
done
[ "$found" -gt 0 ] || die "no *-apple-darwin.tar.xz in $dir"
