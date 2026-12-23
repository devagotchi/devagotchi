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
# The stack's own project name, never a real stack's (`devagotchi`, compose.yaml's `name`):
# a CI runner keeps Docker's volumes between jobs, and one another job left (Postgres 18 data
# under a fresh install's Postgres 19, 2026-12-21) stopped the first install here. What an
# earlier run of this test left under this name goes first; no real stack carries it.
export COMPOSE_PROJECT_NAME=dvg-deploy-test
docker ps -aq --filter "label=com.docker.compose.project=$COMPOSE_PROJECT_NAME" | xargs -r docker rm -f >/dev/null
docker volume ls -q --filter "label=com.docker.compose.project=$COMPOSE_PROJECT_NAME" | xargs -r docker volume rm >/dev/null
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

# The updater's status.json as the hub reads it, held to the handshake's contract
# (.ai/areas/deploy/operator-controlled-updates.md, "The handshake"), and the operator's wish
# as the hub writes it (whole, renamed into place). jq is the one install.sh installs.
status_json="$dir/control/status.json"
status_of() { jq -r "$1" "$status_json"; }
# shellcheck disable=SC2016 # $k is jq's
contract='
  def opt_str: . == null or type == "string";
  def has_all($k): ($k - keys) == [];
  def image: has_all(["digest", "revision"]) and (.digest | type == "string") and (.revision | opt_str);
  def event: type == "object" and has_all(["at", "outcome", "digest", "revision", "reason"])
    and (.at | type == "number")
    and (.outcome | . == "deployed" or . == "unchanged" or . == "rolled_back" or . == "failed" or . == "paused")
    and (.digest | opt_str) and (.revision | opt_str) and (.reason | opt_str);
  has_all(["checked_at", "track", "channel", "tag", "paused", "running", "newest", "previous", "last",
           "done", "history", "backups", "notes"])
  and (.checked_at | type == "number") and (now - .checked_at < 600)
  and (.track | type == "string") and (.channel | type == "string")
  and (.tag | opt_str) and (.paused | type == "boolean")
  and (.running == null or (.running | image and has_all(["since"])
       and (.since == null or (.since | type == "number"))))
  and (.newest == null or (.newest | image)) and (.previous == null or (.previous | image))
  and (.last | event)
  and (.done | type == "object" and has_all(["update_now", "roll_back", "backup_now"])
       and (.update_now | opt_str) and (.roll_back | opt_str) and (.backup_now | opt_str))
  and (.history | type == "array" and length <= 50 and all(.[]; event))
  and (.backups | type == "array" and length <= 20 and all(.[]; type == "object"
       and has_all(["at", "ok", "db_bytes", "state_bytes", "reason"]) and (.at | type == "number")
       and (.ok | type == "boolean") and (.db_bytes == null or (.db_bytes | type == "number"))
       and (.state_bytes == null or (.state_bytes | type == "number")) and (.reason | opt_str)))
  and (.notes | type == "array" and length <= 50
       and all(.[]; (.revision | type == "string") and (.title | type == "string")))'
check_status() {
  jq -e "$contract" "$status_json" >/dev/null || { cat "$status_json" >&2 || true; fail "status.json keeps the handshake's contract ($1)"; }
}
wish() { printf '%s\n' "$1" > "$dir/control/.wish.new" && mv "$dir/control/.wish.new" "$dir/control/wish.json"; }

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
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" \
  --owner-email owner@test.example 2>&1) \
  || { printf '%s\n' "$out" >&2; fail "install.sh brings the stack up"; }
[[ "$(env_get DEVAGOTCHI_IMAGE)" == localhost:5055/devagotchi@sha256:* ]] || fail "the image is pinned by digest"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub answers healthy on its port"
grep -q "https://hub.test.example/claim#" <<<"$out" || fail "install.sh prints the claim link"
echo "PASS install.sh: stack up, image pinned by digest, claim link printed"
# The owner's address (ADR 0020, amended 2026-12-23): in .env, said beside the link, and in force on
# the claim page, which offers a fresh link by email only with mail too (this stack has none).
[[ "$(env_get DEVAGOTCHI_HUB_OWNER_EMAIL)" == owner@test.example ]] || fail ".env names the owner's address"
grep -q "emails a fresh one to owner@test.example" <<<"$out" || fail "install.sh says where a fresh link goes"
claim_state=$(curl -fsS -H "Sec-Fetch-Site: same-origin" "http://127.0.0.1:$port/api/v1/identity/claim")
grep -q '"owner_email":true,"mail":false' <<<"$claim_state" || fail "the claim page knows the owner's address and that it has no mail ($claim_state)"
if grep -q "owner@test.example" <<<"$claim_state"; then fail "the claim page never shows the owner's address"; fi
echo "PASS install.sh --owner-email: kept in .env, said beside the link, never shown on the claim page"
# The server's public address is found only when certain; hub.test.example resolves nowhere, so
# none is written, and install.sh says why (update.sh finds it later, the same way).
grep -q "no public address is set, and it is left so: ." <<<"$out" || fail "install.sh says why it set no public address ($out)"
if grep -q '^DEVAGOTCHI_HUB_PUBLIC_IPV4=' "$dir/.env"; then fail "and writes no DEVAGOTCHI_HUB_PUBLIC_IPV4 line"; fi
[[ -s "$DEVAGOTCHI_UPDATE_STATE/address-why" ]] || fail "update.sh, run by install.sh, says why too"
echo "PASS install.sh: no public address it can be sure of, none written, and why said"

# The folder the hub shares with its updater: the hub's user's alone, mounted into the hub
# where it looks, and status.json in it, from the update install.sh ran.
good=$(env_get DEVAGOTCHI_IMAGE)
[[ "$(stat -c '%u:%g %a' "$dir/control")" == "65532:65532 700" ]] || fail "install.sh makes control/ the hub's user's, 0700"
hub_id=$(cd "$dir" && docker compose ps -q hub)
mount=$(docker inspect --format '{{range .Mounts}}{{if eq .Destination "/var/lib/devagotchi-updates"}}{{.Source}}{{end}}{{end}}' "$hub_id")
[[ "$mount" == "$dir/control" ]] || fail "the hub has control/ at /var/lib/devagotchi-updates (got $mount)"
hub_env=$(docker inspect --format '{{range .Config.Env}}{{println .}}{{end}}' "$hub_id")
grep -qx 'DEVAGOTCHI_UPDATES_DIR=/var/lib/devagotchi-updates' <<<"$hub_env" || fail "the hub is told where the folder is"
check_status "after install.sh"
[[ "$(stat -c %u "$status_json")" == 65532 ]] || fail "status.json is the hub's user's to read"
[[ "$(status_of .last.outcome)|$(status_of .running.digest)|$(status_of .channel)|$(status_of .previous)" == "deployed|${good#*@}|main|null" ]] \
  || fail "status.json: deployed, running the pinned digest, on main, nothing before it"
[[ "$(status_of '.history[0].outcome')" == deployed ]] || fail "the first deploy is in the history"
echo "PASS install.sh: control/ the hub's user's, mounted at /var/lib/devagotchi-updates; status.json written"

# An update reaching a stack installed before any of this (devagotchi.com): a control/ Docker
# made root's, no jq, no path unit beside the timer's service. The first run of the update.sh
# it brings mends the folder, installs jq and writes the path unit, before anything starts a
# container. Stand-ins keep this host as it is: a PATH of everything but jq, an apt-get that
# "installs" jq by linking the real one, a systemd directory of the test's own, and a
# systemctl that records what it is asked.
mkdir -p "$work/stub" "$work/installed" "$work/systemd" "$work/nojq"
for d in /usr/local/sbin /usr/local/bin /usr/sbin /usr/bin /sbin /bin; do
  [[ -d "$d" ]] || continue
  for f in "$d"/*; do
    name=${f##*/}
    [[ "$name" == jq || -e "$work/nojq/$name" || -L "$work/nojq/$name" ]] && continue
    ln -s "$f" "$work/nojq/$name" 2>/dev/null || true
  done
done
cat > "$work/stub/apt-get" <<'EOF'
#!/usr/bin/env bash
# A stand-in for apt-get: records what it is asked, and "installs" jq.
printf 'apt-get %s\n' "$*" >> "$STUB_LOG"
if [[ "$*" == *"install -y jq"* ]]; then ln -sf "$REAL_JQ" "$STUB_INSTALLED/jq"; fi
EOF
cat > "$work/stub/systemctl" <<'EOF'
#!/usr/bin/env bash
# A stand-in for systemctl: records what it is asked.
printf 'systemctl %s\n' "$*" >> "$STUB_LOG"
EOF
chmod 0755 "$work/stub/apt-get" "$work/stub/systemctl"
printf '[Service]\nType=oneshot\nEnvironment=DEVAGOTCHI_DIR=%s\nExecStart=%s/update.sh\n' "$dir" "$dir" \
  > "$work/systemd/devagotchi-hub-update.service"
chown 0:0 "$dir/control"
chmod 0755 "$dir/control"
rm -f "$status_json"
out=$(PATH="$work/stub:$work/installed:$work/nojq" STUB_LOG="$work/stub.log" STUB_INSTALLED="$work/installed" \
  REAL_JQ="$(command -v jq)" DEVAGOTCHI_SYSTEMD_DIR="$work/systemd" "$dir/update.sh" 2>&1) \
  || { printf '%s\n' "$out" >&2; fail "the first run on a stack installed before this"; }
[[ "$(stat -c '%u:%g %a' "$dir/control")" == "65532:65532 700" ]] || fail "it gives control/ back to the hub's user, 0700"
grep -q "gave $dir/control to the hub's user, 0700 (it was 0:0 755)" <<<"$out" || fail "it says so ($out)"
if ! { grep -qx 'apt-get install -y jq' "$work/stub.log" && grep -q "installed jq" <<<"$out"; }; then
  fail "it installs jq with apt-get ($out)"
fi
expected=$(bash -c '. "$1" && path_unit "$2"' _ "$dir/update.sh" "$dir")
[[ "$(cat "$work/systemd/devagotchi-hub-update.path")" == "$expected" ]] || fail "it writes the path unit, from the one definition"
grep -qx "PathChanged=$dir/control/wish.json" "$work/systemd/devagotchi-hub-update.path" || fail "the path unit watches this stack's wish.json"
if ! { grep -qx 'systemctl daemon-reload' "$work/stub.log" && grep -qx 'systemctl enable --now devagotchi-hub-update.path' "$work/stub.log"; }; then
  fail "it enables the path unit ($(cat "$work/stub.log"))"
fi
if grep -q 'PathChanged=' "$root/deploy/compose/install.sh"; then fail "install.sh holds no copy of the path unit"; fi
check_status "the first run on a stack installed before this"
# A control/ that is a link is refused, and nothing is done through it; the run goes on.
mv "$dir/control" "$work/control.real"
mkdir -p "$work/elsewhere"
chmod 0755 "$work/elsewhere"
ln -s "$work/elsewhere" "$dir/control"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "a linked control/ does not fail the run"; }
grep -q "is a link, refused" <<<"$out" || fail "a linked control/ is refused ($out)"
[[ "$(stat -c '%u %a' "$work/elsewhere")" == "0 755" && ! -e "$work/elsewhere/status.json" ]] || fail "nothing is done through the link"
rm "$dir/control"
mv "$work/control.real" "$dir/control"
echo "PASS update.sh: on a stack installed before this, it mends control/, installs jq and the path unit; a linked control/ is refused"

"$dir/update.sh" || fail "an update with nothing new is a no-op"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$good" ]] || fail "nothing new changes nothing"
[[ "$(status_of .last.outcome)|$(status_of '.history | length')" == "unchanged|1" ]] || fail "nothing new is not in the history"
[[ "$(env_get DEVAGOTCHI_HUB_OWNER_EMAIL)" == owner@test.example ]] || fail "update.sh keeps the owner's address"
echo "PASS update.sh: nothing new, nothing changed (the owner's address kept)"

# An image that is not a hub at all: deployed, found unhealthy, rolled back, remembered.
bad=caddy:2@sha256:36c24ad91a7ff7bc4c87fe22bfa8df3c4b18da0773d73fc12ee2c52b98c0bb7e
sed -i "s|^DEVAGOTCHI_TRACK=.*|DEVAGOTCHI_TRACK=$bad|" "$dir/.env"
if "$dir/update.sh"; then fail "an unhealthy image is reported as a failure"; fi
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$good" ]] || fail "it rolls back to the digest that ran"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy again"
ls "$DEVAGOTCHI_UPDATE_STATE"/pre-deploy/db-*.dump >/dev/null || fail "the database is backed up before a deploy"
check_status "an automatic rollback"
[[ "$(status_of '.history[0].outcome')|$(status_of '.history[0].digest')" == "rolled_back|${good#*@}" ]] \
  || fail "the history has the rollback, naming the image it returned to"
[[ "$(status_of '.history[0].reason')" == "undid ${bad#*@}"*": the hub did not answer healthy" ]] \
  || fail "the rollback says what it undid and why ($(status_of '.history[0].reason'))"
"$dir/update.sh" | grep -q "skipping $bad" || fail "a digest that failed is not tried again"
[[ "$(status_of .last.outcome)|$(status_of '.history[0].outcome')" == "unchanged|rolled_back" ]] \
  || fail "a skipped digest is not in the history"
echo "PASS update.sh: an unhealthy image is rolled back and not retried; status.json says so"

DEVAGOTCHI_BACKUP_DIR="$work/backups" "$dir/backup.sh" >/dev/null || fail "backup.sh runs"
ls "$work"/backups/db-*.dump "$work"/backups/state-*.tgz >/dev/null || fail "backup.sh writes both files"
# (Listed whole, not piped to grep -q: an early exit would break tar's pipe under pipefail.)
listed=$(tar -tzf "$work"/backups/state-*.tgz) || fail "the state archive reads back"
[[ -n "$listed" ]] || fail "the state archive has the hub's files"
tail -n 1 "$DEVAGOTCHI_UPDATE_STATE/backups" | jq -e '.ok and .db_bytes > 0 and .state_bytes > 0 and .reason == null' >/dev/null \
  || fail "backup.sh records the backup, with its sizes"
# One that fails is recorded with why: no stack in that directory, so no database to dump.
mkdir -p "$work/no-stack"
if DEVAGOTCHI_DIR="$work/no-stack" DEVAGOTCHI_BACKUP_DIR="$work/backups-none" "$root/deploy/compose/backup.sh" >/dev/null 2>&1; then
  fail "a backup with no stack fails"
fi
tail -n 1 "$DEVAGOTCHI_UPDATE_STATE/backups" | jq -e '(.ok | not) and (.reason | startswith("dumping the database failed"))' >/dev/null \
  || fail "a failed backup is recorded with why"
echo "PASS backup.sh: database dump and state archive, each run recorded"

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
[[ "$(env_get DEVAGOTCHI_HUB_OWNER_EMAIL)" == owner@test.example ]] || fail "a re-run that omits --owner-email keeps it"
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
# Each space's own address: a hosted hub's suffix is hub.<the install's domain> by default, and the
# edge gets a certificate for a live space's address under it (the home space's random name, made
# when the store opened) and for no other name there.
suffix=hub.hub.test.example
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY_DOMAINS)" == "$suffix" ]] || fail "a hosted hub's spaces get their addresses under hub.<its domain>"
grep -q "Each space answers at its own address under $suffix" <<<"$out" || fail "install.sh says where each space answers"
home_address=$(cd "$dir" && docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi -tAc \
  "SELECT host FROM devagotchi.tenancy_hosts WHERE kind = 'random' ORDER BY created_at LIMIT 1")
[[ "$home_address" == *".$suffix" ]] || fail "the home space has its address under $suffix (found ${home_address:-none})"
ask() { curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:$port/tls/ask?domain=$1"; }
[[ "$(ask "$home_address")" == 200 ]] || fail "the edge may get a certificate for a live space's address"
[[ "$(ask "nobody-here-11.$suffix")" == 404 ]] || fail "no certificate for a name under the suffix nobody holds"
[[ "$(ask "$suffix")" == 404 ]] || fail "no certificate for the suffix itself"
echo "PASS install.sh: a hosted hub's spaces answer under hub.<its domain>; a certificate for a live space's address only"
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
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY_DOMAINS)" == "$suffix" ]] || fail "a re-run keeps the spaces' suffix"
echo "PASS install.sh: a re-run keeps tenancy, operators, sign-in providers, analytics, telemetry off and the spaces' suffix"

# A hosted stack installed before the suffix existed: update.sh writes the default once; a suffix
# the operator cleared (--tenancy-domains none) stays cleared through a re-run and an update.
grep -v '^DEVAGOTCHI_HUB_TENANCY_DOMAINS=' "$dir/.env" > "$dir/.env.new" && mv "$dir/.env.new" "$dir/.env" && chmod 600 "$dir/.env"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "update.sh on a hosted stack from before the suffix"; }
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY_DOMAINS)" == "$suffix" ]] || fail "update.sh gives a hosted stack from before the suffix hub.<its domain>"
grep -q "each space answers at its own address under $suffix" <<<"$out" || fail "update.sh says it set the suffix"
out=$("$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" \
  --tenancy-domains none 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --tenancy-domains none"; }
grep -q '^DEVAGOTCHI_HUB_TENANCY_DOMAINS=$' "$dir/.env" || fail "--tenancy-domains none leaves an empty line"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "update.sh after --tenancy-domains none"; }
grep -q '^DEVAGOTCHI_HUB_TENANCY_DOMAINS=$' "$dir/.env" || fail "update.sh keeps a cleared suffix cleared"
[[ "$(ask "$home_address")" == 404 ]] || fail "with no suffix, no space's address gets a certificate"
out=$("$root/deploy/compose/install.sh" --domain hub.test.example --rp-id test.example \
  --edge external --hub-bind 127.0.0.1 --hub-port "$port" --dir "$dir" --no-timer --track "$track" \
  --tenancy-domains "$suffix" 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --tenancy-domains $suffix"; }
[[ "$(env_get DEVAGOTCHI_HUB_TENANCY_DOMAINS)" == "$suffix" ]] || fail "--tenancy-domains names the suffix"
echo "PASS update.sh: a hosted stack from before the suffix gets hub.<its domain> once; a cleared one stays cleared"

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
undid=$(tail -n 1 "$DEVAGOTCHI_UPDATE_STATE/bad")
check_status "a rollback with its deploy files"
[[ "$(status_of .last.outcome)|$(status_of .last.digest)|$(status_of .last.revision)" == "rolled_back|${next#*@}|$next_rev" ]] \
  || fail "status.json: rolled back to the image and commit that ran"
[[ "$(status_of .last.reason)" == "undid ${undid#*@} (rev ${bad_rev:0:7}): the hub did not answer healthy" ]] \
  || fail "status.json: the rollback names what it undid ($(status_of .last.reason))"
[[ "$(status_of .previous.digest)|$(status_of .running.revision)" == "${good#*@}|$next_rev" ]] \
  || fail "status.json: what runs, and what a roll back would return to"
echo "PASS update.sh: an image whose files leave the hub unhealthy is rolled back with them"

track_to "$lost_rev"
if "$dir/update.sh"; then fail "an image whose commit's files cannot be had is not deployed"; fi
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$next" ]] || fail "nothing changed for files that could not be fetched"
grep -q "deploy files of $next_rev" "$dir/compose.yaml" || fail "compose.yaml unchanged"
[[ "$(status_of .last.outcome)" == failed && "$(status_of .last.reason)" == "could not fetch compose.yaml of $lost_rev"* ]] \
  || fail "status.json: a failed run, and why"
if "$dir/update.sh" >/dev/null; then fail "still not deployed"; fi
[[ "$(status_of '[.history[] | select(.outcome == "failed")] | length')" == 1 ]] || fail "a failure that persists is one history entry"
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

# The operator's wishes, as the hub writes them from Cloud Admin › Settings › Updates, each
# driven on this stack and read back from status.json. A newer image on :main (the main
# channel of this registry's repository), labelled with its commit and the repository it
# was built from, its deploy files served, and what it changes over the running commit as
# GitHub's compare answers (the stand-in API from the start).
sed -i '/^DEVAGOTCHI_CLICKHOUSE_IMAGE=/d' "$dir/.env"
sick=$(env_get DEVAGOTCHI_IMAGE)
main_rev=5555555555555555555555555555555555555555
printf 'FROM %s\nLABEL org.opencontainers.image.revision=%s\nLABEL org.opencontainers.image.source=https://github.com/devagotchi/devagotchi\n' \
  "$sick" "$main_rev" | docker build -q -t localhost:5055/devagotchi:main - >/dev/null
docker push -q localhost:5055/devagotchi:main >/dev/null
main_digests=$(docker image inspect --format '{{range .RepoDigests}}{{println .}}{{end}}' localhost:5055/devagotchi:main)
main_image=$(grep -m1 '^localhost:5055/devagotchi@' <<<"$main_digests")
mkdir -p "$work/files/$main_rev/deploy/compose" "$work/api/repos/devagotchi/devagotchi/compare"
cp "$root"/deploy/compose/{compose.yaml,update.sh,backup.sh} "$work/files/$main_rev/deploy/compose/"
printf '%s\n' '{"total_commits": 2, "commits": [
  {"sha": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "commit": {"message": "Make the first change\n\nWhy it was made."}},
  {"sha": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "commit": {"message": "Make the second change"}}]}' \
  > "$work/api/repos/devagotchi/devagotchi/compare/$sick_rev...$main_rev"
export DEVAGOTCHI_GITHUB_API=http://127.0.0.1:5056

# Paused, on the main channel: the channel is written to .env as the track, nothing deploys,
# and status.json shows what waits and what it changes.
wish '{"channel": "main", "tag": null, "paused": true, "update_now": null, "roll_back": null, "backup_now": null, "by": "acct_test", "at": 1766300000}'
"$dir/update.sh" || fail "a paused run is not a failure"
[[ "$(env_get DEVAGOTCHI_TRACK)|$(env_get DEVAGOTCHI_CHANNEL)" == "localhost:5055/devagotchi:main|main" ]] \
  || fail "the channel the operator chose is .env's track"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$sick" ]] || fail "a pause holds the image that runs"
check_status "paused"
[[ "$(status_of .paused)|$(status_of .last.outcome)|$(status_of .channel)" == "true|paused|main" ]] || fail "status.json: paused, on main"
[[ "$(status_of .newest.digest)|$(status_of .newest.revision)" == "${main_image#*@}|$main_rev" ]] || fail "status.json: the newest, which waits"
[[ "$(status_of '[.notes[] | .title] | join("|")')" == "Make the second change|Make the first change" ]] \
  || fail "status.json: what the newest changes, newest first ($(status_of .notes))"
"$dir/update.sh" >/dev/null || fail "a second paused run"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$sick" ]] || fail "the pause still holds"
[[ "$(status_of '[.history[] | select(.outcome == "paused")] | length')" == 1 ]] || fail "a pause that holds is one history entry"
echo "PASS wish: a pause holds; the channel is the track; status.json shows the newest and what it changes"

# Update now: the newest deploys, and the ask is answered; asked again with nothing newer,
# it is answered and in the history.
wish '{"channel": "main", "tag": null, "paused": false, "update_now": "now-1", "roll_back": null, "backup_now": null, "by": "acct_test", "at": 1766300001}'
"$dir/update.sh" || fail "update now deploys"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$main_image" ]] || fail "update now deploys the channel's newest"
check_status "update now"
[[ "$(status_of .done.update_now)|$(status_of .last.outcome)|$(status_of .running.revision)" == "now-1|deployed|$main_rev" ]] \
  || fail "status.json: update now answered, deployed"
[[ "$(status_of .newest)|$(status_of '.notes | length')|$(status_of '.running.since | type')" == "null|0|number" ]] \
  || fail "status.json: nothing newer, no notes, since when it runs"
[[ "$(status_of .previous.digest)|$(status_of .previous.revision)" == "${sick#*@}|$sick_rev" ]] \
  || fail "status.json: previous is what a roll back would deploy"
wish '{"channel": "main", "tag": null, "paused": false, "update_now": "now-2", "roll_back": null, "backup_now": null, "by": "acct_test", "at": 1766300002}'
"$dir/update.sh" || fail "update now with nothing newer"
[[ "$(status_of .done.update_now)|$(status_of .last.outcome)|$(status_of '.history[0].outcome')" == "now-2|unchanged|unchanged" ]] \
  || fail "update now with nothing newer is answered and in the history"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$main_image" ]] || fail "nothing newer, nothing deployed"
echo "PASS wish: update now deploys and is answered; with nothing newer, answered and recorded"

# Roll back: the image that ran before, with its commit's deploy files; the one undone is
# marked bad, is not deployed again, and the ask is not acted on twice.
wish '{"channel": "main", "tag": null, "paused": false, "update_now": "now-2", "roll_back": "back-1", "backup_now": null, "by": "acct_test", "at": 1766300003}'
"$dir/update.sh" || fail "a roll back the operator asked for"
[[ "$(env_get DEVAGOTCHI_IMAGE)|$(env_get DEVAGOTCHI_REVISION)" == "$sick|$sick_rev" ]] || fail "roll back returns to the one before"
grep -qxF "$main_image" "$DEVAGOTCHI_UPDATE_STATE/bad" || fail "the image undone is marked bad"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy after the roll back"
check_status "roll back"
[[ "$(status_of .last.outcome)|$(status_of .last.digest)|$(status_of .last.revision)|$(status_of .done.roll_back)" \
   == "rolled_back|${sick#*@}|$sick_rev|back-1" ]] || fail "status.json: rolled back to the one before, answered"
[[ "$(status_of .last.reason)" == "undid ${main_image#*@} (rev ${main_rev:0:7}): asked by the operator" ]] \
  || fail "status.json: the roll back names what it undid ($(status_of .last.reason))"
[[ "$(status_of .running.digest)|$(status_of .newest.digest)" == "${sick#*@}|${main_image#*@}" ]] \
  || fail "status.json: the one returned to runs; the one undone is still the channel's newest"
[[ "$(status_of .previous.digest)" == "${next#*@}" ]] || fail "status.json: previous is now the one before that"
"$dir/update.sh" >/dev/null || fail "a run after the roll back"
[[ "$(env_get DEVAGOTCHI_IMAGE)" == "$sick" ]] || fail "the image undone is not deployed again, nor the roll back repeated"
echo "PASS wish: roll back returns to the one before, says what it undid, and holds"

# Back up now: a backup in the nightly's place, answered and listed with its sizes.
before=$(date +%s)
wish '{"channel": "main", "tag": null, "paused": false, "update_now": "now-2", "roll_back": "back-1", "backup_now": "save-1", "by": "acct_test", "at": 1766300004}'
DEVAGOTCHI_BACKUP_DIR="$work/backups-now" "$dir/update.sh" || fail "back up now"
ls "$work"/backups-now/db-*.dump "$work"/backups-now/state-*.tgz >/dev/null || fail "back up now writes a backup"
check_status "back up now"
[[ "$(status_of .done.backup_now)" == save-1 ]] || fail "status.json: back up now answered"
[[ "$(status_of "(.backups[0] | .ok and .db_bytes > 0 and .state_bytes > 0 and .at >= $before)")" == true ]] \
  || fail "status.json: the backup, with its sizes ($(status_of '.backups[0]'))"
echo "PASS wish: back up now, answered and listed"

# A pinned version: the tag channel follows :1.2.3 of the same repository.
docker tag "$sick" localhost:5055/devagotchi:1.2.3
docker push -q localhost:5055/devagotchi:1.2.3 >/dev/null
wish '{"channel": "tag", "tag": "v1.2.3", "paused": false, "update_now": "now-2", "roll_back": "back-1", "backup_now": "save-1", "by": "acct_test", "at": 1766300005}'
"$dir/update.sh" || fail "the tag channel"
[[ "$(env_get DEVAGOTCHI_TRACK)|$(env_get DEVAGOTCHI_CHANNEL)" == "localhost:5055/devagotchi:1.2.3|tag" ]] || fail "the tag channel is .env's track"
check_status "tag channel"
running_now=$(env_get DEVAGOTCHI_IMAGE)
[[ "$(status_of .channel)|$(status_of .tag)|$(status_of .running.digest)" == "tag|v1.2.3|${running_now#*@}" ]] \
  || fail "status.json: the tag channel, its version, what runs"
echo "PASS wish: the tag channel follows :1.2.3"

# A wish that does not read is ignored, with why; the run goes on and status.json is written.
printf '{ not json' > "$dir/control/wish.json"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "a wish that does not read does not fail the run"; }
grep -q "control/wish.json does not read as the operator's wish" <<<"$out" || fail "the updater says why it ignored the wish"
wish '{"channel": "nightly", "paused": false}'
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "a wish with an unknown channel does not fail the run"; }
grep -q "channel is release, main or tag" <<<"$out" || fail "the updater names what does not read"
[[ "$(env_get DEVAGOTCHI_TRACK)" == localhost:5055/devagotchi:1.2.3 ]] || fail "an ignored wish changes nothing"
check_status "an ignored wish"
echo "PASS wish: one that does not read is ignored, with why"

# A re-run of install.sh keeps the folder and the wish in it, and the wish's channel wins
# over its --track (it says so).
wish '{"channel": "main", "tag": null, "paused": true, "update_now": "now-2", "roll_back": "back-1", "backup_now": "save-1", "by": "acct_test", "at": 1766300006}'
cp "$dir/control/wish.json" "$work/wish.json"
out=$(install_site 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh re-runs with a wish in place"; }
cmp -s "$dir/control/wish.json" "$work/wish.json" || fail "a re-run keeps the operator's wish"
[[ "$(stat -c '%u:%g %a' "$dir/control")" == "65532:65532 700" ]] || fail "a re-run keeps control/ the hub's user's"
grep -q "wins over --channel, --tag and --track" <<<"$out" || fail "install.sh says the operator's channel wins over its flags"
[[ "$(status_of .paused)|$(status_of .last.outcome)|$(env_get DEVAGOTCHI_IMAGE)" == "true|paused|$sick" ]] \
  || fail "the re-run's update holds, paused"
echo "PASS install.sh: a re-run keeps control/ and the operator's wish"

# Paths are the boundaries, names are aliases (ADR 0011): the product's hosts go to .env once,
# as the names the hub's list starts with, and no name to Caddy. Each part answers under its path
# on every name, the server's address included; a part's own name gets its requests only once
# the hub has proven it, which an edge elsewhere never lets it here, so nothing is sent on.
out=$(install_site --hosts test.example 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --hosts"; }
# shellcheck disable=SC2016 # expanded by the inner shell
expected_hub=$(bash -c '. "$1" && site_hub_hosts "$2"' _ "$dir/update.sh" test.example)
[[ "$(env_get DEVAGOTCHI_HOSTS_SITE)" == test.example ]] || fail ".env names the site"
[[ "$(env_get DEVAGOTCHI_HUB_HOSTS)" == "'$expected_hub'" ]] || fail "install.sh writes the hub's hosts"
grep -q '^DEVAGOTCHI_CADDY_SITES=' "$dir/.env" && fail "install.sh writes no names for Caddy"
# The status a request for $2 on name $1 answers, and where it leads (`Location` as sent).
on() {
  curl -s -o /dev/null -D - -H "Host: $1" "http://127.0.0.1:$port$2" \
    | awk 'NR == 1 { code = $2 } tolower($1) == "location:" { to = $2 } END { sub(/\r$/, "", to); print code, to }'
}
[[ "$(on hub.test.example /cloud)" != 308* ]] || fail "ops. not proven: the app keeps /cloud ($(on hub.test.example /cloud))"
[[ "$(on "127.0.0.1:$port" /ops)" == "303 /cloud" ]] \
  || fail "the server's address opens Cloud Admin at /ops ($(on "127.0.0.1:$port" /ops))"
# Each part on the address itself: its page, or a step on the same name (a sign-in first).
for path in / /app /auth/login /cloud; do
  answer=$(on "127.0.0.1:$port" "$path")
  [[ "$answer" == "200 " || "$answer" == "303 /"* ]] || fail "the server's address loads $path ($answer)"
done
[[ "$(on ops.test.example /)" == "303 /cloud" ]] \
  || fail "a name given ops opens Cloud Admin at its root ($(on ops.test.example /))"
# Caddy's file, as compose renders it from .env: every name on demand behind the hub's check, from
# Let's Encrypt, its usual certificate else its short-lived one (the only kind for an IP address),
# the server's address among them as the name a browser on the IP is served; names under localhost
# on Caddy's own CA, still behind the check. The pinned Caddy reads it.
sed -i 's/^DEVAGOTCHI_HUB_PUBLIC_IPV4=.*/DEVAGOTCHI_HUB_PUBLIC_IPV4=203.0.113.7/' "$dir/.env"
grep -q '^DEVAGOTCHI_HUB_PUBLIC_IPV4=' "$dir/.env" || echo 'DEVAGOTCHI_HUB_PUBLIC_IPV4=203.0.113.7' >> "$dir/.env"
(cd "$dir" && docker compose config --format json) | jq -r '.configs.caddy.content' > "$work/Caddyfile" \
  || fail "compose renders Caddy's file"
caddy_image=$(cd "$dir" && docker compose config --format json | jq -r '.services.caddy.image')
adapted=$(docker run --rm -v "$work/Caddyfile:/etc/caddy/Caddyfile:ro" "$caddy_image" \
  caddy adapt --config /etc/caddy/Caddyfile --adapter caddyfile 2>/dev/null) || fail "the pinned Caddy reads its file"
jq -e '.apps.tls.automation.on_demand.permission.endpoint == "http://hub:8787/tls/ask"' <<<"$adapted" >/dev/null \
  || fail "every name asks the hub first ($adapted)"
jq -e '[.apps.tls.automation.policies[] | select(.on_demand == true)] | length == 2' <<<"$adapted" >/dev/null \
  || fail "every other name is served on demand ($adapted)"
jq -e '.apps.tls.automation.policies[] | select(.on_demand == true and .subjects == null) | .issuers == [{"module":"acme"},{"module":"acme","profile":"shortlived"}]' <<<"$adapted" >/dev/null \
  || fail "every name, the server's address too: Let's Encrypt, else its short-lived certificate, never Caddy's own CA ($adapted)"
jq -e '.apps.tls.automation.policies[] | select(.subjects == ["*.*.localhost", "*.localhost"]) | .on_demand == true and .issuers == null' <<<"$adapted" >/dev/null \
  || fail "names under localhost: Caddy's own CA, behind the hub's check ($adapted)"
jq -e '[.apps.tls.automation.policies[] | select(.subjects == ["203.0.113.7"])] | length == 0' <<<"$adapted" >/dev/null \
  || fail "the server's address has no site of its own, which a handshake with no name never reaches ($adapted)"
jq -e '[.apps.http.servers[].tls_connection_policies[].default_sni] | all(. == "203.0.113.7")' <<<"$adapted" >/dev/null \
  || fail "a browser on the address, which sends no name, is served its certificate ($adapted)"
sed -i 's/^DEVAGOTCHI_HUB_PUBLIC_IPV4=203.0.113.7$/DEVAGOTCHI_HUB_PUBLIC_IPV4=/' "$dir/.env"
# A stack written before then: update.sh takes the names it gave Caddy out of .env, once.
printf 'DEVAGOTCHI_CADDY_SITES=test.example, hub.test.example\nDEVAGOTCHI_CUSTOM_DOMAINS=off\n' >> "$dir/.env"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "update.sh on an .env with Caddy's names"; }
grep -q "DEVAGOTCHI_CADDY_SITES and DEVAGOTCHI_CUSTOM_DOMAINS left .env" <<<"$out" || fail "update.sh says it retired them ($out)"
grep -qE '^(DEVAGOTCHI_CADDY_SITES|DEVAGOTCHI_CUSTOM_DOMAINS)=' "$dir/.env" && fail "they are out of .env"
[[ "$(stat -c %a "$dir/.env")" == 600 ]] || fail ".env stays 0600"
cp "$dir/.env" "$work/env.now"
out=$("$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "the run after"; }
cmp -s "$dir/.env" "$work/env.now" || fail "an .env without them is left alone"
echo "PASS hosts: every part under its path on every name and the address, no name for Caddy, the old names retired"

# A stack with no DEVAGOTCHI_HUB_PUBLIC_IPV4 (installed before it, or never certain) gets it
# from update.sh once the site resolves to this server's own public address. This host's names
# resolve nowhere and its addresses are private, so stand-ins say test.example resolves to
# 203.0.113.7 and that it is this server's own; the rest is the real stack: .env written, the
# hub made again with it, healthy. (The other cases, an address elsewhere, private, or one of
# two, and the rollback when the hub is not healthy, are the harness's: not on this stack.)
cat > "$work/stub/getent" <<'EOF'
#!/usr/bin/env bash
# A stand-in for getent: test.example resolves to 203.0.113.7.
[[ "$1" == ahostsv4 && "$2" == test.example ]] || exit 2
printf '203.0.113.7     STREAM test.example\n203.0.113.7     DGRAM\n203.0.113.7     RAW\n'
EOF
cat > "$work/stub/ip" <<'EOF'
#!/usr/bin/env bash
# A stand-in for ip: 203.0.113.7 is this server's own global address.
printf '2: eth0    inet 203.0.113.7/24 brd 203.0.113.255 scope global eth0\n'
EOF
chmod 0755 "$work/stub/getent" "$work/stub/ip"
sed -i '/^DEVAGOTCHI_HUB_PUBLIC_IPV4=/d' "$dir/.env"
out=$(PATH="$work/stub:$PATH" "$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "update.sh finding the public address"; }
grep -q "the hub has its public address, 203.0.113.7, healthy" <<<"$out" || fail "update.sh finds the address and says so ($out)"
[[ "$(env_get DEVAGOTCHI_HUB_PUBLIC_IPV4)" == 203.0.113.7 && "$(stat -c %a "$dir/.env")" == 600 ]] || fail ".env has it, 0600"
hub_env=$(docker inspect --format '{{range .Config.Env}}{{println .}}{{end}}' "$(cd "$dir" && docker compose ps -q hub)")
grep -qx 'DEVAGOTCHI_HUB_PUBLIC_IPV4=203.0.113.7' <<<"$hub_env" || fail "the hub was made again with it"
curl -fsS "http://127.0.0.1:$port/healthz" | grep -q '"ok":true' || fail "the hub is healthy with it"
[[ "$(status_of 'any(.history[]; .reason // "" | startswith("the server'"'"'s public address is 203.0.113.7"))')" == true ]] \
  || fail "status.json's history says so"
check_status "the public address found"
# One the operator cleared (install.sh --ip none: an empty line) is left alone.
out=$(install_site --hosts test.example --ip none 2>&1) || { printf '%s\n' "$out" >&2; fail "install.sh --ip none"; }
grep -qx 'DEVAGOTCHI_HUB_PUBLIC_IPV4=' "$dir/.env" || fail "--ip none writes it cleared"
out=$(PATH="$work/stub:$PATH" "$dir/update.sh" 2>&1) || { printf '%s\n' "$out" >&2; fail "the run after --ip none"; }
grep -qx 'DEVAGOTCHI_HUB_PUBLIC_IPV4=' "$dir/.env" || fail "a cleared address is left cleared"
grep -q "public address" <<<"$out" && fail "and nothing is said of it ($out)"
echo "PASS update.sh: the public address found once certain, the hub made again with it; a cleared one left alone"
# What is made again with it: every service that reads the address when it starts, the hub and,
# unless the edge is outside the stack (as here), Caddy, whose default_sni is the name a browser on
# the bare IP is served (POA&M 108). Caddy kept with 127.0.0.1 there fails every IP handshake.
edges="$work/edges" && mkdir -p "$edges" && : > "$edges/.env"
users_of() { (cd "$edges" && bash -c '. "$1" && address_users' _ "$root/deploy/compose/update.sh" | paste -sd' '); }
[[ "$(users_of)" == "hub caddy" ]] || fail "a stack with its own Caddy makes both again ($(users_of))"
printf "DEVAGOTCHI_EDGE='external'\n" > "$edges/.env"
[[ "$(users_of)" == "hub" ]] || fail "a stack whose edge is outside makes the hub again ($(users_of))"
echo "PASS update.sh: the public address makes again the hub and the stack's own Caddy, which serves the bare IP"
echo "DEPLOY SCRIPTS PASSED"
