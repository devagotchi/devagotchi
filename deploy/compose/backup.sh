#!/usr/bin/env bash
# Back up the hub: its database (pg_dump, custom format) and its state volume (keys,
# machine enrolments, audit), kept for DEVAGOTCHI_BACKUP_DAYS (14). install.sh's timer runs
# it nightly. Copy the directory off this host too.
#
# Restore both, on a stack install.sh made (on a new server, run install.sh first):
#   sudo ./backup.sh --restore DB.dump STATE.tgz
# It replaces the database and the state volume with the backup's; anything since is lost.
# ClickHouse is not backed up here: it holds what Postgres's board history already holds.
# After a restore, or with an empty ClickHouse, `docker compose exec hub devagotchi hub
# analytics-resend --config /etc/devagotchi/hub.json` sends every event again; ClickHouse
# keeps one row per event.
#
# Each backup's result is recorded (DEVAGOTCHI_UPDATE_STATE/backups, a JSON object a line:
# when, whether it worked, the two files' sizes, why it failed), and update.sh shows the newest
# 20 to Cloud Admin › Settings › Updates, whose Back up now runs this.
set -euo pipefail
dir="${DEVAGOTCHI_DIR:-/opt/devagotchi-hub}"
out="${DEVAGOTCHI_BACKUP_DIR:-/var/backups/devagotchi-hub}"
days="${DEVAGOTCHI_BACKUP_DAYS:-14}"
state="${DEVAGOTCHI_UPDATE_STATE:-/var/lib/devagotchi-hub-update}"
cd "$dir"

# The stack is the one in this folder, never one compose finds by name from anywhere
# (COMPOSE_PROJECT_NAME set): a folder with no compose.yaml has no database to back up.
no_stack_here() {
  [[ -f compose.yaml ]] || { echo "devagotchi-hub-backup: no stack in $dir (no compose.yaml)" >&2; exit 1; }
}

# The hub-state volume, and an image with tar in it (the hub's own has no shell).
locate_state() {
  pg=$(docker compose ps -q postgres)
  project=$(docker inspect --format '{{index .Config.Labels "com.docker.compose.project"}}' "$pg")
  # By the project's label alone, then its hub-state among them: two label filters are either
  # one or the other to Docker, which would name every stack's hub-state on a host with two.
  volume=$(docker volume ls --filter "label=com.docker.compose.project=$project" \
    --format '{{.Name}} {{.Label "com.docker.compose.volume"}}' | awk '$2 == "hub-state" { print $1 }')
  [[ "$volume" != *$'\n'* ]] || { echo "devagotchi-hub-backup: more than one hub-state volume for project $project" >&2; exit 1; }
  [[ -n "$volume" ]] || { echo "devagotchi-hub-backup: no hub-state volume for project $project" >&2; exit 1; }
  image=$(docker inspect --format '{{.Image}}' "$pg")
}

if [[ "${1:-}" == --restore ]]; then
  db="${2:-}" archive="${3:-}"
  [[ -f "$db" && -f "$archive" ]] || { echo "usage: $0 --restore DB.dump STATE.tgz" >&2; exit 2; }
  no_stack_here
  # Nothing deploys while it runs. If a step fails the timer stays stopped, so no update lands
  # on a half-restored hub.
  systemctl stop devagotchi-hub-update.timer 2>/dev/null || true
  docker compose stop hub
  docker compose up -d --wait --wait-timeout 120 postgres
  docker compose exec -T postgres psql -v ON_ERROR_STOP=1 -q -h /var/run/postgresql -U devagotchi -d devagotchi \
    -c 'DROP SCHEMA IF EXISTS devagotchi CASCADE'
  docker compose exec -T postgres pg_restore --exit-on-error --clean --if-exists \
    -h /var/run/postgresql -U devagotchi -d devagotchi < "$db"
  locate_state
  docker run --rm -i --network none -v "$volume:/state" "$image" \
    sh -c 'find /state -mindepth 1 -delete && tar -C /state -xzf -' < "$archive"
  docker compose up -d --wait --wait-timeout 180 hub
  systemctl start devagotchi-hub-update.timer 2>/dev/null || true
  echo "devagotchi-hub-backup: restored $db and $archive"
  exit 0
fi

# This backup's result, however it ends (update.sh reads the record).
step="making $out" db_bytes="" state_bytes=""
json_str() {
  local s
  s=$(printf '%s' "$1" | tr '\n\r\t' '   ' | tr -d '\000-\037')
  s=${s//\\/\\\\}
  s=${s//\"/\\\"}
  printf '"%s"' "$s"
}
record() {
  local status="$1" ok=true reason=null
  set +e
  if [[ "$status" != 0 ]]; then ok=false reason=$(json_str "$step failed (exit $status)"); fi
  mkdir -p "$state" 2>/dev/null
  printf '{"at":%s,"ok":%s,"db_bytes":%s,"state_bytes":%s,"reason":%s}\n' "$(date +%s)" "$ok" \
    "${db_bytes:-null}" "${state_bytes:-null}" "$reason" >> "$state/backups" \
    || echo "devagotchi-hub-backup: could not record this backup in $state/backups" >&2
  exit "$status"
}
trap 'record $?' EXIT

install -d -m 0700 "$out"
ts=$(date -u +%Y%m%dT%H%M%SZ)
step="dumping the database"
no_stack_here
docker compose exec -T postgres pg_dump -h /var/run/postgresql -U devagotchi --format=custom devagotchi \
  > "$out/db-$ts.dump.part"
mv "$out/db-$ts.dump.part" "$out/db-$ts.dump"
step="finding the hub-state volume"
locate_state
step="archiving the state volume"
docker run --rm --network none -v "$volume:/state:ro" "$image" tar -C /state -czf - . > "$out/state-$ts.tgz.part"
mv "$out/state-$ts.tgz.part" "$out/state-$ts.tgz"
db_bytes=$(stat -c %s "$out/db-$ts.dump") state_bytes=$(stat -c %s "$out/state-$ts.tgz")
step="removing the backups older than $days days"
find "$out" -maxdepth 1 \( -name 'db-*.dump' -o -name 'state-*.tgz' \) -mtime +"$days" -delete
echo "devagotchi-hub-backup: $out/db-$ts.dump, $out/state-$ts.tgz"
