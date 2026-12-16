#!/usr/bin/env bash
# The whole product on this machine, for development: Postgres (Docker), the hub built from this
# checkout, and the app's pages with live reload. Open http://app.devagotchi.localhost:5173: an edit
# to a page shows at once, and the hub answers its API, sign-in and its own pages through the same
# server (ui/vite.config.ts). Nothing is released or published to see a change.
#
# The product's hosts as the hosted service has them (engine/hub/src/config/hosts.rs), under
# devagotchi.localhost, which browsers send to this machine with no DNS: the site at
# devagotchi.localhost, the app at app., sign-in at auth., AI apps at mcp.…/mcp, the API at api.
# (all on port 5173). http://localhost:5173 answers everything too, unsplit.
#
#   scripts/dev.sh            start it all (Ctrl+C stops the hub and the page server)
#
# Two logins to develop with, admin (the hub's owner) and user, are written to .dev/logins.txt on
# the first start (`devagotchi hub test-accounts`). .dev/ holds the hub's state and log and is not
# committed. The database is `devhub` in the dvg-pg container (127.0.0.1:56432), apart from the
# tests' databases.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dev="$root/.dev"
pg_port=56432
# The hub's own port, behind the page server: one the system says is free at this start (a fixed
# one collides with the ranges Windows reserves for Hyper-V and WSL, and with other tools).
hub_port=${DEVAGOTCHI_DEV_HUB_PORT:-$(node -e "const s=require('net').createServer().listen(0,'127.0.0.1',()=>{console.log(s.address().port);s.close()})")}
page_port=5173
site=devagotchi.localhost
mkdir -p "$dev/state"

# Postgres: the project's own container on the one major the project runs (deploy/postgres.version),
# made the first time. A container on another major is kept under its major's name
# (dvg-pg-18, …), never deleted, and a new one is made.
version=$(tr -d '[:space:]' < "$root/deploy/postgres.version")
if docker inspect dvg-pg >/dev/null 2>&1; then
  running=$(docker inspect dvg-pg --format '{{.Config.Image}}' | sed -E 's/^postgres:([0-9]+).*/\1/')
  if [ "$running" != "$version" ]; then
    docker stop dvg-pg >/dev/null
    docker rename dvg-pg "dvg-pg-$running"
    echo "Kept the PostgreSQL $running container as dvg-pg-$running; making one on $version."
  fi
fi
if ! docker inspect dvg-pg >/dev/null 2>&1; then
  docker run -d --name dvg-pg --shm-size=1g -p "127.0.0.1:$pg_port:5432" \
    -e POSTGRES_HOST_AUTH_METHOD=trust "postgres:$version-bookworm" -c max_connections=400 >/dev/null
else
  docker start dvg-pg >/dev/null
fi
for _ in $(seq 1 60); do docker exec dvg-pg pg_isready -U postgres -q && break; sleep 1; done
docker exec dvg-pg pg_isready -U postgres -q
if ! docker exec dvg-pg psql -U postgres -Atc "SELECT 1 FROM pg_database WHERE datname = 'devhub'" | grep -q 1; then
  docker exec dvg-pg createdb -U postgres devhub
fi
export DEVAGOTCHI_HUB_STORAGE_URL="postgres://postgres@127.0.0.1:$pg_port/devhub"

# The hub: one person's hub, its public address the page server's, on the product's hosts.
cat > "$dev/hub.json" <<JSON
{
  "listen": "127.0.0.1:$hub_port",
  "public_url": "http://app.$site:$page_port",
  "hosts": { "site": "$site", "auth": "auth.$site", "mcp": "mcp.$site", "api": "api.$site" },
  "auth": { "mode": "hub" },
  "tenancy": { "mode": "single" },
  "machines": { "auto_update": false },
  "brokers": [],
  "grants": []
}
JSON
(cd "$root" && cargo build --bin devagotchi)
target="${CARGO_TARGET_DIR:-$root/target}"
bin="$target/debug/devagotchi"
[ -x "$bin.exe" ] && bin="$bin.exe"

"$bin" hub serve --state-dir "$dev/state" --config "$dev/hub.json" >"$dev/hub.log" 2>&1 &
hub_pid=$!
trap 'kill "$hub_pid" 2>/dev/null || true' EXIT
for _ in $(seq 1 60); do
  curl -fsS "http://127.0.0.1:$hub_port/healthz" >/dev/null 2>&1 && break
  kill -0 "$hub_pid" 2>/dev/null || { echo "the hub stopped; its log:" >&2; tail -40 "$dev/hub.log" >&2; exit 1; }
  sleep 1
done

if [ ! -s "$dev/logins.txt" ]; then
  "$bin" hub test-accounts --state-dir "$dev/state" --config "$dev/hub.json" >"$dev/logins.txt"
  echo "Two logins to develop with are in .dev/logins.txt"
fi

echo "Open http://app.$site:$page_port  (the site: http://$site:$page_port, sign-in: http://auth.$site:$page_port; hub log: .dev/hub.log)"
cd "$root/ui"
DEVAGOTCHI_DEV_HUB="http://127.0.0.1:$hub_port" DEVAGOTCHI_DEV_SITE="$site" npm run dev
