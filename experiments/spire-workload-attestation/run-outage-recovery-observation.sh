#!/usr/bin/env bash
set -euo pipefail

: "${SPIRE_HOME:?Set SPIRE_HOME to the extracted SPIRE 1.16.0 release directory}"
: "${SPIRE_LAB_DIR:?Set SPIRE_LAB_DIR to the running lab directory}"
SERVER="$(cd "$SPIRE_HOME" && pwd)/bin/spire-server"
AGENT="$(cd "$SPIRE_HOME" && pwd)/bin/spire-agent"
SERVER_SOCKET="$SPIRE_LAB_DIR/socket/server.sock"
AGENT_SOCKET="/tmp/spire-workload-attestation-agent.sock"
SERVER_PID_FILE="$SPIRE_LAB_DIR/server.pid"
AGENT_PID_FILE="$SPIRE_LAB_DIR/agent.pid"
LOG="$SPIRE_LAB_DIR/outage-recovery-watch.log"
OUTAGE_SECONDS="${SPIRE_OUTAGE_SECONDS:-12}"
RECOVERY_SECONDS="${SPIRE_RECOVERY_OBSERVE_SECONDS:-75}"

[[ -S "$AGENT_SOCKET" && -f "$SERVER_PID_FILE" && -f "$AGENT_PID_FILE" ]] || {
  echo "A running lab with server.pid and agent.pid is required." >&2; exit 2;
}
server_pid="$(cat "$SERVER_PID_FILE")"
agent_pid="$(cat "$AGENT_PID_FILE")"
kill -0 "$server_pid" 2>/dev/null || { echo "Recorded SPIRE Server is not running." >&2; exit 2; }
kill -0 "$agent_pid" 2>/dev/null || { echo "SPIRE Agent must remain running for this test." >&2; exit 2; }

# Start the stream before the interruption so the evidence captures one continuous client.
timeout --signal=INT "$((OUTAGE_SECONDS + RECOVERY_SECONDS))s" "$AGENT" api watch -socketPath "$AGENT_SOCKET" >"$LOG" 2>&1 &
watch_pid=$!
sleep 3

echo "Stopping only the SPIRE Server; the Agent and Workload API client remain running."
kill "$server_pid"
for _ in $(seq 1 10); do
  if ! kill -0 "$server_pid" 2>/dev/null; then break; fi
  sleep 1
done
sleep "$OUTAGE_SECONDS"

echo "Restarting SPIRE Server with the same lab data and socket."
"$SERVER" run -config "$SPIRE_LAB_DIR/conf/server/server.conf" \
  -dataDir "$SPIRE_LAB_DIR/server-data" -socketPath "$SERVER_SOCKET" \
  >"$SPIRE_LAB_DIR/server-recovery.log" 2>&1 &
new_server_pid=$!
echo "$new_server_pid" > "$SERVER_PID_FILE"

healthy=0
for _ in $(seq 1 30); do
  if "$SERVER" healthcheck -socketPath "$SERVER_SOCKET" >/dev/null 2>&1; then healthy=1; break; fi
  sleep 1
done
if [[ "$healthy" != 1 ]]; then
  echo "SERVER_RECOVERY=FAIL; server recovery log follows:" >&2
  cat "$SPIRE_LAB_DIR/server-recovery.log" >&2
  kill "$watch_pid" 2>/dev/null || true
  exit 1
fi

set +e
wait "$watch_pid"
watch_status=$?
set -e
if [[ ! -s "$LOG" ]]; then
  echo "No continuous Workload API watch output was captured." >&2
  exit 1
fi

updates="$(grep -E '^SVID Valid After:' "$LOG" | sed 's/^[^:]*:[[:space:]]*//' | sort -u | wc -l | tr -d ' ')"
if [[ "$updates" -lt 2 ]]; then
  echo "RECOVERY_ROTATION=NOT_PROVEN (only $updates distinct validity start times)" >&2
  cat "$LOG" >&2
  exit 1
fi

echo "SERVER_RECOVERY=PASS"
echo "AGENT_REMAINED_RUNNING=PASS"
echo "WORKLOAD_API_STREAM_CAPTURE=PASS"
echo "DISTINCT_SVID_VALID_AFTER_TIMES=$updates"
echo "WATCH_EXIT_STATUS=$watch_status"
echo "LIMITATION=This proves server restart and subsequent stream updates only; it does not prove expired-SVID rejection, outage-time dispatch denial, or production revocation freshness."
