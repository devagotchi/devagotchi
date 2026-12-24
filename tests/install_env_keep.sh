#!/usr/bin/env bash
# install.sh keeps tenancy, operators and sign-in providers when a re-run omits those flags.
# The pure half of that rule, with no Docker and no root. The deploy-script test re-runs
# install.sh itself against a hub.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=../deploy/compose/env.sh
. "$root/deploy/compose/env.sh"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
cat > "$dir/.env" <<'EOF'
DEVAGOTCHI_HUB_TENANCY=multi
DEVAGOTCHI_HUB_OPERATORS=email:ops@test.example
DEVAGOTCHI_HUB_PROVIDERS='[{"kind":"oidc","name":"nomen","label":"Shippin","issuer":"https://id.example.com","client_id_env":"DEVAGOTCHI_NOMEN_CLIENT_ID"}]'
DEVAGOTCHI_HUB_EMAIL='null'
DEVAGOTCHI_HUB_ANALYTICS=on
DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS=30
EOF

[[ "$(keep_env DEVAGOTCHI_HUB_TENANCY "" false "$dir/.env")" == multi ]]
[[ "$(keep_env DEVAGOTCHI_HUB_TENANCY single true "$dir/.env")" == single ]]
[[ "$(keep_env DEVAGOTCHI_HUB_OPERATORS "" false "$dir/.env")" == email:ops@test.example ]]
[[ "$(keep_env DEVAGOTCHI_HUB_OPERATORS "" true "$dir/.env")" == "" ]]
providers="$(keep_env DEVAGOTCHI_HUB_PROVIDERS '[]' false "$dir/.env")"
[[ "$providers" == *'"name":"nomen"'* ]]
[[ "$(keep_env DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS "" false "$dir/.env")" == 30 ]]
[[ "$(keep_env DEVAGOTCHI_HUB_EMAIL null false "$dir/.env")" == null ]]
[[ "$(keep_env DEVAGOTCHI_HUB_TENANCY "" false "$dir/missing.env")" == "" ]]
echo "PASS install.sh keeps omitted tenancy, operators and Shippin settings"

# Postgres's image (update.sh's one definition, POA&M 319): pgvector's, 19 for a new stack (no
# .env yet), 18 kept for a stack installed before the line was written, a stock image moved to
# its major's pgvector image, and an image the operator chose kept as it is.
# shellcheck source=../deploy/compose/update.sh
. "$root/deploy/compose/update.sh"
stock_18="postgres:18-bookworm@sha256:5c4783a8cc3f0074912164f94dfa1be4e043438f0f707cf968d7af9a0d31a2c8"
stock_19="postgres:19-bookworm@sha256:f8b826440669ad283328d2ac8326682539eddd91867904ad5abf4ec19269d241"
[[ "$(postgres_image "$dir/none.env")" == "$POSTGRES_19" ]]
[[ "$(postgres_image "$dir/.env")" == "$POSTGRES_18" ]]
printf 'DEVAGOTCHI_POSTGRES_IMAGE=%s\n' "$POSTGRES_19" >> "$dir/.env"
[[ "$(postgres_image "$dir/.env")" == "$POSTGRES_19" ]]
sed -i "s|^DEVAGOTCHI_POSTGRES_IMAGE=.*\$|DEVAGOTCHI_POSTGRES_IMAGE=$stock_18|" "$dir/.env"
[[ "$(postgres_image "$dir/.env")" == "$POSTGRES_18" ]]
sed -i "s|^DEVAGOTCHI_POSTGRES_IMAGE=.*\$|DEVAGOTCHI_POSTGRES_IMAGE='$stock_19'|" "$dir/.env"
[[ "$(postgres_image "$dir/.env")" == "$POSTGRES_19" ]]
sed -i 's|^DEVAGOTCHI_POSTGRES_IMAGE=.*$|DEVAGOTCHI_POSTGRES_IMAGE=registry.example.com/our/postgres:19|' "$dir/.env"
[[ "$(postgres_image "$dir/.env")" == registry.example.com/our/postgres:19 ]]
[[ "$(with_vector "$stock_18")" == "$POSTGRES_18" && "$(with_vector "$POSTGRES_18")" == "$POSTGRES_18" ]]
# Starting over (--reset) deletes the data: the project's major, whatever .env said.
[[ "$(postgres_image "$dir/.env" app.example.com)" == "$POSTGRES_19" ]]
# The pins: pgvector's image of the project's major for a new stack, and compose.yaml's default
# (a stack from before the line, on 18) the same one update.sh names.
[[ "$POSTGRES_19" == "pgvector/pgvector:pg$(tr -d '[:space:]' < "$root/deploy/postgres.version")-bookworm@sha256:"* ]]
[[ "$POSTGRES_18" == pgvector/pgvector:pg18-bookworm@sha256:* ]]
grep -qF -- "\${DEVAGOTCHI_POSTGRES_IMAGE:-$POSTGRES_18}" "$root/deploy/compose/compose.yaml"
echo "install_env_keep: ok"
