#!/usr/bin/env bash
set -euo pipefail

: "${DATABASE_URL:?DATABASE_URL must point to a disposable PostgreSQL database}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
MIGRATION="${ROOT_DIR}/experiments/rustls-hybrid-tls13/migrations/postgresql/0001_agent_authority.sql"

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --file "$MIGRATION"

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.agents (
    tenant_id, agent_id, display_name, purpose, owner_subject_id,
    agent_type, environment, status, model_policy_id
) VALUES (
    'tenant-a', 'agent-a', 'Inventory reader', 'Read approved SaaS inventory',
    'human:owner-a', 'governance', 'test', 'active', 'model-policy:readonly'
);

INSERT INTO aegis_authority.agent_invocation_bindings (
    tenant_id, agent_id, binding_id, principal_type, subject_id,
    environment, not_before, expires_at, created_by
) VALUES (
    'tenant-a', 'agent-a', 'binding-a', 'human', 'human:operator-a',
    'test', clock_timestamp() - interval '1 minute',
    clock_timestamp() + interval '1 hour', 'human:admin-a'
);

INSERT INTO aegis_authority.tool_grants (
    tenant_id, agent_id, grant_id, grant_version, tool_id, operation_id,
    schema_version, side_effect_class, resource_scope, constraints,
    not_before, expires_at, created_by
) VALUES (
    'tenant-a', 'agent-a', 'grant-a', 1, 'saas.inventory', 'list',
    1, 'read', '{"resource_type":"application","ids":["app:crm"]}'::jsonb,
    '{}'::jsonb, clock_timestamp() - interval '1 minute',
    clock_timestamp() + interval '1 hour', 'human:admin-a'
);

INSERT INTO aegis_authority.agent_audit_events (
    event_id, tenant_id, agent_id, event_type, actor_principal_type,
    actor_subject_id, correlation_id, decision, reason_code
) VALUES (
    'event-a', 'tenant-a', 'agent-a', 'authorization_decision', 'human',
    'human:operator-a', 'corr-a', 'allow', 'test_smoke'
);
SQL

# Tenant-scoped composite foreign keys must reject a foreign-tenant binding.
if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --command="
  INSERT INTO aegis_authority.agent_invocation_bindings (
    tenant_id, agent_id, binding_id, principal_type, subject_id,
    environment, not_before, expires_at, created_by
  ) VALUES (
    'tenant-b', 'agent-a', 'binding-cross-tenant', 'human', 'human:operator-b',
    'test', clock_timestamp(), clock_timestamp() + interval '1 hour', 'human:admin-b'
  );
"; then
  echo "ERROR: cross-tenant binding unexpectedly succeeded" >&2
  exit 1
fi

# The audit trigger must reject both mutation classes.
if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --command="
  UPDATE aegis_authority.agent_audit_events
  SET reason_code = 'tampered'
  WHERE event_id = 'event-a';
"; then
  echo "ERROR: audit UPDATE unexpectedly succeeded" >&2
  exit 1
fi

if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --command="
  DELETE FROM aegis_authority.agent_audit_events WHERE event_id = 'event-a';
"; then
  echo "ERROR: audit DELETE unexpectedly succeeded" >&2
  exit 1
fi

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --tuples-only --no-align --command="
  SELECT
    (SELECT count(*) FROM aegis_authority.agents WHERE tenant_id='tenant-a' AND agent_id='agent-a') = 1
    AND (SELECT count(*) FROM aegis_authority.agent_invocation_bindings WHERE binding_id='binding-a') = 1
    AND (SELECT count(*) FROM aegis_authority.tool_grants WHERE grant_id='grant-a') = 1
    AND (SELECT count(*) FROM aegis_authority.agent_audit_events WHERE event_id='event-a' AND reason_code='test_smoke') = 1;
" | grep -qx t

echo "PostgreSQL migration smoke checks passed."
