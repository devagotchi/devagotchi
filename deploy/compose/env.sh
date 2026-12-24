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

# Postgres's image for the stack whose .env is $1 (commercial-launch 2.1; ai-operated-deployment
# S3; POA&M 319): the pgvector image of the project's major for a new stack, or for one started
# over ($2, install.sh's --reset: its data is deleted); its own major's for a stack installed
# before, moved to pgvector when it named a stock image. The value in .env wins over
# compose.yaml's default, so an update that brings a new compose.yaml never changes the major
# under a stack's data. The one definition is update.sh's, beside this file (postgres_image_for),
# which its runs move a running stack by too.
postgres_image() {
  local defs
  defs="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/update.sh"
  # shellcheck disable=SC2016 # expanded by the inner shell
  bash -c '. "$1" && postgres_image_for "$2" "$3"' _ "$defs" "$1" "${2:-}"
}
