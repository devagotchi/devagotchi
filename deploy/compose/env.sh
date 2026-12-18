# shellcheck shell=bash
# Values install.sh keeps when a re-run does not pass the flag. Sourced by install.sh.
# A flag that was passed wins, including an empty one. A flag that was not passed keeps
# what .env already holds, so a re-run cannot turn a hosted hub back into a single-owner
# one or drop Sign in with Shippin by omission.

unquote() { sed "s/^'\(.*\)'\$/\1/; s/^\"\(.*\)\"\$/\1/"; }

# $1 the .env name, $2 the value this run would write, $3 true when the flag was passed,
# $4 the existing .env (may be missing).
keep_env() {
  local name="$1" given="$2" was_set="$3" file="$4" prior
  if [[ "$was_set" == true ]]; then
    printf '%s' "$given"
    return
  fi
  prior=""
  [[ -f "$file" ]] && prior=$(sed -n "s/^${name}=//p" "$file" | tail -1 | unquote)
  if [[ -n "$prior" ]]; then
    printf '%s' "$prior"
  else
    printf '%s' "$given"
  fi
}

# Postgres's image (commercial-launch 2.1; ai-operated-deployment S3). A new stack runs the
# project's major (deploy/postgres.version), pinned by digest. A stack installed before
# DEVAGOTCHI_POSTGRES_IMAGE was written runs 18 (compose.yaml's default then) and keeps it, written
# down, until its data is upgraded. The value in .env wins over compose.yaml's default, so an
# update that brings a new compose.yaml never changes the major under a stack's data.
POSTGRES_19="postgres:19-bookworm@sha256:f8b826440669ad283328d2ac8326682539eddd91867904ad5abf4ec19269d241"
POSTGRES_18="postgres:18-bookworm@sha256:5c4783a8cc3f0074912164f94dfa1be4e043438f0f707cf968d7af9a0d31a2c8"
# A second argument (install.sh's --reset) says the data is being deleted: the stack starts as a
# new one, on the project's major.
postgres_image() {
  local file="$1" starting_over="${2:-}"
  if [[ -n "$starting_over" ]]; then
    printf '%s' "$POSTGRES_19"
  elif [[ -f "$file" ]]; then
    keep_env DEVAGOTCHI_POSTGRES_IMAGE "$POSTGRES_18" false "$file"
  else
    printf '%s' "$POSTGRES_19"
  fi
}
