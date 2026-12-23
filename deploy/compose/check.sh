#!/usr/bin/env bash
# Check a running compose stack: the hub answers through Caddy, it is an authorization
# server for AI clients, and its tables are in the stack's Postgres. On a hub nobody has
# claimed yet (always, with --fresh), it also checks the claim without making it (a claim is
# the app's /claim page, ADR 0020, and works once): the hub printed its link, the claim's
# endpoint says it is open and refuses a wrong code, `hub claim-link` prints the same link, and
# Postgres holds one hashed code and no owner, so your own claim afterwards still works. Run
# from deploy/compose/ after `docker compose up -d`. CI runs it with --fresh (`hub (compose)`).
set -euo pipefail
fresh=false
[[ "${1:-}" == --fresh ]] && fresh=true
cd "$(dirname "$0")"
set -a; . ./.env; set +a
url="${DEVAGOTCHI_PUBLIC_URL:-https://$DEVAGOTCHI_DOMAIN}"
curl_hub() { curl -sS --insecure --max-time 10 "$@"; }
ok() { printf 'ok   %s\n' "$1"; }
fail() { printf 'FAIL %s\n' "$1" >&2; docker compose logs --tail 60 >&2 || true; exit 1; }

for _ in $(seq 1 90); do
  if curl_hub -o /dev/null -f "$url/healthz" 2>/dev/null; then break; fi
  sleep 2
done
curl_hub -f "$url/healthz" >/dev/null || fail "the hub answers $url/healthz through Caddy"
ok "the hub answers $url/healthz through Caddy"

meta=$(curl_hub -f "$url/.well-known/oauth-authorization-server") || fail "authorization server metadata"
[[ "$meta" == *"\"issuer\":\"$url\""* ]] || fail "the hub is its own authorization server ($meta)"
ok "the hub is its own authorization server for AI clients"

status=$(curl_hub -o /dev/null -w '%{http_code}' -X POST "$url/mcp")
[[ "$status" == 401 ]] || fail "/mcp without a token is refused (got $status)"
ok "/mcp without a token is refused"

tables=$(docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi -tAc \
  "SELECT count(*) FROM information_schema.tables WHERE table_schema = 'devagotchi'
     AND table_name IN ('auth_accounts', 'auth_passkeys', 'oauth_tokens')")
[[ "$tables" == 3 ]] || fail "the hub's tables are in the devagotchi schema of the stack's Postgres (found $tables of 3)"
ok "the hub's tables are in the devagotchi schema of the stack's Postgres"
health=$(curl_hub "$url/healthz") || fail "/healthz answers"
[[ "$health" == *'"tenant_rls":true'* ]] \
  || fail "the hub's queries are held to row-level security ($health)"
ok "the hub's queries are held to row-level security (the devagotchi_hub role)"

# The stack's ClickHouse: the hub made its table there and has nothing waiting to send
# (a fresh stack's getting-started events at most, sent within seconds).
analytics_ready() {
  local health; health=$(curl_hub "$url/healthz") || return 1
  [[ "$health" == *'"configured":true'* && "$health" == *'"ready":true'* \
     && "$health" == *'"pending":0'* ]]
}
for _ in $(seq 1 60); do analytics_ready && break; sleep 1; done
analytics_ready || fail "the hub exports to the stack's ClickHouse and is caught up ($(curl_hub "$url/healthz"))"
ok "the hub exports its board events to the stack's ClickHouse, caught up"

# Unclaimed (CI never makes a passkey): the hub printed a claim link to its log when it
# started (the newest one works), its landing page offers the claim, and the code from the
# log claims it through Caddy. The browser half is tests/claim_browser.py. Nothing below
# prints the code, but on a failure fail() shows the hub's log, which has it.
home=$(curl_hub -f "$url/") || fail "the landing page answers"
if [[ "$home" != *'href="/claim"'* ]]; then
  $fresh && fail "the landing page of a fresh hub offers the claim"
  ok "the hub is claimed: claim checks skipped"
  exit 0
fi
ok "the landing page of an unclaimed hub offers the claim"

claim=$(docker compose logs --no-color hub 2>/dev/null | grep -o "$url/claim#[0-9A-Z-]*" | tail -1 || true)
[[ -n "$claim" ]] || fail "the hub printed a claim link to its log"
ok "the hub printed a claim link to its log (not shown)"

open=$(curl_hub "$url/api/v1/identity/claim") || fail "the claim's endpoint answers"
[[ "$open" == *'"state":"open"'* ]] || fail "the claim's endpoint says the hub is open to claim ($open)"
ok "the claim's endpoint says the hub is open to claim"
wrong=$(curl_hub -o /dev/null -w '%{http_code}' -X POST "$url/api/v1/identity/claim" -H "Origin: $url" \
  -H 'Content-Type: application/json' \
  -d '{"code":"0000-0000-0000-0000-0000-0000","password":"a long and unusual passphrase"}')
[[ "$wrong" == 403 ]] || fail "a wrong claim code is refused (got $wrong)"
ok "a wrong claim code is refused"

again=$(docker compose exec -T hub devagotchi hub claim-link --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json 2>/dev/null)
[[ "$again" == "$claim" ]] || fail "the claim-link command prints the live link again"
ok "the claim-link command prints the live link again (not shown)"

owners=$(docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi -tAc \
  "SELECT count(*) FROM devagotchi.auth_accounts WHERE owner = 1")
[[ "$owners" == 0 ]] || fail "nobody owns the hub before its claim (found $owners)"
codes=$(docker compose exec -T postgres psql -h /var/run/postgresql -U devagotchi -d devagotchi -tAc \
  "SELECT count(*) FROM devagotchi.auth_claim_codes")
[[ "$codes" == 1 ]] || fail "one claim code, as a hash, is in Postgres (found $codes)"
ok "no owner yet, and one hashed claim code, are in Postgres"
