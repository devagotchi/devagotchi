#!/usr/bin/env bash
# A throwaway PostgreSQL for a CI job on Linux (or macOS, below): the runner image's own server binaries, a
# cluster of its own on 127.0.0.1:55432 (trust authentication, user postgres), with pgvector
# (every hub's database has it, POA&M 319), and one empty database per name given. A hub keeps
# its accounts and boards in Postgres (ADR 0001) and a database holds one hub
# (engine/hub/migrations/0007_tenant_rls.sql), so
# every hub a job starts gets a database of its own, named here:
#   tests/throwaway_postgres.sh e2e claim passkey
#   DEVAGOTCHI_HUB_STORAGE_URL=postgres://postgres@127.0.0.1:55432/e2e python tests/e2e.py …
set -euo pipefail
# The one PostgreSQL major the project runs, everywhere (deploy/postgres.version).
version=$(tr -d '[:space:]' < "$(dirname "$0")/../deploy/postgres.version")
# On a macOS runner: Homebrew's PostgreSQL, as the runner's own user, the same address.
# Homebrew builds no bottles for Intel macOS since September 2026: there an install compiles
# PostgreSQL and what it needs from source. It must not also update Homebrew and upgrade every
# formula the image already has (cmake, krb5 and seven more, past the job's hour on
# 2026-12-11): it installs only what PostgreSQL is missing, against the image's formulae.
if [ "$(uname -s)" = Darwin ]; then
  formula=postgresql@$version
  export HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_UPGRADE=1 HOMEBREW_NO_INSTALLED_DEPENDENTS_CHECK=1
  brew list "$formula" >/dev/null 2>&1 || brew install -q "$formula"
  # pgvector, as every hub's database has it (POA&M 319): Homebrew's formula adds it to
  # postgresql@19 and @18.
  brew list pgvector >/dev/null 2>&1 || brew install -q pgvector
  bin=$(brew --prefix "$formula")/bin
  data=${RUNNER_TEMP:-/tmp}/dvg-pg
  rm -rf "$data" && mkdir -p "$data"
  "$bin/initdb" -D "$data/data" -U postgres --auth=trust -E UTF8 >/dev/null
  "$bin/pg_ctl" -D "$data/data" -l "$data/log" -w -o "-k $data -p 55432 -c listen_addresses=127.0.0.1 -c max_connections=400" start
  for db in "$@"; do
    "$bin/createdb" -h 127.0.0.1 -p 55432 -U postgres "$db"
  done
  echo "postgres://postgres@127.0.0.1:55432 is up; databases: ${*:-(none, the default 'postgres' only)}"
  exit 0
fi
# On Linux: that major from the PostgreSQL project's own apt repository (apt.postgresql.org), not
# whatever the runner image happens to carry; no cluster of its own on 5432.
bin=/usr/lib/postgresql/$version/bin
if [ ! -x "$bin/initdb" ]; then
  sudo apt-get update -q
  sudo apt-get install -yq postgresql-common
  sudo sed -i 's/^#\?create_main_cluster.*/create_main_cluster = false/' /etc/postgresql-common/createcluster.conf
  sudo /usr/share/postgresql-common/pgdg/apt.postgresql.org.sh -y
  sudo apt-get install -yq "postgresql-$version"
fi
# pgvector, as every hub's database has it (POA&M 319), from the same repository.
if [ ! -f "/usr/share/postgresql/$version/extension/vector.control" ]; then
  if ! compgen -G '/etc/apt/sources.list.d/pgdg*' >/dev/null; then
    sudo apt-get install -yq postgresql-common
    sudo /usr/share/postgresql-common/pgdg/apt.postgresql.org.sh -y
  fi
  sudo apt-get install -yq "postgresql-$version-pgvector"
fi
sudo install -d -o postgres -m 700 /var/tmp/dvg-pg
sudo -u postgres "$bin/initdb" -D /var/tmp/dvg-pg/data -U postgres --auth=trust -E UTF8 >/dev/null
sudo -u postgres "$bin/pg_ctl" -D /var/tmp/dvg-pg/data -l /var/tmp/dvg-pg/log -w \
  -o "-k /var/tmp/dvg-pg -p 55432 -c listen_addresses=127.0.0.1 -c max_connections=400" start
for db in "$@"; do
  "$bin/createdb" -h 127.0.0.1 -p 55432 -U postgres "$db"
done
echo "postgres://postgres@127.0.0.1:55432 is up; databases: ${*:-(none, the default 'postgres' only)}"
