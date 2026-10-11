#!/usr/bin/env bash
# A local Postgres for development, kept in .cache/postgres and reached through a Unix socket.
# Usage: scripts/db.sh start|stop|status|psql
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

DATA_DIR="$CACHE_DIR/postgres/data"
SOCKET_DIR="$CACHE_DIR/postgres/run"
PORT="${ITIL_DB_PORT:-54329}"
DATABASE=itil_mngr

initialize() {
  mkdir -p "$SOCKET_DIR"
  [[ -f "$DATA_DIR/PG_VERSION" ]] && return
  initdb --pgdata="$DATA_DIR" --auth=trust --username=postgres --encoding=UTF8 >/dev/null
}

start() {
  initialize
  pg_ctl --pgdata="$DATA_DIR" --log="$CACHE_DIR/postgres/server.log" --wait \
    --options="-k $SOCKET_DIR -p $PORT -c listen_addresses=''" start
  createdb --host="$SOCKET_DIR" --port="$PORT" --username=postgres "$DATABASE" 2>/dev/null || true
  echo "database: postgresql://postgres@/$DATABASE?host=$SOCKET_DIR&port=$PORT"
}

case "${1:-}" in
  start) start ;;
  stop) pg_ctl --pgdata="$DATA_DIR" --wait stop ;;
  status) pg_ctl --pgdata="$DATA_DIR" status ;;
  psql) exec psql --host="$SOCKET_DIR" --port="$PORT" --username=postgres "$DATABASE" ;;
  *) die "usage: scripts/db.sh start|stop|status|psql" ;;
esac
