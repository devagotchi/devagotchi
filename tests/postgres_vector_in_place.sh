#!/usr/bin/env bash
# The move to pgvector, in place (POA&M 319): a database made and filled under the stock image a
# stack ran (postgres:18-bookworm, the digest install.sh wrote), then the same data directory
# opened under the image update.sh moves that stack to (its own `with_vector`, read from
# deploy/compose/update.sh, so this proves the very move it makes). The data is all there, byte
# for byte as Postgres reads it, checksums on as the stack makes them, and `CREATE EXTENSION
# vector` works where the old image refused it.
#
# The data lives in memory: a tmpfs volume, kept mounted between the two servers by a container
# that only holds it. Everything this makes is removed when it ends, whatever the outcome.
#   bash tests/postgres_vector_in_place.sh [OLD_IMAGE]
set -euo pipefail
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*'
root="$(cd "$(dirname "$0")/.." && pwd)"
old=${1:-postgres:18-bookworm@sha256:5c4783a8cc3f0074912164f94dfa1be4e043438f0f707cf968d7af9a0d31a2c8}
# shellcheck disable=SC2016 # expanded by the inner shell
new=$(bash -c '. "$1" && with_vector "$2"' _ "$root/deploy/compose/update.sh" "$old")
[[ "$new" != "$old" ]] || { echo "FAIL update.sh moves no stack from $old" >&2; exit 1; }
run="dvg-vector-$$"
volume="$run-data" holder="$run-holder" server="$run-pg"
cleanup() {
  docker rm -f "$server" "$holder" >/dev/null 2>&1 || true
  docker volume rm "$volume" >/dev/null 2>&1 || true
}
trap cleanup EXIT
fail() { printf 'FAIL %s\n' "$1" >&2; docker logs --tail 30 "$server" >&2 2>/dev/null || true; exit 1; }
psql_in() { docker exec "$server" psql -h 127.0.0.1 -U devagotchi -d devagotchi -v ON_ERROR_STOP=1 -Atc "$1"; }

# A server on the stack's own settings (compose.yaml): its user and database, checksums on, the
# volume at /var/lib/postgresql. Ready once it answers over TCP, which the image's first-start
# server never does.
start() {
  docker run -d --name "$server" --shm-size=128m -v "$volume:/var/lib/postgresql" \
    -e POSTGRES_USER=devagotchi -e POSTGRES_DB=devagotchi -e POSTGRES_HOST_AUTH_METHOD=trust \
    -e POSTGRES_INITDB_ARGS=--data-checksums "$1" >/dev/null
  for _ in $(seq 1 60); do
    if docker exec "$server" pg_isready -q -h 127.0.0.1 -U devagotchi -d devagotchi; then return 0; fi
    sleep 1
  done
  fail "$1 did not answer"
}

docker pull -q "$old" >/dev/null
docker pull -q "$new" >/dev/null
docker volume create --driver local --opt type=tmpfs --opt device=tmpfs --opt o=size=1g "$volume" >/dev/null
docker run -d --name "$holder" -v "$volume:/held" --entrypoint sleep "$old" infinity >/dev/null

echo "1. made and filled under $old"
start "$old"
old_version=$(psql_in "SHOW server_version")
psql_in "CREATE TABLE notes (id INT PRIMARY KEY, body TEXT NOT NULL, at TIMESTAMPTZ NOT NULL DEFAULT now());
         INSERT INTO notes (id, body) SELECT n, 'note ' || n || ' ' || md5(n::text) FROM generate_series(1, 5000) n;
         CREATE INDEX notes_body ON notes (body);" >/dev/null
before=$(psql_in "SELECT count(*) || ' ' || md5(string_agg(id || ':' || body, ',' ORDER BY id)) FROM notes")
if psql_in "CREATE EXTENSION vector" >/dev/null 2>&1; then fail "$old already has pgvector: nothing to prove"; fi
docker stop -t 30 "$server" >/dev/null
docker rm "$server" >/dev/null

echo "2. the same data directory opened under $new"
start "$new"
new_version=$(psql_in "SHOW server_version")
after=$(psql_in "SELECT count(*) || ' ' || md5(string_agg(id || ':' || body, ',' ORDER BY id)) FROM notes")
[[ "$after" == "$before" ]] || fail "the data changed: $before became $after"
[[ "$(psql_in "SHOW data_checksums")" == on ]] || fail "data checksums are off"
[[ "$(psql_in "SELECT count(*) FROM notes WHERE body = 'note 4242 ' || md5('4242')")" == 1 ]] \
  || fail "the index does not find a row"
psql_in "CREATE EXTENSION vector" >/dev/null || fail "CREATE EXTENSION vector failed under $new"
distance=$(psql_in "SELECT '[1,2,3]'::vector <-> '[1,2,4]'::vector")
[[ "$distance" == 1 ]] || fail "the distance of [1,2,3] and [1,2,4] is $distance, not 1"
vector=$(psql_in "SELECT extversion FROM pg_extension WHERE extname = 'vector'")
echo "PASS PostgreSQL $old_version under $old, then $new_version under $new: ${before%% *} rows the same ($after), checksums on, pgvector $vector added and answering"
