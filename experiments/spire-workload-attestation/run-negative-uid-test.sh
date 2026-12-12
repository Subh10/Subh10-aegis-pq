#!/usr/bin/env bash
set -euo pipefail

: "${SPIRE_HOME:?Set SPIRE_HOME to the extracted SPIRE 1.16.0 release directory}"
: "${SPIRE_LAB_DIR:?Set SPIRE_LAB_DIR to the running lab directory}"
AGENT="$(cd "$SPIRE_HOME" && pwd)/bin/spire-agent"
SOCKET="$SPIRE_LAB_DIR/socket/agent.sock"
command -v runuser >/dev/null || { echo "runuser is required for the distinct-UID negative test" >&2; exit 2; }
[[ -S "$SOCKET" ]] || { echo "Agent Workload API socket not found: $SOCKET" >&2; exit 2; }

# Permit the unprivileged test process to connect; SPIRE must still deny it
# because its Unix UID has no matching registration entry.
chmod 0666 "$SOCKET"
OUT="$(mktemp -d)"
chmod 0777 "$OUT"
trap 'rm -rf "$OUT"' EXIT

if runuser -u nobody -- "$AGENT" api fetch x509 -socketPath "$SOCKET" -write "$OUT" >"$OUT/stdout.log" 2>"$OUT/stderr.log"; then
  echo "FAIL: unregistered UID unexpectedly obtained an X.509-SVID" >&2
  exit 1
fi

echo "NEGATIVE_UID_REQUEST=DENIED"
echo "Inspect $OUT/stderr.log and the SPIRE Agent log to confirm the denial is an authorization/attestation rejection, not a local socket or filesystem error."
cat "$OUT/stderr.log"
