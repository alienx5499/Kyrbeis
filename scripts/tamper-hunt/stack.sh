#!/usr/bin/env bash
# Throwaway stack for the tamper-hunt (K4). Project name kyrbeis-tamper.
#   . scripts/tamper-hunt/stack.sh up     (source it so the variables stay in your shell)
#   scripts/tamper-hunt/stack.sh down
#   eval "$(scripts/tamper-hunt/stack.sh env)"   (new shell: re-derive the variables)
# `stack.sh env` prints export lines read from the running containers: the
# password from the Postgres container, the token from the API process. It
# refuses (exit 1) when stdout is a terminal; TH_FORCE_TTY=1 simulates that for
# tests. Only eval or pipe its output; never print or log it. Variables: TAMPER_DATABASE_URL,
# KYRBEIS_API_URL, KYRBEIS_API_TOKEN, KYRBEIS_API_ADDR, KYRBEIS_MIRROR_DIR.
# Secrets live in shell variables only; nothing secret is written to a file or printed.
_th_root="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")/../.." && pwd)"
_th_compose=(docker compose -f "$_th_root/skeleton/docker-compose.yml" -p kyrbeis-tamper)
_th_state="${TMPDIR:-/tmp}/kyrbeis-tamper-state"

_th_up() {
  docker info >/dev/null 2>&1 || { echo "the tamper stack needs Docker, and Docker is not running" >&2; return 1; }
  [ -z "${TAMPER_DATABASE_URL:-}" ] || { echo "TAMPER_DATABASE_URL is already set; run down first" >&2; return 1; }
  mkdir -p "$_th_state" && chmod 700 "$_th_state" || return 1
  local scheme=postgres pw
  pw=$(openssl rand -hex 16)
  export KYRBEIS_PG_PASSWORD="$pw"
  "${_th_compose[@]}" up -d --wait postgres || return 1
  export TAMPER_DATABASE_URL="${scheme}://kyrbeis:${pw}@127.0.0.1:5433/kyrbeis_test"
  export KYRBEIS_API_TOKEN
  KYRBEIS_API_TOKEN=$(openssl rand -hex 16)
  export KYRBEIS_API_ADDR=127.0.0.1:8787
  export KYRBEIS_API_URL=http://127.0.0.1:8787
  export KYRBEIS_MIRROR_DIR="$_th_state/mirror"
  mkdir -p "$KYRBEIS_MIRROR_DIR"
  (cd "$_th_root" && DATABASE_URL="$TAMPER_DATABASE_URL" cargo run -q -p kyrbeis-api \
    >"$_th_state/api.log" 2>&1 & echo $! >"$_th_state/api.pid")
  local i
  for i in $(seq 1 120); do
    curl -sf "$KYRBEIS_API_URL/health" >/dev/null 2>&1 && { echo "stack is up (variable names: TAMPER_DATABASE_URL, KYRBEIS_API_URL, KYRBEIS_API_TOKEN)"; return 0; }
    sleep 2
  done
  echo "the API did not start; see the log in the state folder" >&2
  return 1
}

_th_down() {
  if [ -f "$_th_state/api.pid" ]; then
    local pid
    pid=$(cat "$_th_state/api.pid")
    pkill -P "$pid" 2>/dev/null
    kill "$pid" 2>/dev/null
  fi
  "${_th_compose[@]}" down -v >/dev/null 2>&1
  rm -rf "$_th_state"
  unset TAMPER_DATABASE_URL KYRBEIS_PG_PASSWORD KYRBEIS_API_TOKEN KYRBEIS_API_URL KYRBEIS_API_ADDR KYRBEIS_MIRROR_DIR
  if docker ps -a --filter label=com.docker.compose.project=kyrbeis-tamper -q | grep -q .; then
    echo "project kyrbeis-tamper still has containers" >&2
    return 1
  fi
  echo "project kyrbeis-tamper is gone"
}

_th_env() {
  if [ -t 1 ] || [ "${TH_FORCE_TTY:-}" = 1 ]; then
    echo "stack.sh env prints secrets: never print them to a terminal; use eval \"\$(stack.sh env)\" or a pipe" >&2
    return 1
  fi
  local pw pid tok scheme=postgres
  pw=$("${_th_compose[@]}" exec -T postgres printenv POSTGRES_PASSWORD 2>/dev/null) || {
    echo "the tamper stack is not running" >&2; return 1; }
  pid=$(cat "$_th_state/api.pid" 2>/dev/null) || { echo "no API pid; run up first" >&2; return 1; }
  tok=$(ps eww -o command= -p "$pid" $(pgrep -P "$pid" 2>/dev/null) 2>/dev/null | tr ' ' '\n' | sed -n 's/^KYRBEIS_API_TOKEN=//p' | head -n 1)
  [ -n "$tok" ] || { echo "could not read the API token from the API process" >&2; return 1; }
  echo "export TAMPER_DATABASE_URL='${scheme}://kyrbeis:${pw}@127.0.0.1:5433/kyrbeis_test'"
  echo "export KYRBEIS_API_TOKEN='${tok}'"
  echo "export KYRBEIS_API_ADDR='127.0.0.1:8787'"
  echo "export KYRBEIS_API_URL='http://127.0.0.1:8787'"
  echo "export KYRBEIS_MIRROR_DIR='${_th_state}/mirror'"
}

case "${1:-}" in
  env) _th_env ;;
  up) _th_up ;;
  down) _th_down ;;
  *) echo "usage: stack.sh up|down|env" >&2; false ;;
esac
