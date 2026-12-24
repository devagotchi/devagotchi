#!/usr/bin/env bash
# Deploy the newest image of the tag the hub follows (DEVAGOTCHI_TRACK in .env), pinned by
# digest, and keep it only if the hub answers healthy; otherwise go back to the digest that
# ran before and never try that one again. The systemd timer install.sh writes runs this
# every 5 minutes, and its path unit as soon as the operator asks for something (below);
# `--now` also makes sure the pinned image runs and is healthy.
#
# The deploy files come from GitHub with the image (deploy from GitHub only): a new image's
# `org.opencontainers.image.revision` label names the commit it was built from, and
# compose.yaml, update.sh and backup.sh are fetched from that same commit
# (DEVAGOTCHI_FILES_BASE/<commit>/deploy/compose/, raw.githubusercontent.com by default),
# checked to read with this .env, and swapped in with the image. If the hub is not healthy,
# the files that ran before go back with the image that ran before. An image whose label
# names no commit keeps the files here.
#
# The operator steers it from Cloud Admin › Settings › Updates, through one folder shared with
# the hub and nothing else (.ai/areas/deploy/operator-controlled-updates.md, "The handshake"):
# <dir>/control/, the hub's /var/lib/devagotchi-updates, owned by the hub's user (uid 65532).
# The hub writes wish.json there: the channel (release is :latest, main is :main, tag vX.Y.Z
# is :X.Y.Z, of the image repository DEVAGOTCHI_TRACK names), a pause, and three asks, each
# answered once: update now, roll back to the image that ran before, back up now. This script
# reads it at the start of a run and writes status.json at the end of every run: what runs,
# what a roll back would return to, the channel's newest image and the commits between them
# (GitHub's compare), each update and rollback with its reason, and each backup (backup.sh
# records them). Both need jq, which install.sh installs. A host install.sh set up before any
# of this gets the folder, jq and the path unit from the first run an update brings (below);
# without the folder or jq the updates go on as before, and the screen hears nothing.
set -euo pipefail
log() { printf 'devagotchi-hub-update: %s\n' "$*"; }
warn() { log "$@" >&2; }
env_get() { sed -n "s/^$1=//p" .env | tail -1; }
env_set() {
  awk -v k="$1" -v v="$2" 'BEGIN { done = 0 }
    index($0, k "=") == 1 { print k "=" v; done = 1; next } { print }
    END { if (!done) print k "=" v }' .env > .env.new
  chmod 600 .env.new && mv .env.new .env
}

# ---- The handshake with the hub: functions only. A test sources this file to run them on a
# folder of its own (nothing after the line that returns runs then). They use $state, this
# updater's own records (root's alone), and $control, the folder the hub shares.

# $1 as a JSON string on one line (this script's own words, digests and paths).
json_str() {
  local s
  s=$(printf '%s' "$1" | tr '\n\r\t' '   ' | tr -d '\000-\037')
  s=${s//\\/\\\\}
  s=${s//\"/\\\"}
  printf '"%s"' "$s"
}
json_or_null() { if [[ -n "$1" ]]; then json_str "$1"; else printf null; fi; }

# The digest of an image reference (repo@sha256:…), as status.json names an image.
digest_of() { if [[ "$1" == *@sha256:* ]]; then printf '%s' "${1#*@}"; fi; }

# The commit image $1 was built from, when its label names one.
image_revision() {
  local rev
  rev=$(docker image inspect --format '{{index .Config.Labels "org.opencontainers.image.revision"}}' "$1" 2>/dev/null || true)
  if [[ "$rev" =~ ^[0-9a-f]{40}$ ]]; then printf '%s' "$rev"; fi
}

# One event, as status.json's `last` and each entry of its `history`: $1 unix seconds, $2 the
# outcome (deployed, unchanged, rolled_back, failed or paused), $3 the image it is about (a
# reference: what deployed, what a rollback returned to, what failed, or what runs), $4 its
# commit, $5 why, in words (a rollback's names the image it undid: undone below).
event_json() {
  printf '{"at":%s,"outcome":"%s","digest":%s,"revision":%s,"reason":%s}' "$1" "$2" \
    "$(json_or_null "$(digest_of "$3")")" "$(json_or_null "$4")" "$(json_or_null "$5")"
}

# A rollback's reason: the image it undid ($1, a reference), its commit ($2) and why ($3).
undone() {
  local name rev=""
  name=$(digest_of "$1")
  if [[ "$2" =~ ^[0-9a-f]{40}$ ]]; then rev=" (rev ${2:0:7})"; fi
  printf 'undid %s%s: %s' "${name:-$1}" "$rev" "$3"
}

# The image repository a track names, without its tag or digest
# (localhost:5055/devagotchi:main is localhost:5055/devagotchi).
image_repo() {
  local ref="${1%%@*}"
  if [[ "${ref##*/}" == *:* ]]; then ref="${ref%:*}"; fi
  printf '%s' "$ref"
}

# The tag channel $1 picks; $2 is the version the tag channel pins (v0.2.0 picks 0.2.0).
channel_tag() {
  case "$1" in
    release) printf latest ;;
    main) printf main ;;
    tag) printf '%s' "${2#v}" ;;
  esac
}

# The channel track $1 follows, and the version it pins, as "channel version": `release`
# (:latest), `main` (:main), `tag vX.Y.Z` (:X.Y.Z), or `track` for an image named outright
# (another tag, or a digest).
track_channel() {
  local last="${1##*/}" tag=latest
  if [[ -z "$1" || "$1" == *@* ]]; then printf 'track '; return 0; fi
  if [[ "$last" == *:* ]]; then tag="${last##*:}"; fi
  case "$tag" in
    latest) printf 'release ' ;;
    main) printf 'main ' ;;
    *) if [[ "$tag" =~ ^[0-9]+\.[0-9]+\.[0-9]+ ]]; then printf 'tag v%s' "$tag"; else printf 'track '; fi ;;
  esac
}

# wish.json as the contract has it, one field a line (empty when unset): the channel, its
# tag, the pause, update_now, roll_back, backup_now. Anything else is an error that names what
# does not read. Fields this script does not use (`by`, `at`) are not checked.
wish_check='
  def ask: . == null or (type == "string" and test("^[A-Za-z0-9._:-]{1,128}$"));
  if type != "object" then error("it is not a JSON object")
  elif ((.channel // null) | . == null or . == "release" or . == "main" or . == "tag") | not
    then error("channel is release, main or tag")
  elif ((.tag // null) | . == null or (type == "string" and test("^v[0-9]+\\.[0-9]+\\.[0-9]+(-[0-9A-Za-z.-]+)?$"))) | not
    then error("tag is a version such as v0.2.0")
  elif .channel == "tag" and (.tag | type) != "string" then error("the tag channel names its tag")
  elif ((.paused // false) | type) != "boolean" then error("paused is true or false")
  elif ((.update_now | ask) and (.roll_back | ask) and (.backup_now | ask)) | not
    then error("update_now, roll_back and backup_now are each null or one short word")
  else .channel // "", .tag // "", (.paused // false | tostring), .update_now // "", .roll_back // "", .backup_now // ""
  end'

# Copy the hub's file $1 to $2: never through a link, never waiting on a pipe, 64 KiB at most.
# The folder is the hub's, and this script runs as root.
copy_in() {
  [[ -f "$1" && ! -L "$1" ]] \
    && timeout 10 dd if="$1" of="$2" iflag=nofollow,nonblock bs=65536 count=1 status=none 2>/dev/null
}

# The operator's wish, into the wish_* variables. One that does not read as the contract says
# is ignored, with the reason logged, as if there were none.
wish_channel="" wish_tag="" wish_paused=false wish_update_now="" wish_roll_back="" wish_backup_now=""
read_wish() {
  local file="$control/wish.json" copy="$state/wish.json" fields why
  local -a f
  wish_channel="" wish_tag="" wish_paused=false wish_update_now="" wish_roll_back="" wish_backup_now=""
  rm -f "$copy"
  if [[ ! -e "$file" && ! -L "$file" ]]; then return 0; fi
  if ! copy_in "$file" "$copy"; then
    rm -f "$copy"
    log "control/wish.json is not a plain file it can read; the operator's wish is ignored"
    return 0
  fi
  if ! fields=$(jq -r "$wish_check" "$copy" 2>"$state/wish.err"); then
    why=$(sed -n 's/^jq: error.*): //p; s/^.*\(parse error.*\)$/\1/p' "$state/wish.err" | head -1)
    log "control/wish.json does not read as the operator's wish (${why:-not JSON}); ignored"
    return 0
  fi
  mapfile -t f <<<"$fields"
  wish_channel="${f[0]:-}" wish_tag="${f[1]:-}" wish_paused="${f[2]:-false}"
  wish_update_now="${f[3]:-}" wish_roll_back="${f[4]:-}" wish_backup_now="${f[5]:-}"
}

# Whether wish.json is still the one read_wish read: the hub may write another while a run
# goes on, and the path unit does not start a run that is already running.
wish_unchanged() {
  local now="$state/wish.now"
  rm -f "$now"
  copy_in "$control/wish.json" "$now" || rm -f "$now"
  if [[ -f "$now" && -f "$state/wish.json" ]]; then cmp -s "$now" "$state/wish.json"
  else [[ ! -f "$now" && ! -f "$state/wish.json" ]]; fi
}

# The asks answered: the newest nonce of each (update_now, roll_back, backup_now), kept with
# this updater's records, not in the hub's folder.
done_get() { if [[ -f "$state/done-$1" ]]; then cat "$state/done-$1"; fi; }
done_set() { printf '%s' "$2" > "$state/done-$1"; }
# Whether the wish asks $1 with a nonce ($2) not answered yet.
asks() { [[ -n "$2" && "$2" != "$(done_get "$1")" ]]; }

# The image that ran before image $1, from the `deployed` log (newest last: "time image
# commit"): going back from the newest line naming $1 (from the newest line when none does),
# the first line naming another image that is not marked bad. "image|commit", or nothing.
previous_deployed() {
  local ref rev started=true
  if [[ ! -f "$state/deployed" ]]; then return 0; fi
  if awk -v r="$1" '$2 == r { f = 1 } END { exit !f }' "$state/deployed"; then started=false; fi
  while read -r _ ref rev; do
    if [[ "$ref" == "$1" ]]; then started=true; continue; fi
    $started || continue
    [[ -n "$ref" ]] || continue
    if grep -qxF "$ref" "$state/bad" 2>/dev/null; then continue; fi
    printf '%s|%s' "$ref" "${rev:-}"
    return 0
  done < <(tac "$state/deployed")
}

# When image $1 started running and the commit it came from, from the newest `deployed` line
# naming it: "unix seconds|commit", either may be empty.
deployed_line() {
  local at ref rev since
  if [[ ! -f "$state/deployed" ]]; then return 0; fi
  while read -r at ref rev; do
    if [[ "$ref" == "$1" ]]; then
      since=$(date -u -d "$at" +%s 2>/dev/null || true)
      printf '%s|%s' "$since" "${rev:-}"
      return 0
    fi
  done < <(tac "$state/deployed")
}

# Append event $1 (event_json) to the history, unless it repeats the newest entry but for its
# time (a failure that persists, a pause that holds). The newest 500 are kept.
history_append() {
  local file="$state/history" last=""
  if [[ -f "$file" ]]; then last=$(tail -n 1 "$file"); fi
  if [[ -n "$last" && "${last#*,}" == "${1#*,}" ]]; then return 0; fi
  printf '%s\n' "$1" >> "$file"
  if (( $(wc -l < "$file") > 1000 )); then tail -n 500 "$file" > "$file.new" && mv "$file.new" "$file"; fi
}

# The newest $2 records of file $1 (a JSON object a line, newest last), newest first. A line
# that does not read is left out.
records() {
  if [[ -f "$1" ]]; then
    tail -n 500 "$1" | jq -cRn --argjson n "$2" '[inputs | fromjson? | objects] | reverse | .[:$n]'
  else
    printf '[]'
  fi
}

# The GitHub repository the images are built from, whose compare the notes come from: the one
# the deploy files come from ($1, DEVAGOTCHI_FILES_BASE), else image $2's source label, else
# .env's DEVAGOTCHI_REPO, else devagotchi/devagotchi.
notes_repo() {
  local raw='^https://raw\.githubusercontent\.com/([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)/*$'
  local github='^https://github\.com/([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)$' name='^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$' src
  if [[ "$1" =~ $raw ]]; then printf '%s' "${BASH_REMATCH[1]}"; return 0; fi
  src=$(docker image inspect --format '{{index .Config.Labels "org.opencontainers.image.source"}}' "$2" 2>/dev/null || true)
  src="${src%/}"; src="${src%.git}"
  if [[ "$src" =~ $github ]]; then printf '%s' "${BASH_REMATCH[1]}"; return 0; fi
  src=$(env_get DEVAGOTCHI_REPO 2>/dev/null || true)
  if [[ "$src" =~ $name ]]; then printf '%s' "$src"; else printf devagotchi/devagotchi; fi
}

github_get() { curl -fsSL -m 20 -H 'Accept: application/vnd.github+json' "$1"; }

# What commit $3 changes over commit $2 in GitHub repository $1: each commit's title, newest
# first, 50 at most, as a JSON array; `[]` when GitHub cannot say (the run goes on). Kept for
# the pair, so a run every 5 minutes asks GitHub once. DEVAGOTCHI_GITHUB_API points elsewhere
# (the deploy-script tests serve it locally).
fetch_notes() {
  local api="${DEVAGOTCHI_GITHUB_API:-https://api.github.com}" cache="$state/notes-$2-$3.json"
  local url body="" total last page notes
  if [[ -s "$cache" ]]; then cat "$cache"; return 0; fi
  url="$api/repos/$1/compare/$2...$3?per_page=100"
  if body=$(github_get "$url" 2>/dev/null) && total=$(jq -er '.total_commits | numbers' <<<"$body" 2>/dev/null); then
    # Oldest first, 100 a page: the newest 50 are on the last page, and the one before it
    # when the last has fewer than 50.
    if (( total > 100 )); then
      last=$(( (total + 99) / 100 ))
      body=$(github_get "$url&page=$last" 2>/dev/null) || body=""
      if [[ -n "$body" ]] && (( total % 100 != 0 && total % 100 < 50 )); then
        if page=$(github_get "$url&page=$((last - 1))" 2>/dev/null); then
          body=$(printf '%s\n%s\n' "$page" "$body" | jq -cs '{commits: [.[].commits[]]}' 2>/dev/null) || body=""
        else
          body=""
        fi
      fi
    fi
    if [[ -n "$body" ]] && notes=$(jq -c '[.commits[] | {revision: .sha, title: (.commit.message | split("\n")[0] | rtrimstr("\r"))}]
        | reverse | .[:50]' <<<"$body" 2>/dev/null); then
      rm -f "$state"/notes-*.json
      printf '%s\n' "$notes" > "$cache"
      printf '%s' "$notes"
      return 0
    fi
  fi
  warn "GitHub did not say what $3 changes over $2 in $1 ($api); the notes stay empty"
  printf '[]'
}

# Put file $1 (written under $state) in the control folder as $2, for the hub: a new file made
# there (never one the hub made, never through a link), given to the hub's user, renamed into
# place.
publish() {
  local tmp
  if ! tmp=$(mktemp "$control/.$2.XXXXXXXX" 2>/dev/null); then warn "could not write in $control"; return 0; fi
  if dd if="$1" of="$tmp" oflag=nofollow status=none 2>/dev/null \
      && chown -h 65532:65532 "$tmp" && mv -fT "$tmp" "$control/$2"; then
    return 0
  fi
  rm -f "$tmp"
  warn "could not put control/$2 in place for the hub"
}

# status.json for the hub. $1 the image that runs (a reference), $2 the track, $3 whether
# updates are paused (true or false), $4 and $5 the channel's newest image and its commit, $6
# this run's event (event_json), $7 where the deploy files come from (DEVAGOTCHI_FILES_BASE).
write_status() {
  local running="$1" track="$2" paused="$3" newest="$4" newest_rev="$5" last="$6" files_base="$7"
  local channel tag since="" rev="" previous="" previous_rev="" notes='[]' out="$state/status.json"
  read -r channel tag <<<"$(track_channel "$track")"
  if [[ -n "$running" ]]; then
    IFS='|' read -r since rev <<<"$(deployed_line "$running")"
    IFS='|' read -r previous previous_rev <<<"$(previous_deployed "$running")"
  fi
  if [[ -n "$running" && -z "$rev" ]]; then rev=$(image_revision "$running"); fi
  [[ "$since" =~ ^[0-9]+$ ]] || since=""
  [[ "$rev" =~ ^[0-9a-f]{40}$ ]] || rev=""
  [[ "$previous_rev" =~ ^[0-9a-f]{40}$ ]] || previous_rev=""
  [[ "$newest_rev" =~ ^[0-9a-f]{40}$ ]] || newest_rev=""
  if [[ "$newest" == "$running" || "$newest" != *@sha256:* ]]; then newest="" newest_rev=""; fi
  if [[ -n "$newest" && -n "$rev" && -n "$newest_rev" && "$rev" != "$newest_rev" ]]; then
    notes=$(fetch_notes "$(notes_repo "$files_base" "$newest")" "$rev" "$newest_rev")
    jq -e 'type == "array"' <<<"$notes" >/dev/null 2>&1 || notes='[]'
  fi
  if ! jq -n \
      --argjson checked_at "$(date +%s)" --arg track "$track" --arg channel "$channel" \
      --arg tag "$tag" --argjson paused "$paused" \
      --arg running "$(digest_of "$running")" --arg running_rev "$rev" --arg since "$since" \
      --arg newest "$(digest_of "$newest")" --arg newest_rev "$newest_rev" \
      --arg previous "$(digest_of "$previous")" --arg previous_rev "$previous_rev" --argjson last "$last" \
      --arg update_now "$(done_get update_now)" --arg roll_back "$(done_get roll_back)" \
      --arg backup_now "$(done_get backup_now)" \
      --argjson history "$(records "$state/history" 50)" \
      --argjson backups "$(records "$state/backups" 20)" --argjson notes "$notes" '
      def n: if . == "" then null else . end;
      {checked_at: $checked_at, track: $track, channel: $channel, tag: ($tag | n), paused: $paused,
       running: (if $running == "" then null else
         {digest: $running, revision: ($running_rev | n), since: ($since | n | if . == null then null else tonumber end)} end),
       newest: (if $newest == "" then null else {digest: $newest, revision: ($newest_rev | n)} end),
       previous: (if $previous == "" then null else {digest: $previous, revision: ($previous_rev | n)} end),
       last: $last,
       done: {update_now: ($update_now | n), roll_back: ($roll_back | n), backup_now: ($backup_now | n)},
       history: $history, backups: $backups, notes: $notes}' > "$out"; then
    warn "could not write status.json"
    return 0
  fi
  publish "$out" status.json
}

# ---- What the handshake needs on the host, made by install.sh and, on a host install.sh set
# up before it, by the first run of this script an update brings (with the compose.yaml that
# mounts the folder). install.sh calls these too: one definition of each.

# The control folder ($control), the hub's user's alone: made when missing, given back to uid
# 65532 with mode 0700 when it is not (Docker makes a missing one root's). Never through a
# link: a `control` that is a link, or not a directory, is refused.
ensure_control() {
  local was
  if [[ -L "$control" ]]; then log "$control is a link, refused: the hub's folder is a directory here"; return 1; fi
  if [[ -e "$control" && ! -d "$control" ]]; then log "$control is not a directory, refused"; return 1; fi
  if [[ ! -e "$control" ]]; then
    if ! install -d -o 65532 -g 65532 -m 0700 "$control"; then log "could not make $control"; return 1; fi
    log "made $control, the hub's user's (uid 65532, 0700)"
    return 0
  fi
  was=$(stat -c '%u:%g %a' "$control")
  if [[ "$was" != "65532:65532 700" ]]; then
    if ! { chown -h 65532:65532 "$control" && chmod 0700 "$control"; }; then log "could not give $control to the hub's user"; return 1; fi
    log "gave $control to the hub's user, 0700 (it was $was)"
  fi
}

# jq, which the handshake reads and writes with: installed when it is missing and apt-get is
# here. One that fails is not tried again for an hour; the updates go on meanwhile, as before.
ensure_jq() {
  local failed="$state/jq-install-failed"
  if command -v jq >/dev/null 2>&1; then return 0; fi
  if ! command -v apt-get >/dev/null 2>&1; then return 1; fi
  if [[ -n "$(find "$failed" -mmin -60 2>/dev/null)" ]]; then return 1; fi
  log "jq is missing: installing it (apt-get install jq)"
  if DEBIAN_FRONTEND=noninteractive apt-get install -y jq >&2 \
      || { DEBIAN_FRONTEND=noninteractive apt-get update -q >&2 && DEBIAN_FRONTEND=noninteractive apt-get install -y jq >&2; }; then
    if command -v jq >/dev/null 2>&1; then rm -f "$failed"; log "installed jq"; return 0; fi
  fi
  touch "$failed"
  log "could not install jq; the updates go on without Cloud Admin's Updates screen, and it is tried again in an hour"
  return 1
}

# The path unit that starts the updater as soon as the operator asks: it watches the stack in
# directory $1's control/wish.json and starts the timer's service.
systemd_dir="${DEVAGOTCHI_SYSTEMD_DIR:-/etc/systemd/system}"
path_unit() {
  printf '%s\n' "[Unit]" \
    "Description=Run the Devagotchi hub's updater when the operator asks (Cloud Admin, Settings, Updates)" \
    "[Path]" "PathChanged=$1/control/wish.json" "Unit=devagotchi-hub-update.service" \
    "[Install]" "WantedBy=paths.target"
}
install_path_unit() {
  path_unit "$1" > "$systemd_dir/devagotchi-hub-update.path" \
    && systemctl daemon-reload && systemctl enable --now devagotchi-hub-update.path
}
# Written and enabled when it is missing on a host whose timer runs this stack ($dir): never on
# a stack that runs without the timer (install.sh --no-timer).
ensure_path_unit() {
  if [[ -e "$systemd_dir/devagotchi-hub-update.path" ]]; then return 0; fi
  if ! grep -qxF "Environment=DEVAGOTCHI_DIR=$dir" "$systemd_dir/devagotchi-hub-update.service" 2>/dev/null; then return 0; fi
  if ! command -v systemctl >/dev/null 2>&1; then return 0; fi
  log "devagotchi-hub-update.path is missing: installing it, so the operator's asks act within seconds"
  if install_path_unit "$dir" >&2; then log "installed and enabled devagotchi-hub-update.path"
  else log "could not install devagotchi-hub-update.path; the timer still runs every 5 minutes"; fi
}

# ---- Postgres's image (POA&M 319; commercial-launch 2.1; ai-operated-deployment S3): the official
# Postgres image with pgvector added (Docker Hub's pgvector/pgvector, Debian bookworm, pinned by
# digest), one per major the project runs, so every hub's database can search by meaning. Each is
# its major's official image with the extension's files added: the same PostgreSQL, data
# directory and user, so a stack moved to it opens its data as it was
# (tests/postgres_vector_in_place.sh). The one definition: install.sh writes a stack's image from
# it (env.sh), and this script's runs move a stack whose .env still names a stock image
# (postgres_with_vector, below).
POSTGRES_19="pgvector/pgvector:pg19-bookworm@sha256:986cfc0c9d6b25fd349053f44464ca2b0799593ceecadc47faf67c99059e8e61"
POSTGRES_18="pgvector/pgvector:pg18-bookworm@sha256:a4ef0e037c156e06c65a59e5633ef42cb70bf7c4008a48b2d36ebad76aa34784"

# The image $1 moves to: its major's pgvector image when $1 is a stock image the project wrote
# before (install.sh's line in .env, or compose.yaml's default), else $1 itself: an image the
# operator chose is theirs, and is kept.
with_vector() {
  case "$1" in
    postgres:18-bookworm@sha256:5c4783a8cc3f0074912164f94dfa1be4e043438f0f707cf968d7af9a0d31a2c8) printf '%s' "$POSTGRES_18" ;;
    postgres:19-bookworm@sha256:f8b826440669ad283328d2ac8326682539eddd91867904ad5abf4ec19269d241) printf '%s' "$POSTGRES_19" ;;
    *) printf '%s' "$1" ;;
  esac
}

# The image install.sh writes for the stack whose .env is $1: a new stack's (no .env yet), or one
# started over ($2, install.sh --reset, its data deleted), runs the project's major
# (deploy/postgres.version); a stack installed before the line was written runs 18
# (compose.yaml's default then) and keeps its major, so an update never changes the major under
# its data; any other keeps its own, moved to pgvector when it was a stock image (with_vector).
postgres_image_for() {
  local file="$1" starting_over="${2:-}" prior
  if [[ -n "$starting_over" || ! -f "$file" ]]; then
    printf '%s' "$POSTGRES_19"
    return
  fi
  prior=$(sed -n 's/^DEVAGOTCHI_POSTGRES_IMAGE=//p' "$file" | tail -1 | tr -d "'\"")
  with_vector "${prior:-$POSTGRES_18}"
}

# ---- The product's hosts (install.sh --hosts SITE; ADR 0011): the hub's names for its parts,
# which install.sh writes to .env once. The hub keeps every name on its own list (Cloud Admin ›
# Settings › Domains) and Caddy gets each one's certificate on its first visit, so nothing here
# edits .env per name.

# The hub's hosts for site $1, as JSON.
site_hub_hosts() {
  printf '{"site":"%s","auth":"auth.%s","mcp":"mcp.%s","api":"api.%s","ops":"ops.%s"}' "$1" "$1" "$1" "$1" "$1"
}

# ---- The server's public IPv4 address (DEVAGOTCHI_HUB_PUBLIC_IPV4, POA&M 96: every host's A
# record points there, and the hub keeps them at its DNS provider), found only when it is
# certain. The one definition: install.sh finds it with this on a first install without --ip,
# and this script on a stack installed before the setting. IPv6 is never found, only given.

# Whether $1 is a public IPv4 address: not private (RFC 1918), loopback, link-local, shared
# (CGNAT, 100.64/10), "this network", multicast or reserved.
public_ipv4() {
  local a b c d
  [[ "$1" =~ ^[0-9]{1,3}(\.[0-9]{1,3}){3}$ ]] || return 1
  IFS=. read -r a b c d <<<"$1"
  a=$((10#$a)) b=$((10#$b)) c=$((10#$c)) d=$((10#$d))
  (( a <= 255 && b <= 255 && c <= 255 && d <= 255 )) || return 1
  if (( a == 0 || a == 10 || a == 127 || a >= 224 )); then return 1; fi
  if (( (a == 172 && b >= 16 && b <= 31) || (a == 192 && b == 168) || (a == 169 && b == 254) \
      || (a == 100 && b >= 64 && b <= 127) )); then return 1; fi
}
# This server's public IPv4 address, when it is certain: of the addresses name $1 resolves to
# here (getent ahostsv4), the one that is also an address of this host's own interfaces (ip,
# global scope), when exactly one is and it is public. Prints it; or prints why not, and fails.
derive_public_ipv4() {
  local resolved own ip list
  local -a mine=()
  if ! command -v getent >/dev/null 2>&1 || ! command -v ip >/dev/null 2>&1; then
    printf 'getent or ip is not on this server to find it'
    return 1
  fi
  resolved=$(getent ahostsv4 "$1" 2>/dev/null | awk '{ print $1 }' | sort -u | grep . || true)
  if [[ -z "$resolved" ]]; then printf '%s resolves to no IPv4 address here' "$1"; return 1; fi
  own=$(ip -4 -o addr show scope global 2>/dev/null | awk '{ sub(/\/.*/, "", $4); print $4 }' | sort -u)
  for ip in $resolved; do
    if grep -qxF "$ip" <<<"$own"; then mine+=("$ip"); fi
  done
  list="${resolved//$'\n'/, }"
  if (( ${#mine[@]} == 0 )); then
    printf '%s resolves to %s, not an address of this server (behind NAT or a proxy, set it: install.sh --ip)' "$1" "$list"
    return 1
  fi
  if (( ${#mine[@]} > 1 )); then
    printf '%s resolves to more than one address of this server (%s): set the one it is reached at with install.sh --ip' "$1" "${mine[*]}"
    return 1
  fi
  if ! public_ipv4 "${mine[0]}"; then
    printf '%s resolves to %s, an address of this server that is not public (behind NAT or a proxy, set it: install.sh --ip)' "$1" "${mine[0]}"
    return 1
  fi
  printf '%s' "${mine[0]}"
}

# The services that read the server's public address (DEVAGOTCHI_HUB_PUBLIC_IPV4) when they are
# made, for the stack whose .env is here: the hub (its list of names, which /tls/ask approves) and,
# unless the edge is outside the stack, Caddy, whose default_sni is the name a handshake with no
# name (a browser on the bare IP) is served (POA&M 108). Both are made again when it changes.
address_users() {
  printf '%s\n' hub
  [[ "$(env_get DEVAGOTCHI_EDGE | tr -d "'\"")" == external ]] || printf '%s\n' caddy
}

# Sourced to test the functions above: nothing below runs.
[[ "${BASH_SOURCE[0]}" == "$0" ]] || return 0

dir="${DEVAGOTCHI_DIR:-/opt/devagotchi-hub}"
cd "$dir"
state="${DEVAGOTCHI_UPDATE_STATE:-/var/lib/devagotchi-hub-update}"
mkdir -p "$state" && touch "$state/bad"
control="$dir/control"
track=$(env_get DEVAGOTCHI_TRACK)
current=$(env_get DEVAGOTCHI_IMAGE)
bind=$(env_get DEVAGOTCHI_HUB_BIND); [[ -z "$bind" || "$bind" == 0.0.0.0 ]] && bind=127.0.0.1
health="http://$bind:$(env_get DEVAGOTCHI_HUB_PORT | grep . || echo 8787)/healthz"
files_base="${DEVAGOTCHI_FILES_BASE:-https://raw.githubusercontent.com/$(env_get DEVAGOTCHI_REPO | grep . || echo devagotchi/devagotchi)}"
files=(compose.yaml update.sh backup.sh)

healthy() {
  for _ in $(seq 1 45); do
    curl -fsS -m 5 "$health" 2>/dev/null | grep -q '"ok":true' && return 0
    sleep 2
  done
  return 1
}
# The services a deploy waits for: Postgres and the hub, and Caddy unless an edge elsewhere
# terminates TLS, so a compose.yaml that changed reaches each.
services() {
  printf '%s\n' postgres hub
  [[ "$(env_get DEVAGOTCHI_EDGE)" == external ]] || printf '%s\n' caddy
}
# ClickHouse is the hub's statistics (warehouse.rs): started with the rest and never waited
# for. The hub serves the boards without it and its events wait in Postgres, so a ClickHouse
# that is sick must not undo a healthy deploy.
start_statistics() {
  docker compose up -d clickhouse >/dev/null 2>&1 \
    || log "ClickHouse did not start; the hub's events wait in Postgres: cd $dir && docker compose logs clickhouse"
}
up() {
  local out
  start_statistics
  # shellcheck disable=SC2046
  out=$(docker compose up -d --wait --wait-timeout 120 $(services) 2>&1) || { printf '%s\n' "$out" >&2; return 1; }
  healthy
}
# Put the deploy files in `from` here, each replaced whole (a new file renamed into place,
# so this script, running, keeps reading the one it started with).
swap_files() {
  local from="$1" file
  for file in "${files[@]}"; do
    cp "$from/$file" "./$file.new"
    if [[ "$file" == *.sh ]]; then chmod 0755 "./$file.new"; else chmod 0644 "./$file.new"; fi
    mv "./$file.new" "./$file"
  done
}
# The digest the track points at now, pulled.
track_digest() {
  local repo
  docker pull -q "$track" >/dev/null || return 1
  if [[ "$track" == *@sha256:* ]]; then printf '%s' "$track"; return 0; fi
  repo="${track%:*}"
  docker image inspect --format '{{range .RepoDigests}}{{println .}}{{end}}' "$track" | grep -m1 "^$repo@" || true
}

# This run's outcome: status.json's `last`, and an entry in its history unless $5 is `quiet`
# (nothing happened). $2 is the image it is about (a reference), $3 its commit, $4 why.
run_outcome="" run_ref="" run_revision="" run_reason="" run_keep=keep
outcome() { run_outcome="$1" run_ref="$2" run_revision="$3" run_reason="$4" run_keep="${5:-keep}"; }
newest_ref="" newest_rev="" asked_now=false current_rev=""
# Nothing to deploy ($1 says why): quiet, unless the operator asked, which the history shows.
unchanged() {
  if $asked_now; then outcome unchanged "$current" "$current_rev" "asked by the operator: $1"
  else outcome unchanged "$current" "$current_rev" "" quiet; fi
}

# Roll back, as the operator asked: the image that ran before this one (the `deployed` log)
# with the deploy files of its commit (kept from when it deployed, else fetched), health
# checked like any deploy. When it is healthy, the image rolled back from is marked bad and
# not deployed again; when it is not, it is marked bad and this one comes back.
roll_back_now() {
  local target target_rev staged="" file previous="$state/files-previous" was_revision
  IFS='|' read -r target target_rev <<<"$(previous_deployed "$current")"
  if [[ -z "$target" ]]; then
    log "nothing ran before $current to roll back to"
    outcome failed "$current" "$current_rev" "asked by the operator, but nothing ran before $current to roll back to"
    exit 1
  fi
  if [[ "$target_rev" =~ ^[0-9a-f]{40}$ ]]; then
    staged="$state/files-$target_rev"
    mkdir -p "$staged"
    for file in "${files[@]}"; do
      [[ -s "$staged/$file" ]] && continue
      if ! curl -fsSL -m 60 "$files_base/$target_rev/deploy/compose/$file" -o "$staged/$file"; then
        rm -f "$staged/$file"
        log "could not fetch $file of $target_rev from $files_base; not rolling back"
        outcome failed "$target" "$target_rev" "asked by the operator, but $file of $target_rev could not be fetched from $files_base"
        exit 1
      fi
    done
    if ! docker compose -f "$staged/compose.yaml" --env-file .env --project-directory . config -q 2>/dev/null; then
      log "compose.yaml of $target_rev does not read with this .env; not rolling back"
      outcome failed "$target" "$target_rev" "asked by the operator, but compose.yaml of $target_rev does not read with this .env"
      exit 1
    fi
  fi
  rm -rf "$previous" && mkdir -p "$previous"
  cp "${files[@]/#/./}" "$previous/"
  was_revision=$(env_get DEVAGOTCHI_REVISION)
  log "rolling back to $target${staged:+ with the deploy files of $target_rev}, as the operator asked (was $current)"
  [[ -n "$staged" ]] && swap_files "$staged"
  env_set DEVAGOTCHI_IMAGE "$target"
  [[ -n "$staged" ]] && env_set DEVAGOTCHI_REVISION "$target_rev"
  if up; then
    printf '%s %s %s\n' "$(date -u +%FT%TZ)" "$target" "${target_rev:-}" >> "$state/deployed"
    printf '%s\n' "$current" >> "$state/bad"
    log "rolled back to $target, healthy; $current is not deployed again"
    outcome rolled_back "$target" "$target_rev" "$(undone "$current" "$current_rev" "asked by the operator")"
    exit 0
  fi
  log "$target is not healthy; back to $current and the deploy files that ran with it"
  printf '%s\n' "$target" >> "$state/bad"
  [[ -n "$staged" ]] && swap_files "$previous"
  env_set DEVAGOTCHI_IMAGE "$current"
  env_set DEVAGOTCHI_REVISION "$was_revision"
  if up; then
    outcome failed "$target" "$target_rev" "asked by the operator, but $target is not healthy; back on $current"
  else
    log "nothing healthy: cd $dir && docker compose logs hub"
    outcome failed "$target" "$target_rev" "asked by the operator, but $target is not healthy, and neither is $current"
  fi
  exit 1
}

# The services named (by default the hub, and Caddy unless an edge elsewhere terminates TLS)
# made again from .env: their configs and environment come from it, which a running container
# keeps.
up_recreated() {
  local out
  local -a which=("$@")
  if (( ${#which[@]} == 0 )); then mapfile -t which < <(services | grep -vx postgres); fi
  out=$(docker compose up -d --wait --wait-timeout 120 --force-recreate --no-deps "${which[@]}" 2>&1) \
    || { printf '%s\n' "$out" >&2; return 1; }
  healthy
}
# Caddy's names in .env (DEVAGOTCHI_CADDY_SITES) and its switch for the spaces' own domains
# (DEVAGOTCHI_CUSTOM_DOMAINS) are read by nothing since every name is served on demand
# (ADR 0011): a stack written before then has them taken out of .env, once.
retire_caddy_sites() {
  if ! grep -qE '^(DEVAGOTCHI_CADDY_SITES|DEVAGOTCHI_CUSTOM_DOMAINS)=' .env; then return 0; fi
  grep -vE '^(DEVAGOTCHI_CADDY_SITES|DEVAGOTCHI_CUSTOM_DOMAINS)=' .env > .env.new || true
  chmod 600 .env.new && mv .env.new .env
  log "DEVAGOTCHI_CADDY_SITES and DEVAGOTCHI_CUSTOM_DOMAINS left .env: Caddy serves every name the hub lists, on demand"
}

# A hosted stack installed before DEVAGOTCHI_HUB_TENANCY_DOMAINS existed (M1, 2026-12-23) gets the
# suffix install.sh now writes, hub.<the install's domain> (the site's with --hosts), once, so the
# compose.yaml this update brings gives each space its own address. A line already there is the
# operator's, an empty one included (install.sh --tenancy-domains none), and is kept as it is.
keep_tenant_suffix() {
  local name
  if [[ "$(env_get DEVAGOTCHI_HUB_TENANCY | tr -d "'\"")" != multi ]]; then return 0; fi
  if grep -q '^DEVAGOTCHI_HUB_TENANCY_DOMAINS=' .env; then return 0; fi
  name=$(env_get DEVAGOTCHI_HOSTS_SITE | tr -d "'\"")
  [[ -n "$name" ]] || name=$(env_get DEVAGOTCHI_DOMAIN | tr -d "'\"")
  if [[ -z "$name" ]]; then return 0; fi
  env_set DEVAGOTCHI_HUB_TENANCY_DOMAINS "hub.$name"
  log "each space answers at its own address under hub.$name from this deploy: point *.hub.$name at this server (devagotchi hub dns)"
}

# A stack installed before DEVAGOTCHI_HUB_PUBLIC_IPV4 existed (POA&M 96, 2026-12-21) gets it here,
# when it is certain (derive_public_ipv4), with no install.sh run by hand: written to .env, the
# hub made again from it and kept once it answers healthy; else .env goes back as it was, and the
# same address waits 6 hours. In .env no line means never set; an empty one was cleared
# (install.sh --ip none) and, like an address, is left alone. When it is not certain, why is
# said once (until the reason changes).
fix_address() {
  local name found why="$state/address-why" saved="$state/env.before-address" failed="$state/address-failed"
  if grep -q '^DEVAGOTCHI_HUB_PUBLIC_IPV4=' .env; then rm -f "$why"; return 0; fi
  name=$(env_get DEVAGOTCHI_HOSTS_SITE | tr -d "'\"")
  [[ -n "$name" ]] || name=$(env_get DEVAGOTCHI_DOMAIN | tr -d "'\"")
  if [[ -z "$name" ]]; then return 0; fi
  if ! found=$(derive_public_ipv4 "$name"); then
    if [[ "$(cat "$why" 2>/dev/null)" != "$found" ]]; then
      log "DEVAGOTCHI_HUB_PUBLIC_IPV4 is not set, and is left so: $found"
      printf '%s' "$found" > "$why"
    fi
    return 0
  fi
  rm -f "$why"
  if [[ -f "$failed" && "$(cat "$failed")" == "$found" && -n "$(find "$failed" -mmin -360 2>/dev/null)" ]]; then
    log "this server's public address is $found, but the hub was not healthy with it; tried again 6 hours after"
    return 0
  fi
  cp -p .env "$saved"
  log "this server's public address is $found ($name resolves to it, and it is this server's own): writing DEVAGOTCHI_HUB_PUBLIC_IPV4"
  env_set DEVAGOTCHI_HUB_PUBLIC_IPV4 "$found"
  local -a users
  mapfile -t users < <(address_users)
  if up_recreated "${users[@]}"; then
    rm -f "$failed" "$saved"
    log "the hub has its public address, $found, healthy"
    history_append "$(event_json "$(date +%s)" unchanged "$current" "$current_rev" \
      "the server's public address is $found ($name resolves to it, and it is this server's own)")"
    return 0
  fi
  log "with DEVAGOTCHI_HUB_PUBLIC_IPV4=$found the hub is not healthy; .env goes back as it was"
  printf '%s' "$found" > "$failed"
  cp -p "$saved" .env.new && mv .env.new .env
  if up_recreated "${users[@]}"; then
    outcome failed "$current" "$current_rev" "with its public address $found the hub was not healthy; .env is back as it was"
  else
    outcome failed "$current" "$current_rev" "with its public address $found the hub was not healthy, nor without it: cd $dir && docker compose logs hub"
  fi
  exit 1
}

# Whether the hub's /healthz names pgvector in its database, with its version.
vector_reported() {
  local body
  body=$(curl -fsS -m 5 "$health" 2>/dev/null) || return 1
  if command -v jq >/dev/null 2>&1; then
    jq -e '.store.extensions.vector.version | strings' >/dev/null <<<"$body"
  else
    grep -q '"vector":{[^}]*"version":"' <<<"$body"
  fi
}

# A stack whose .env still names a stock Postgres image the project wrote before (POA&M 319) moves
# to the pgvector image of the same major, once, as carefully as a deploy: the image pulled and a
# backup taken first, then .env changed and Postgres and the hub made again from it (the hub adds
# pgvector to its database as it starts), kept once the hub answers healthy and its /healthz
# names pgvector; else .env goes back as it was, both are made again from it, and the move waits
# 6 hours. No line in .env is compose.yaml's default, pgvector's already; an image the operator
# chose is never changed (with_vector).
postgres_with_vector() {
  local was now saved="$state/env.before-vector" failed="$state/vector-failed"
  was=$(env_get DEVAGOTCHI_POSTGRES_IMAGE | tr -d "'\"")
  if [[ -z "$was" ]]; then return 0; fi
  now=$(with_vector "$was")
  if [[ "$now" == "$was" ]]; then return 0; fi
  if [[ -f "$failed" && -n "$(find "$failed" -mmin -360 2>/dev/null)" ]]; then
    log "Postgres stays on $was: the hub was not healthy on $now; tried again 6 hours after"
    return 0
  fi
  if ! docker pull -q "$now" >/dev/null 2>&1; then
    log "could not pull $now; Postgres stays on $was"
    return 0
  fi
  if ! DEVAGOTCHI_BACKUP_DIR="$state/pre-deploy" DEVAGOTCHI_BACKUP_DAYS=7 \
      DEVAGOTCHI_UPDATE_STATE="$state" "$dir/backup.sh" >/dev/null; then
    log "the backup before moving Postgres to pgvector failed; it stays on $was"
    return 0
  fi
  cp -p .env "$saved"
  log "moving Postgres to $now, pgvector added to the same PostgreSQL and data (was $was)"
  env_set DEVAGOTCHI_POSTGRES_IMAGE "$now"
  if up_recreated postgres hub && vector_reported; then
    rm -f "$failed" "$saved"
    log "Postgres runs $now, the hub is healthy, and its database has pgvector"
    history_append "$(event_json "$(date +%s)" unchanged "$current" "$current_rev" \
      "Postgres moved to $now: pgvector added to the same PostgreSQL and data")"
    return 0
  fi
  log "on $now the hub was not healthy, or its database has no pgvector; .env goes back as it was"
  touch "$failed"
  cp -p "$saved" .env.new && mv .env.new .env
  if up_recreated postgres hub; then
    outcome failed "$current" "$current_rev" "on $now the hub was not healthy or had no pgvector; Postgres is back on $was"
  else
    outcome failed "$current" "$current_rev" "on $now the hub was not healthy, nor back on $was: cd $dir && docker compose logs postgres hub"
  fi
  exit 1
}

# At the end of every run, however it ends: the history, status.json for the hub, and one
# more run when the operator asked for something else meanwhile.
# shellcheck disable=SC2317 # the EXIT trap below calls it
finish() {
  local status="$1" event
  set +e
  if [[ -z "$run_outcome" ]]; then
    if [[ "$status" == 0 ]]; then outcome unchanged "$current" "" "" quiet
    else outcome failed "" "" "the updater stopped (exit $status): journalctl -u devagotchi-hub-update"; fi
  fi
  event=$(event_json "$(date +%s)" "$run_outcome" "$run_ref" "$run_revision" "$run_reason")
  [[ "$run_keep" == quiet ]] || history_append "$event"
  if $handshake; then
    if [[ -z "$newest_ref" && -f "$state/newest" ]]; then IFS='|' read -r newest_ref newest_rev < "$state/newest"; fi
    write_status "$(env_get DEVAGOTCHI_IMAGE)" "$(env_get DEVAGOTCHI_TRACK)" "$wish_paused" \
      "$newest_ref" "$newest_rev" "$event" "$files_base"
    if ! wish_unchanged && (( ${DEVAGOTCHI_UPDATE_AGAIN:-0} < 3 )); then
      log "the operator asked for something else while this ran: running again"
      DEVAGOTCHI_UPDATE_AGAIN=$(( ${DEVAGOTCHI_UPDATE_AGAIN:-0} + 1 )) exec "$dir/update.sh"
    fi
  fi
  exit "$status"
}

# Before anything starts a container: the folder, jq and the path unit, made or mended when an
# update brought this script to a host set up before them. Without the folder or jq the
# updates go on as before, and the hub hears nothing.
handshake=true
ensure_control || handshake=false
if ! ensure_jq; then
  handshake=false
  log "jq is not installed, so control/wish.json is not read and Cloud Admin's Updates screen hears nothing from this updater"
fi
ensure_path_unit
trap 'finish $?' EXIT

if $handshake; then read_wish; fi
if [[ -z "$track" ]]; then
  log "no DEVAGOTCHI_TRACK in $dir/.env"
  outcome failed "" "" "no DEVAGOTCHI_TRACK in $dir/.env"
  exit 2
fi
IFS='|' read -r _ current_rev <<<"$(deployed_line "$current")"
# Caddy's retired names out of .env, a hosted hub's spaces' suffix and the server's public
# address, before anything below starts a container.
retire_caddy_sites
keep_tenant_suffix
fix_address

# The channel the operator chose: the tag it picks, of the image repository the track names,
# written to .env as the track (a re-run of install.sh that names no channel keeps it).
if [[ -n "$wish_channel" ]]; then
  wanted="$(image_repo "$track"):$(channel_tag "$wish_channel" "$wish_tag")"
  if [[ "$wanted" != "$track" ]]; then
    log "following $wanted, the operator's $wish_channel channel (was $track)"
    env_set DEVAGOTCHI_TRACK "$wanted"
    env_set DEVAGOTCHI_CHANNEL "$wish_channel"
    track="$wanted"
    rm -f "$state/newest"
  fi
fi

# Back up now, as the operator asked: the nightly backup's kind and place (backup.sh records
# how it went, for status.json's backups). A pause does not hold it.
if asks backup_now "$wish_backup_now"; then
  done_set backup_now "$wish_backup_now"
  log "backing up, as the operator asked"
  if DEVAGOTCHI_UPDATE_STATE="$state" "$dir/backup.sh"; then log "the backup the operator asked for is done"
  else log "the backup the operator asked for failed: status.json's backups says why"; fi
fi
# Roll back, as the operator asked; a pause does not hold it either. The run ends there.
if asks roll_back "$wish_roll_back"; then
  done_set roll_back "$wish_roll_back"
  roll_back_now
fi

# Paused: what runs keeps running (checked, with --now), and nothing is deployed. The channel's
# newest is still looked up, to show what waits; an update now waits for the pause to end.
if [[ "$wish_paused" == true && "$current" == *@sha256:* ]]; then
  if digest=$(track_digest 2>/dev/null) && [[ -n "$digest" ]]; then
    newest_ref="$digest" newest_rev=$(image_revision "$digest")
    printf '%s|%s\n' "$newest_ref" "$newest_rev" > "$state/newest"
  fi
  held=""
  [[ -n "$newest_ref" && "$newest_ref" != "$current" ]] && held="; $newest_ref waits"
  if [[ "${1:-}" == --now ]] && ! up; then
    log "$current runs but is not healthy: cd $dir && docker compose logs hub"
    outcome failed "$current" "$current_rev" "$current runs but is not healthy (updates are paused)"
    exit 1
  fi
  log "updates are paused by the operator$held"
  outcome paused "$current" "$current_rev" "updates are paused by the operator$held"
  exit 0
fi
# Postgres's image with pgvector, once, unless paused (above).
postgres_with_vector
if asks update_now "$wish_update_now"; then
  asked_now=true
  done_set update_now "$wish_update_now"
  log "looking for a new image now, as the operator asked"
fi

# The digest the track points at now.
if ! digest=$(track_digest); then
  log "could not pull $track"
  outcome failed "" "" "could not pull $track"
  exit 1
fi
if [[ -z "$digest" ]]; then
  log "no digest for $track"
  outcome failed "" "" "no digest for $track"
  exit 1
fi
revision=$(image_revision "$digest")
newest_ref="$digest" newest_rev="$revision"
printf '%s|%s\n' "$digest" "$revision" > "$state/newest"

if [[ "$digest" == "$current" ]]; then
  if [[ "${1:-}" != --now ]]; then unchanged "nothing newer than what runs"; exit 0; fi
  if up; then log "running $digest, healthy"; unchanged "nothing newer than what runs"; exit 0; fi
  log "$digest runs but is not healthy: cd $dir && docker compose logs hub"
  outcome failed "$digest" "$current_rev" "$digest runs but is not healthy"
  exit 1
fi
if grep -qxF "$digest" "$state/bad"; then
  log "skipping $digest: it failed its health check before, or the operator rolled it back"
  unchanged "the newest, $digest, failed its health check before or was rolled back"
  exit 0
fi

# The deploy files of the commit the image was built from, staged and checked before
# anything changes.
staged=""
if [[ "$revision" =~ ^[0-9a-f]{40}$ ]]; then
  staged="$state/files-$revision"
  rm -rf "$staged" && mkdir -p "$staged"
  for file in "${files[@]}"; do
    if ! curl -fsSL -m 60 "$files_base/$revision/deploy/compose/$file" -o "$staged/$file"; then
      log "could not fetch $file of $revision from $files_base; not deploying $digest"
      outcome failed "$digest" "$revision" "could not fetch $file of $revision from $files_base; not deploying $digest"
      exit 1
    fi
  done
  if ! docker compose -f "$staged/compose.yaml" --env-file .env --project-directory . config -q 2>/dev/null; then
    log "compose.yaml of $revision does not read with this .env; not deploying $digest"
    outcome failed "$digest" "$revision" "compose.yaml of $revision does not read with this .env; not deploying $digest"
    exit 1
  fi
else
  log "$digest names no commit; its deploy files stay as they are"
fi

# A copy of the database before a new image migrates it, and of the deploy files.
if [[ "$current" == *@sha256:* ]] && ! DEVAGOTCHI_BACKUP_DIR="$state/pre-deploy" DEVAGOTCHI_BACKUP_DAYS=7 \
    DEVAGOTCHI_UPDATE_STATE="$state" "$dir/backup.sh" >/dev/null; then
  log "the backup before deploying failed; not deploying $digest"
  outcome failed "$digest" "$revision" "the backup before deploying failed; not deploying $digest"
  exit 1
fi
previous="$state/files-previous"
rm -rf "$previous" && mkdir -p "$previous"
cp "${files[@]/#/./}" "$previous/"
was_revision=$(env_get DEVAGOTCHI_REVISION)

log "deploying $digest${staged:+ with the deploy files of $revision} (was $current)"
[[ -n "$staged" ]] && swap_files "$staged"
env_set DEVAGOTCHI_IMAGE "$digest"
[[ -n "$staged" ]] && env_set DEVAGOTCHI_REVISION "$revision"
if up; then
  printf '%s %s %s\n' "$(date -u +%FT%TZ)" "$digest" "${revision:-}" >> "$state/deployed"
  docker image prune -f >/dev/null 2>&1 || true
  log "deployed $digest, healthy"
  reason=""; $asked_now && reason="asked by the operator"
  outcome deployed "$digest" "$revision" "$reason"
  exit 0
fi
reason="$digest is not healthy; rolling back to $current and the deploy files that ran with it"
log "$reason"
printf '%s\n' "$digest" >> "$state/bad"
[[ -n "$staged" ]] && swap_files "$previous"
env_set DEVAGOTCHI_IMAGE "$current"
env_set DEVAGOTCHI_REVISION "$was_revision"
if [[ "$current" == *@sha256:* ]] && up; then
  log "rolled back to $current, healthy"
  outcome rolled_back "$current" "$current_rev" "$(undone "$digest" "$revision" "the hub did not answer healthy")"
else
  log "nothing healthy to roll back to: cd $dir && docker compose logs hub"
  outcome failed "$digest" "$revision" "$reason; nothing healthy to roll back to"
fi
exit 1
