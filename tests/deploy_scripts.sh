#!/usr/bin/env bash
# deploy/compose/install.sh, update.sh and backup.sh for real, as root on a Linux host with
# Docker (CI: `hub (deploy scripts)`): the stack up behind an "external" edge on a loopback
# port, the image pinned by digest, an update that is not healthy rolled back and never
# retried, a backup of the database and the state volume, and restoring it. Then the same stack re-run
# as a hosted hub (tenancy, an operator, Google from a secrets file), and the deploy files
# coming with each new image from the commit it names (a local registry and file server
# stand in for GHCR and GitHub): swapped in with a healthy image, rolled back with an
# unhealthy one, and not deployed at all when that commit's files cannot be had. Between
# them, the hub's site: a directory checked with the hub image and put in place, a change
# to it served after `docker compose up -d hub` with no rebuild, a bad one refused while
# the hub keeps the site it had, and the built-in site back with --no-site.
#
# The hub image is this commit's, built beforehand (CI: as the `hub (compose)` job builds
# it) and named as the one argument. The local registry serves it as the track install.sh
# follows, so nothing here waits on GHCR: the image a commit publishes exists only once
# that commit is on main, and the repository's owner can change before its first publish.
#   docker build -f deploy/compose/Dockerfile -t devagotchi-hub:ci .
#   sudo bash tests/deploy_scripts.sh devagotchi-hub:ci
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
image=${1:-}
[[ -n "$image" ]] || { echo "usage: $0 IMAGE (the hub image built from this commit)" >&2; exit 2; }
docker image inspect "$image" >/dev/null 2>&1 || { echo "no image $image on this host" >&2; exit 2; }
work=$(mktemp -d)
dir="$work/hub" port=18790
export DEVAGOTCHI_UPDATE_STATE="$work/update-state" DEVAGOTCHI_DIR="$dir"
registry=dvg-test-registry-$$ files_pid="" api_pid=""
cleanup() {
  (cd "$dir" 2>/dev/null && docker compose down -v >/dev/null 2>&1) || true
  docker rm -f "$registry" >/dev/null 2>&1 || true
  [[ -n "$files_pid" ]] && kill "$files_pid" 2>/dev/null || true
  [[ -n "$api_pid" ]] && kill "$api_pid" 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT
fail() { printf 'FAIL %s\n' "$1" >&2; (cd "$dir" && docker compose logs --tail 40) >&2 || true; exit 1; }
env_get() { sed -n "s/^$1=//p" "$dir/.env" | tail -1; }

# The deploy files a new install fetches come from the release its image comes from, so
# compose.yaml always matches the image. A stand-in for GitHub's releases API names v9.8.7.
mkdir -p "$work/api/repos/devagotchi/devagotchi/releases"
printf '{\n  "tag_name": "v9.8.7",\n  "name": "9.8.7"\n}\n' > "$work/api/repos/devagotchi/devagotchi/releases/latest"
python3 -m http.server 5056 --bind 127.0.0.1 --directory "$work/api" >/dev/null 2>&1 &
api_pid=$!
for _ in $(seq 1 30); do curl -fsS -o /dev/null http://127.0.0.1:5056/repos/devagotchi/devagotchi/releases/latest 2>/dev/null && break; sleep 0.2; done
print_ref() { DEVAGOTCHI_GITHUB_API=http://127.0.0.1:5056 "$root/deploy/compose/install.sh" "$@" --print-ref; }
[[ "$(print_ref)" == v9.8.7 ]] || fail "the release channel fetches the newest release's files"
[[ "$(print_ref --channel main)" == main ]] || fail "the main channel fetches main's files"
[[ "$(print_ref --tag v0.1.0-alpha.1)" == v0.1.0-alpha.1 ]] || fail "--tag fetches that tag's files"
[[ "$(print_ref --track ghcr.io/x/devagotchi:1.2.3)" == v1.2.3 ]] || fail "--track :1.2.3 fetches v1.2.3's files"
[[ "$(print_ref --track ghcr.io/x/devagotchi:main)" == main ]] || fail "--track :main fetches main's files"
[[ "$(print_ref --tag v0.1.0 --ref other)" == other ]] || fail "--ref wins"
echo "PASS install.sh: the deploy files come from the image's own release"

# The registry that stands in for GHCR, with this commit's image as the track to follow.
docker run -d --name "$registry" -p 127.0.0.1:5055:5000 \
  registry:2@sha256:a3d8aaa63ed8681a604f1dea0aa03f100d5895b6a58ace528858a7b332415373 >/dev/null
for _ in $(seq 1 30); do curl -fsS -o /dev/null http://127.0.0.1:5055/v2/ 2>/dev/null && break; sleep 1; done
track=localhost:5055/devagotchi:main
docker tag "$image" "$track"
docker push -q "$track" >/dev/null

out=$("$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" 2>&1) \
  || { printf '%s\n' "$out" >&2; fail "install.sh brings the stack up"; }
[[ "$(env_get DEVAGOTCHI_IMAGE)" == localhost:5055/devagotchi@sha256:* ]] || fail "the image is pinned by digest"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub answers healthy on its port"
grep -q "https://hub.test.example/claim#" <<<"$out" || fail "install.sh prints the claim link"
echo "PASS install.sh: stack up, image pinned by digest, claim link printed"

good=$(env_get DEVAGOTCHI_IMAGE)
"$dir/update.sh" || fail "an update with nothing new is a no-op"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$good" ]] || fail "nothing new changes nothing"
echo "PASS update.sh: nothing new, nothing changed"

# An image that is not a hub at all: deployed, found unhealthy, rolled back, remembered.
bad=caddy:2@sha256:36c24ad91a7ff7bc4c87fe22bfa8df3c4b18da0773d73fc12ee2c52b98c0bb7e
sed -i "s|^DEVAGOTCHI_TRACK=.*|DEVAGOTCHI_TRACK=$bad|" "$dir/.env"
if "$dir/update.sh"; then fail "an unhealthy image is reported as a failure"; fi
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$good" ]] || fail "it rolls back to the digest that ran"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy again"
ls "$DEVAGOTCHI_UPDATE_STATE"/pre-deploy/db-*.dump >/dev/null || fail "the database is backed up before a deploy"
"$dir/update.sh" | grep -q "skipping $bad" || fail "a digest that failed is not tried again"
echo "PASS update.sh: an unhealthy image is rolled back and not retried"

DEVAGOTCHI_BACKUP_DIR="$work/backups" "$dir/backup.sh" >/dev/null || fail "backup.sh runs"
ls "$work"/backups/db-*.dump "$work"/backups/state-*.tgz >/dev/null || fail "backup.sh writes both files"
# (Listed whole, not piped to grep -q: an early exit would break tar's pipe under pipefail.)
listed=$(tar -tzf "$work"/backups/state-*.tgz) || fail "the state archive reads back"
[[ -n "$listed" ]] || fail "the state archive has the hub's files"
echo "PASS backup.sh: database dump and state archive"

# Restoring it: what happened after the backup is gone, and the hub is healthy on what it held.
psql_hub() { (cd "$dir" && docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi -Atc "$1"); }
pg_image=$(cd "$dir" && docker inspect --format '{{.Image}}' "$(docker compose ps -q postgres)")
state_volume=$(docker volume ls -q --filter "label=com.docker.compose.volume=hub-state")
tenants=$(psql_hub "SELECT count(*) FROM devagotchi.tenancy_tenants")
psql_hub "CREATE TABLE devagotchi.after_the_backup (x int)" >/dev/null
docker run --rm --network none -v "$state_volume:/state" "$pg_image" touch /state/after-the-backup
"$dir/backup.sh" --restore "$work"/backups/db-*.dump "$work"/backups/state-*.tgz >/dev/null || fail "backup.sh --restore runs"
[[ -z "$(psql_hub "SELECT to_regclass('devagotchi.after_the_backup')")" ]] || fail "a table made after the backup is gone"
docker run --rm --network none -v "$state_volume:/state" "$pg_image" sh -c 'test ! -e /state/after-the-backup' \
  || fail "a file made after the backup is gone"
[[ "$(psql_hub "SELECT count(*) FROM devagotchi.tenancy_tenants")" == "$tenants" ]] || fail "the backup's rows are back"
health=$(curl -fsS "http://127.0.0.1:$port/healthz") || fail "the hub answers after a restore"
grep -q '"ok":true' <<<"$health" || fail "the hub is healthy after a restore: $health"
grep -q '"audit":{[^}]*"ok":true' <<<"$health" || fail "the audit chain verifies after a restore: $health"
echo "PASS backup.sh --restore: the database and state are the backup's, the hub healthy on them"

# The hub's site (tests/fixtures/neutral-site): checked with the hub image, put in place,
# served; nothing of the built-in site shows. This runs the published image, built from
# main, not this commit: it gets the fixture's files that image reads (`site_files`), so a
# site file a change adds reaches this test once the image it ships in is published. The
# hub's own tests check every file of the fixture against this commit's code.
# (Output captured, never piped to grep -q: an early exit would fail the pipe under pipefail.)
page() { curl -fsS "http://127.0.0.1:$port/$1"; }
has() { [[ "$(page "$1" 2>/dev/null)" == *"$2"* ]]; }
wait_page() { for _ in $(seq 1 30); do has "$1" "$2" && return 0; sleep 1; done; return 1; }
hub_log() { (cd "$dir" && docker compose logs --no-color hub 2>/dev/null) || true; }
install_site() {
  "$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
    --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" "$@"
}
site_files="site.json tokens.json assets content/landing.json content/messages.json content/docs.md
  content/privacy.md content/terms.md content/support.md"
mkdir -p "$work/site/content"
for file in $site_files; do cp -R "$root/tests/fixtures/neutral-site/$file" "$work/site/$file"; done
out=$(install_site --site "$work/site" 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --site puts a site in place"; }
grep -q "site Lumen Relay (lumen-relay) checks out" <<<"$out" || fail "install.sh checks the site with the hub image"
[[ "$(env_get DEVAGOTCHI_SITE_DIR)" == "$dir/site" ]] || fail ".env names the site directory"
[[ -f "$dir/site/site.json" && "$(stat -c %a "$dir/site/site.json")" == 644 ]] || fail "the site is in place, readable by the hub"
wait_page "" "<title>A new Lumen Relay · Lumen Relay</title>" || fail "the hub serves the site"
has "" Devagotchi && fail "nothing of the built-in site shows"
has docs "<h1>Lumen Relay</h1>" || fail "the public pages are the site's"
echo "PASS install.sh --site: checked, in place, served"

# A change to the directory, then `docker compose up -d hub`: served, no rebuild.
sed -i 's/"name": "Lumen Relay"/"name": "Lumen Relay Two"/' "$dir/site/site.json"
(cd "$dir" && docker compose up -d hub >/dev/null 2>&1) || fail "docker compose up -d hub"
wait_page "" "<title>A new Lumen Relay Two · Lumen Relay Two</title>" || fail "a change to the site is served"
echo "PASS a change to the site directory is served on docker compose up -d hub, no rebuild"

# A change that does not check out is refused, and the hub keeps the site it had.
cp "$dir/site/site.json" "$work/site-two.json"
printf '{ broken' > "$dir/site/site.json"
for _ in $(seq 1 30); do
  [[ "$(hub_log)" == *"still serving the site it had"* ]] && break
  sleep 1
done
grep -q "site.json:.*still serving the site it had" <<<"$(hub_log)" || fail "the hub says why it refused the site"
has "" "Lumen Relay Two" || fail "the hub keeps the site it had"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub stays healthy"
cp "$work/site-two.json" "$dir/site/site.json"
echo "PASS a site change that does not check out is refused; the hub keeps its site"

# A bad site from install.sh never reaches the hub; a good one alone, with --site-only.
cp -R "$work/site" "$work/bad-site"
printf '{"colors": {"acent": "red"}}\n' > "$work/bad-site/tokens.json"
if out=$("$root/deploy/compose/install.sh" --dir "$dir" --site "$work/bad-site" --site-only 2>&1); then
  fail "install.sh refuses a site that does not check out"
fi
grep -q "tokens.json colors.acent" <<<"$out" || { printf '%s\n' "$out" >&2; fail "it says what is wrong"; }
grep -q acent "$dir/site/tokens.json" && fail "the bad site never reached the hub's directory"
"$root/deploy/compose/install.sh" --dir "$dir" --site "$work/site" --site-only >/dev/null 2>&1 \
  || fail "install.sh --site-only puts a good site in place"
wait_page "" "<title>A new Lumen Relay · Lumen Relay</title>" || fail "the site from --site-only is served"
echo "PASS install.sh --site-only: a bad site refused before it is live, a good one served"

# A re-run without --site keeps the site; --no-site goes back to the built-in one.
out=$(install_site 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh re-runs"; }
[[ "$(env_get DEVAGOTCHI_SITE_DIR)" == "$dir/site" ]] || fail "a re-run keeps the site"
wait_page "" "Lumen Relay" || fail "the site is still served"
out=$(install_site --no-site 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --no-site"; }
[[ -z "$(env_get DEVAGOTCHI_SITE_DIR)" ]] || fail "--no-site clears the site directory"
wait_page "" "<title>A new Devagotchi hub · Devagotchi</title>" || fail "the built-in site is back"
echo "PASS install.sh: a re-run keeps the site, --no-site restores the built-in one"

# A hosted hub: install.sh again with the tenancy, an operator and Sign in with Google, its
# client id and secret from a secrets file (as the secret store writes one).
cat > "$work/hub.env" <<'EOF'
DEVAGOTCHI_GOOGLE_CLIENT_ID=test-client.apps.googleusercontent.com
DEVAGOTCHI_GOOGLE_CLIENT_SECRET='test-secret-not-real'
EOF
out=$("$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" \
  --tenancy multi --operators email:ops@test.example --google --env-file "$work/hub.env" \
  --analytics-retention-days 30 2>&1) \
  || { printf '%s\n' "$out" >&2; fail "install.sh re-runs the stack as a hosted hub"; }
[[ "$(stat -c %a "$dir/.env")" == 600 ]] || fail ".env is root's alone"
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY)" == multi ]] || fail ".env names the tenancy"
[[ "$(env_get DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS)" == 30 ]] || fail ".env names how long raw visits are kept"
grep -q "test-secret-not-real" <<<"$out" && fail "install.sh printed a secret"
# An operator named by email counts only once that address is verified, which a new server
# cannot do yet, so the claim stays open (ai-operated-deployment, "First run").
grep -q "/claim#" <<<"$out" || fail "a hosted hub with an email operator still prints its setup link"
grep -q "email:ops@test.example run it too, once they sign in with that address verified" <<<"$out" \
  || fail "install.sh says who runs a hosted hub: whoever claims it, and the email operator once verified"
curl -fsS "http://127.0.0.1:$port/" | grep -q "Get started" || fail "the hosted landing page gets people started"
[[ "$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:$port/claim")" == 200 ]] || fail "/claim stays open on a hosted hub until it is claimed"
curl -fsS "http://127.0.0.1:$port/auth/login" | grep -q "Continue with Google" || fail "the sign-in page offers Google"
grep -q "^Telemetry: once a day" <<<"$out" || fail "install.sh says what telemetry sends"
echo "PASS install.sh: a hosted hub with an operator and Google, its secrets kept 0600, its claim open"
# A deploy that turned telemetry off by hand in .env (docs/telemetry.md) stays off when re-run.
printf 'DEVAGOTCHI_TELEMETRY=off
' >> "$dir/.env"

# A re-run that does not repeat the hosted flags keeps them. Omitting --tenancy used to
# write single and drop the operators and the sign-in providers.
out=$("$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" 2>&1) \
  || { printf '%s\n' "$out" >&2; fail "install.sh re-run without the hosted flags"; }
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY)" == multi ]] || fail "a re-run keeps tenancy multi"
[[ "$(env_get DEVAGOTCHI_HUB_OPERATORS)" == email:ops@test.example ]] || fail "a re-run keeps the operators"
env_get DEVAGOTCHI_HUB_PROVIDERS | grep -q google || fail "a re-run keeps Sign in with Google"
[[ "$(env_get DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS)" == 30 ]] || fail "a re-run keeps how long raw visits are kept"
[[ "$(env_get DEVAGOTCHI_TELEMETRY)" == off ]] || fail "a re-run keeps telemetry turned off"
grep -q "/claim#" <<<"$out" || fail "the re-run of a hosted hub still prints its setup link while unclaimed"
echo "PASS install.sh: a re-run keeps tenancy, operators, sign-in providers, analytics and telemetry off"

# The deploy files come with the image, from the commit its label names. The local registry
# holds two images of the running hub, relabelled with made-up commits; a file server holds
# those commits' deploy files: the first's as they are with a marker, the second's with a
# hub that cannot start.
good=$(env_get DEVAGOTCHI_IMAGE)
next_rev=1111111111111111111111111111111111111111 bad_rev=2222222222222222222222222222222222222222
lost_rev=3333333333333333333333333333333333333333
for rev in "$next_rev" "$bad_rev" "$lost_rev"; do
  printf 'FROM %s\nLABEL org.opencontainers.image.revision=%s\n' "$good" "$rev" \
    | docker build -q -t "localhost:5055/devagotchi:${rev:0:4}" - >/dev/null
  docker push -q "localhost:5055/devagotchi:${rev:0:4}" >/dev/null
done
for rev in "$next_rev" "$bad_rev"; do
  mkdir -p "$work/files/$rev/deploy/compose"
  cp "$root"/deploy/compose/{compose.yaml,update.sh,backup.sh} "$work/files/$rev/deploy/compose/"
done
printf '# deploy files of %s\n' "$next_rev" >> "$work/files/$next_rev/deploy/compose/compose.yaml"
sed -i 's|"listen": "0.0.0.0:8787"|"listen": "not-an-address"|' "$work/files/$bad_rev/deploy/compose/compose.yaml"
python3 -m http.server 18791 --bind 127.0.0.1 --directory "$work/files" >/dev/null 2>&1 &
files_pid=$!
export DEVAGOTCHI_FILES_BASE=http://127.0.0.1:18791
for _ in $(seq 1 30); do curl -fsS -o /dev/null "$DEVAGOTCHI_FILES_BASE/" 2>/dev/null && break; sleep 1; done
track_to() { sed -i "s|^DEVAGOTCHI_TRACK=.*|DEVAGOTCHI_TRACK=localhost:5055/devagotchi:${1:0:4}|" "$dir/.env"; }

track_to "$next_rev"
"$dir/update.sh" || fail "a healthy image deploys with its commit's files"
grep -q "deploy files of $next_rev" "$dir/compose.yaml" || fail "compose.yaml is the image's commit's"
[[ "$(env_get DEVAGOTCHI_REVISION)" == "$next_rev" ]] || fail ".env names the commit the files came from"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == localhost:5055/devagotchi@sha256:* ]] || fail "the new image is pinned by digest"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy on the new image and files"
next=$(env_get DEVAGOTCHI_IMAGE)
echo "PASS update.sh: a new image brings the deploy files of its commit"

track_to "$bad_rev"
if "$dir/update.sh"; then fail "files that leave the hub unhealthy are a failure"; fi
grep -q "deploy files of $next_rev" "$dir/compose.yaml" || fail "the files that ran before are back"
grep -q '"listen": "0.0.0.0:8787"' "$dir/compose.yaml" || fail "the broken compose.yaml is gone"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$next" ]] || fail "the image that ran before is back"
[[ "$(env_get DEVAGOTCHI_REVISION)" == "$next_rev" ]] || fail "the commit that ran before is back"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy again"
echo "PASS update.sh: an image whose files leave the hub unhealthy is rolled back with them"

track_to "$lost_rev"
if "$dir/update.sh"; then fail "an image whose commit's files cannot be had is not deployed"; fi
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$next" ]] || fail "nothing changed for files that could not be fetched"
grep -q "deploy files of $next_rev" "$dir/compose.yaml" || fail "compose.yaml unchanged"
echo "PASS update.sh: no files from the image's commit, no deploy"
# ClickHouse is the statistics, not the hub: with one that never turns healthy, a healthy hub
# image still deploys and stays, instead of being rolled back and refused from then on. A
# Caddy stands in for it: it runs, and it never answers ClickHouse's health check.
sick_rev=4444444444444444444444444444444444444444
printf 'FROM %s\nLABEL org.opencontainers.image.revision=%s\n' "$next" "$sick_rev" \
  | docker build -q -t "localhost:5055/devagotchi:${sick_rev:0:4}" - >/dev/null
docker push -q "localhost:5055/devagotchi:${sick_rev:0:4}" >/dev/null
mkdir -p "$work/files/$sick_rev/deploy/compose"
cp "$root"/deploy/compose/{compose.yaml,update.sh,backup.sh} "$work/files/$sick_rev/deploy/compose/"
printf 'DEVAGOTCHI_CLICKHOUSE_IMAGE=%s\n' "$bad" >> "$dir/.env"
track_to "$sick_rev"
"$dir/update.sh" || fail "a sick ClickHouse does not fail a healthy hub's deploy"
[[ "$(env_get DEVAGOTCHI_REVISION)" == "$sick_rev" ]] || fail "the new image is kept with a sick ClickHouse"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy with a sick ClickHouse"
echo "PASS update.sh: a ClickHouse that never turns healthy does not cost a healthy hub its deploy"
echo "DEPLOY SCRIPTS PASSED"
