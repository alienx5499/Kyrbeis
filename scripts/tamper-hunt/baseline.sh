#!/usr/bin/env bash
# Save or restore the seven ledger tables of the throwaway database (K4.6).
#   baseline.sh save | restore
# Runs psql inside the throwaway container, so it needs no host psql. Only the
# project kyrbeis-tamper is touched; TAMPER_DATABASE_URL must be set as a guard.
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${TAMPER_DATABASE_URL:?TAMPER_DATABASE_URL is not set}"
TABLES=(ledgers tables blocks revisions digests outbox anchors)
psql_in() {
  docker compose -f skeleton/docker-compose.yml -p kyrbeis-tamper exec -T postgres \
    psql -q -U kyrbeis -d kyrbeis_test -v ON_ERROR_STOP=1
}
case "${1:-}" in
  save)
    {
      echo "DROP SCHEMA IF EXISTS tamper_baseline CASCADE; CREATE SCHEMA tamper_baseline;"
      for t in "${TABLES[@]}"; do echo "CREATE TABLE tamper_baseline.$t AS TABLE public.$t;"; done
    } | psql_in
    ;;
  restore)
    {
      echo "SET session_replication_role = replica;"
      echo "TRUNCATE $(IFS=,; echo "${TABLES[*]}") RESTART IDENTITY;"
      for t in "${TABLES[@]}"; do echo "INSERT INTO public.$t SELECT * FROM tamper_baseline.$t;"; done
    } | psql_in
    ;;
  *) echo "usage: baseline.sh save|restore" >&2; exit 2 ;;
esac
