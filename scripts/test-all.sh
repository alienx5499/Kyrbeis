#!/usr/bin/env bash
# Run every test with a throwaway Postgres in Docker (H16). Prints variable names only.
set -euo pipefail

cd "$(dirname "$0")/.."
COMPOSE=(docker compose -f skeleton/docker-compose.yml)

if ! docker info >/dev/null 2>&1; then
  echo "test:all needs Docker, and Docker is not running. Start it and try again." >&2
  exit 1
fi

KYRBEIS_PG_PASSWORD=$(openssl rand -hex 16)
SANDBOX_PW=$(openssl rand -hex 16)
export KYRBEIS_PG_PASSWORD

trap '"${COMPOSE[@]}" down -v >/dev/null 2>&1 || true' EXIT

"${COMPOSE[@]}" up -d --wait postgres

# Same role as ci.yml; the value reaches psql through the exec environment only.
echo "CREATE ROLE sandbox_tamper LOGIN PASSWORD :'pw'" |
  "${COMPOSE[@]}" exec -T -e SANDBOX_PW="$SANDBOX_PW" postgres \
    sh -c 'psql -U kyrbeis -d kyrbeis_test -v ON_ERROR_STOP=1 -v pw="$SANDBOX_PW"' >/dev/null

export DATABASE_URL="postgres://kyrbeis:${KYRBEIS_PG_PASSWORD}@127.0.0.1:5433/kyrbeis_test"
export KYRBEIS_SANDBOX_DATABASE_URL="postgres://sandbox_tamper:${SANDBOX_PW}@127.0.0.1:5433/kyrbeis_test"
export KYRBEIS_REQUIRE_DB=1

status=0
cargo nextest run --workspace || status=$?
pnpm test:vectors || { [ "$status" -ne 0 ] || status=$?; }
pnpm test:hooks || { [ "$status" -ne 0 ] || status=$?; }
pnpm -r test || { [ "$status" -ne 0 ] || status=$?; }
exit "$status"
