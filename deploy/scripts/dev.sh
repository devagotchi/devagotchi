#!/usr/bin/env bash
# The whole product on this machine, for development: Postgres (Docker), the hub built from this
# checkout, and the app's pages with live reload. Open http://app.devagotchi.localhost:5173: an edit
# to a page shows at once, and the hub answers its API, sign-in and its own pages through the same
# server (apps/web/vite.config.ts). Nothing is released or published to see a change.
#
# The product's hosts as the hosted service has them (apps/hub/src/engine/config/hosts/mod.rs), under
# devagotchi.localhost, which browsers send to this machine with no DNS: the site at
# devagotchi.localhost, the app at app., sign-in at auth., AI apps at mcp.…/mcp, the API at api.
# (on port 5173, or the first free one after it). http://localhost:<port> answers everything too,
# unsplit.
#
#   deploy/scripts/dev.sh            one person's hub, as a self-hosted owner has it
#   deploy/scripts/dev.sh --hosted   the hosted service, as devagotchi.com has it: open sign-up, Start for
#                             free, Cloud Admin for its operator; its own database and state
#   deploy/scripts/dev.sh --first-run  the hosted service as a fresh server first opens, on its IP address
#                             and port with no domain: the claim, where the founder makes their own
#                             owner account (ai-operated-deployment "First run"); its own
#                             database and state, kept until you start over (it says how)
#   --open                    open the page in the browser once it answers (the claim, when there is
#                             one to make)
#   (Ctrl+C stops the hub and the page server; a new run stops an earlier one of this checkout first)
#
# Two logins to develop with, admin (the hub's owner) and user, are written to .dev/logins.txt on
# the first start (`devagotchi hub test-accounts`). .dev/ holds the hub's state and log and is not
# committed. The database is `devhub` in the dvg-pg container (127.0.0.1:56432), apart from the
# tests' databases.
set -euo pipefail

hosted=false
first_run=false
open_page=false
for arg in "$@"; do
  case "$arg" in
    --hosted) hosted=true ;;
    --first-run) hosted=true; first_run=true ;;
    --open) open_page=true ;;
    *) echo "deploy/scripts/dev.sh: unknown option $arg (--hosted, --first-run, --open)" >&2; exit 2 ;;
  esac
done

root=$(cd "$(dirname "$0")/../.." && pwd)
dev="$root/.dev"

# A process and everything it started: on Windows a page server is a child of npm, which a plain
# kill leaves running (holding the page port, Vite's one-server lock and the hub's binary).
stop_tree() {
  if [ -r "/proc/$1/winpid" ]; then
    taskkill //F //T //PID "$(cat "/proc/$1/winpid")" >/dev/null 2>&1 || true
  else
    kill "$1" 2>/dev/null || true
  fi
}
# An earlier run of this checkout (any mode) is stopped first: one page server and one hub binary
# per checkout.
running="$root/.dev/running.pids"
mkdir -p "$root/.dev"
if [ -s "$running" ]; then
  while read -r pid; do [ -n "$pid" ] && stop_tree "$pid"; done <"$running"
  : >"$running"
  sleep 1
fi
open_url() {
  case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) cmd.exe //c start "" "$1" >/dev/null 2>&1 || true ;;
    Darwin) open "$1" || true ;;
    *) xdg-open "$1" >/dev/null 2>&1 || true ;;
  esac
}
database=devhub
tenancy='{ "mode": "single" }'
if $hosted; then
  # The hosted service keeps its own state and database, so the one-owner hub's stay as they are.
  dev="$root/.dev/hosted"
  database=devhub_hosted
  tenancy='{ "mode": "multi", "anonymous_connect": true }'
fi
if $first_run; then
  dev="$root/.dev/first-run"
  database=devhub_first_run
fi
pg_port=56432
# The hub's own port, behind the page server: one the system says is free at this start (a fixed
# one collides with the ranges Windows reserves for Hyper-V and WSL, and with other tools).
hub_port=${DEVAGOTCHI_DEV_HUB_PORT:-$(node -e "const s=require('net').createServer().listen(0,'127.0.0.1',()=>{console.log(s.address().port);s.close()})")}
# The page server's port: 5173, or the first after it that nothing holds on 127.0.0.1, where browsers
# send *.localhost (another project's dev server often has 5173).
page_port=${DEVAGOTCHI_DEV_PORT:-$(node -e "
const net = require('net');
const tryPort = (p) => { const s = net.createServer(); s.once('error', () => tryPort(p + 1));
  s.listen(p, '127.0.0.1', () => s.close(() => console.log(p))); };
tryPort(5173);")}
site=devagotchi.localhost
# A fresh server has only its address: the app at this machine's IP and the page server's port, no
# hosts. Otherwise the product's hosts under devagotchi.localhost.
public_url="http://app.$site:$page_port"
hosts="{ \"site\": \"$site\", \"auth\": \"auth.$site\", \"mcp\": \"mcp.$site\", \"api\": \"api.$site\" }"
if $first_run; then
  public_url="http://127.0.0.1:$page_port"
  hosts=null
fi
mkdir -p "$dev/state"

# Postgres: the project's own container on the one major the project runs (deploy/postgres.version),
# with pgvector (the official image with it added, as the deployed stack's; POA&M 319), made the
# first time. A container on another major is kept under its major's name (dvg-pg-18, …), never
# deleted, and a new one is made. One on this major without pgvector (the stock image) is moved:
# kept as dvg-pg-stock, its data opened by a new one on the pgvector image (the same PostgreSQL
# and data directory).
version=$(tr -d '[:space:]' < "$root/deploy/postgres.version")
image="pgvector/pgvector:pg$version-bookworm"
volumes=()
if docker inspect dvg-pg >/dev/null 2>&1; then
  had=$(docker inspect dvg-pg --format '{{.Config.Image}}')
  running=$(printf '%s' "$had" | sed -E 's/^(postgres:|pgvector\/pgvector:pg)([0-9]+).*/\2/')
  if [ "$running" != "$version" ]; then
    docker stop dvg-pg >/dev/null
    docker rename dvg-pg "dvg-pg-$running"
    echo "Kept the PostgreSQL $running container as dvg-pg-$running; making one on $version."
  elif [ "$had" != "$image" ]; then
    docker stop dvg-pg >/dev/null
    docker rm -f dvg-pg-stock >/dev/null 2>&1 || true
    docker rename dvg-pg dvg-pg-stock
    volumes=(--volumes-from dvg-pg-stock)
    echo "Moving the PostgreSQL $version container to $image, with its data; the old one is kept as dvg-pg-stock."
  fi
fi
if ! docker inspect dvg-pg >/dev/null 2>&1; then
  docker run -d --name dvg-pg --shm-size=1g -p "127.0.0.1:$pg_port:5432" ${volumes[@]+"${volumes[@]}"} \
    -e POSTGRES_HOST_AUTH_METHOD=trust "$image" -c max_connections=400 >/dev/null
else
  docker start dvg-pg >/dev/null
fi
for _ in $(seq 1 60); do docker exec dvg-pg pg_isready -U postgres -q && break; sleep 1; done
docker exec dvg-pg pg_isready -U postgres -q
if ! docker exec dvg-pg psql -U postgres -Atc "SELECT 1 FROM pg_database WHERE datname = '$database'" | grep -q 1; then
  docker exec dvg-pg createdb -U postgres "$database"
fi
export DEVAGOTCHI_HUB_STORAGE_URL="postgres://postgres@127.0.0.1:$pg_port/$database"

# The hub: one person's hub (or, --hosted, the hosted service), its public address the page
# server's, on the product's hosts.
cat > "$dev/hub.json" <<JSON
{
  "listen": "127.0.0.1:$hub_port",
  "public_url": "$public_url",
  "hosts": $hosts,
  "auth": { "mode": "hub" },
  "tenancy": $tenancy,
  "machines": { "auto_update": false },
  "brokers": [],
  "grants": []
}
JSON
(cd "$root" && cargo build --bin devagotchi)
# The hub decides some things by the pages the UI has (where a person lands: /home, Cloud Admin,
# /welcome), as the image's embedded build tells it. Here it reads a build of this checkout's UI;
# the page server still serves every page live.
(cd "$root/apps/web" && npm run build >/dev/null)
export DEVAGOTCHI_HUB_UI="$root/apps/web/build"
target="${CARGO_TARGET_DIR:-$root/target}"
bin="$target/debug/devagotchi"
[ -x "$bin.exe" ] && bin="$bin.exe"

"$bin" hub serve --state-dir "$dev/state" --config "$dev/hub.json" >"$dev/hub.log" 2>&1 &
hub_pid=$!
echo "$hub_pid" >>"$running"
trap 'stop_tree "$hub_pid"; [ -n "${page_pid:-}" ] && stop_tree "$page_pid"; : >"$running"' EXIT
for _ in $(seq 1 60); do
  curl -fsS "http://127.0.0.1:$hub_port/healthz" >/dev/null 2>&1 && break
  kill -0 "$hub_pid" 2>/dev/null || { echo "the hub stopped; its log:" >&2; tail -40 "$dev/hub.log" >&2; exit 1; }
  sleep 1
done

claim=""
if $hosted; then
  # As the installer does: the founder claims the service in the browser, with the hub's own link.
  claim=$("$bin" hub claim-link --state-dir "$dev/state" --config "$dev/hub.json" 2>/dev/null || true)
  if [ -n "$claim" ]; then
    echo "Claim the hosted service: $claim"
  else
    echo "The hosted service is claimed: its owner signs in at http://auth.$site:$page_port/auth/login"
  fi
elif [ ! -s "$dev/logins.txt" ]; then
  "$bin" hub test-accounts --state-dir "$dev/state" --config "$dev/hub.json" >"$dev/logins.txt"
  echo "Two logins to develop with are in ${dev#"$root/"}/logins.txt"
fi

if $first_run; then
  page="$public_url"
  echo "The operations panel: $public_url  (hub log: ${dev#"$root/"}/hub.log)"
  echo "To start over: stop this, then rm -rf ${dev#"$root/"} and docker exec dvg-pg dropdb -U postgres $database"
else
  page="http://app.$site:$page_port"
  echo "Open $page  (the site: http://$site:$page_port, sign-in: http://auth.$site:$page_port; hub log: ${dev#"$root/"}/hub.log)"
fi
cd "$root/apps/web"
if $first_run; then
  DEVAGOTCHI_DEV_HUB="http://127.0.0.1:$hub_port" DEVAGOTCHI_DEV_PORT="$page_port" npm run dev &
else
  DEVAGOTCHI_DEV_HUB="http://127.0.0.1:$hub_port" DEVAGOTCHI_DEV_SITE="$site" DEVAGOTCHI_DEV_PORT="$page_port" npm run dev &
fi
page_pid=$!
echo "$page_pid" >>"$running"
for _ in $(seq 1 120); do
  curl -fsS -o /dev/null "http://127.0.0.1:$page_port/healthz" 2>/dev/null && break
  kill -0 "$page_pid" 2>/dev/null || { echo "the page server stopped" >&2; exit 1; }
  sleep 1
done
echo "Ready: $page"
if $open_page; then
  open_url "${claim:-$page}"
fi
wait "$page_pid"
