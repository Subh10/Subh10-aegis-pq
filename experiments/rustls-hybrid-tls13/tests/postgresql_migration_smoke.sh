#!/usr/bin/env bash
set -euo pipefail

: "${DATABASE_URL:?DATABASE_URL must point to a disposable PostgreSQL database}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
MIGRATION="${ROOT_DIR}/experiments/rustls-hybrid-tls13/migrations/postgresql/0001_agent_authority.sql"

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --file "$MIGRATION"
EXECUTION_MIGRATION="${ROOT_DIR}/experiments/rustls-hybrid-tls13/migrations/postgresql/0002_durable_tool_execution.sql"
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --file "$EXECUTION_MIGRATION"
TENANT_RLS_MIGRATION="${ROOT_DIR}/experiments/rustls-hybrid-tls13/migrations/postgresql/0003_tenant_row_level_security.sql"
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --file "$TENANT_RLS_MIGRATION"
PROVIDER_LEDGER_MIGRATION="${ROOT_DIR}/experiments/rustls-hybrid-tls13/migrations/postgresql/0004_provider_attempt_ledger.sql"
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --file "$PROVIDER_LEDGER_MIGRATION"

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

# Exercise RLS as a non-owner role; table owners/superusers bypass RLS unless FORCE is set,
# so this explicitly switches to a least-privilege role.
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
CREATE ROLE aegis_tenant_test NOLOGIN;
GRANT USAGE ON SCHEMA aegis_authority TO aegis_tenant_test;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA aegis_authority TO aegis_tenant_test;
SQL

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --tuples-only --no-align <<'SQL' | grep -qx 1
BEGIN;
SET LOCAL ROLE aegis_tenant_test;
SET LOCAL aegis.tenant_id = 'tenant-a';
SELECT count(*) FROM aegis_authority.agents WHERE agent_id = 'agent-a';
ROLLBACK;
SQL

if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
BEGIN;
SET LOCAL ROLE aegis_tenant_test;
SELECT set_config('aegis.tenant_id', 'tenant-a', true);
INSERT INTO aegis_authority.agents (
 tenant_id, agent_id, display_name, purpose, owner_subject_id,
 agent_type, environment, status, model_policy_id
) VALUES ('tenant-b', 'rls-cross-tenant', 'Must be blocked', 'RLS negative test',
          'human:owner-b', 'test', 'test', 'pending', 'model-policy:test');
COMMIT;
SQL
then
  echo "ERROR: PostgreSQL RLS allowed a cross-tenant insert" >&2
  exit 1
fi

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

# Durable intent: persist an exact semantic digest and scoped idempotency key.
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.tool_execution_intents (
 tenant_id, execution_id, agent_id, grant_id, grant_version,
 principal_type, principal_subject_id, operation_id, idempotency_key,
 request_digest, intent, status, lease_owner, lease_expires_at, fencing_token
) VALUES (
 'tenant-a', '00000000-0000-4000-8000-000000000001', 'agent-a', 'grant-a', 1,
 'human', 'human:operator-a', 'list', 'smoke-idempotency-key-0001',
 decode(repeat('ab', 32), 'hex'), '{"resource":"app:crm"}'::jsonb,
 'leased', 'worker-a', clock_timestamp() + interval '30 seconds', 1
);

INSERT INTO aegis_authority.tool_execution_lease_events (
 event_id, tenant_id, execution_id, fencing_token, lease_owner, event_type
) VALUES (
 '00000000-0000-4000-8000-000000000002',
 'tenant-a', '00000000-0000-4000-8000-000000000001', 1, 'worker-a', 'acquired'
);

-- A stale fencing token must not update the current lease.
DO $$
DECLARE changed integer;
BEGIN
 UPDATE aegis_authority.tool_execution_intents
 SET updated_at = clock_timestamp()
 WHERE tenant_id = 'tenant-a'
   AND execution_id = '00000000-0000-4000-8000-000000000001'
   AND fencing_token = 0;
 GET DIAGNOSTICS changed = ROW_COUNT;
 IF changed <> 0 THEN RAISE EXCEPTION 'stale fencing token unexpectedly updated execution'; END IF;
END;
$$;

-- The idempotency uniqueness scope must reject a duplicate key even with a new execution ID.
DO $$
BEGIN
 BEGIN
  INSERT INTO aegis_authority.tool_execution_intents (
   tenant_id, execution_id, agent_id, grant_id, grant_version,
   principal_type, principal_subject_id, operation_id, idempotency_key,
   request_digest, intent, status
  ) VALUES (
   'tenant-a', '00000000-0000-4000-8000-000000000003', 'agent-a', 'grant-a', 1,
   'human', 'human:operator-a', 'list', 'smoke-idempotency-key-0001',
   decode(repeat('cd', 32), 'hex'), '{"resource":"app:crm"}'::jsonb, 'pending'
  );
  RAISE EXCEPTION 'duplicate idempotency key unexpectedly succeeded';
 EXCEPTION WHEN unique_violation THEN
  NULL;
 END;
END;
$$;

-- Lease event history must remain append-only.
DO $$
BEGIN
 BEGIN
  UPDATE aegis_authority.tool_execution_lease_events
  SET event_type = 'fenced'
  WHERE event_id = '00000000-0000-4000-8000-000000000002';
  RAISE EXCEPTION 'lease event UPDATE unexpectedly succeeded';
 EXCEPTION WHEN raise_exception THEN
  IF SQLERRM <> 'execution lease events are append-only' THEN RAISE; END IF;
 END;
END;
$$;
SQL


# Provider attempt ledger: persist test-mode identity before any external call.
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.tool_provider_attempts (
 tenant_id, execution_id, provider, environment, provider_account_scope,
 api_version, endpoint, provider_idempotency_key, request_digest,
 first_dispatch_at, retry_deadline, provider_reference, status
) VALUES (
 'tenant-a', '00000000-0000-4000-8000-000000000001', 'stripe', 'test',
 'acct_test_scope_a', '2025-10-29.clover', '/v1/payment_intents',
 'aegis-stripe-test-idempotency-0001', decode(repeat('ef', 32), 'hex'),
 clock_timestamp(), clock_timestamp() + interval '23 hours',
 NULL, 'dispatching'
);

INSERT INTO aegis_authority.tool_provider_observations (
 observation_id, tenant_id, execution_id, provider, observation_type,
 provider_reference, provider_request_id, provider_event_id, provider_status,
 evidence_digest
) VALUES (
 '00000000-0000-4000-8000-000000000004',
 'tenant-a', '00000000-0000-4000-8000-000000000001', 'stripe', 'webhook',
 'pi_test123', 'req_test123', 'evt_test123', 'processing',
 decode(repeat('12', 32), 'hex')
);
SQL

# Provider attempt and evidence rows inherit the same fail-closed tenant boundary.
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --tuples-only --no-align <<'SQL' | grep -qx 1
BEGIN;
SET LOCAL ROLE aegis_tenant_test;
SET LOCAL aegis.tenant_id = 'tenant-a';
SELECT count(*) FROM aegis_authority.tool_provider_attempts
 WHERE execution_id = '00000000-0000-4000-8000-000000000001';
ROLLBACK;
SQL

psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --tuples-only --no-align <<'SQL' | grep -qx 0
BEGIN;
SET LOCAL ROLE aegis_tenant_test;
SET LOCAL aegis.tenant_id = 'tenant-b';
SELECT count(*) FROM aegis_authority.tool_provider_attempts
 WHERE execution_id = '00000000-0000-4000-8000-000000000001';
ROLLBACK;
SQL

# A second valid execution isolates provider-key uniqueness from the execution FK.
psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.tool_execution_intents (
 tenant_id, execution_id, agent_id, grant_id, grant_version,
 principal_type, principal_subject_id, operation_id, idempotency_key,
 request_digest, intent, status
) VALUES (
 'tenant-a', '00000000-0000-4000-8000-000000000005', 'agent-a', 'grant-a', 1,
 'human', 'human:operator-a', 'list', 'smoke-idempotency-key-0002',
 decode(repeat('cd', 32), 'hex'), '{"resource":"app:crm"}'::jsonb, 'pending'
);
SQL

# Provider idempotency key uniqueness is scoped to tenant/provider/environment/account.
if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.tool_provider_attempts (
 tenant_id, execution_id, provider, environment, provider_account_scope,
 api_version, endpoint, provider_idempotency_key, request_digest,
 retry_deadline, status
) VALUES (
 'tenant-a', '00000000-0000-4000-8000-000000000005', 'stripe', 'test',
 'acct_test_scope_a', '2025-10-29.clover', '/v1/payment_intents',
 'aegis-stripe-test-idempotency-0001', decode(repeat('34', 32), 'hex'),
 clock_timestamp() + interval '23 hours', 'prepared'
);
SQL
then
  echo "ERROR: duplicate provider idempotency key unexpectedly succeeded" >&2
  exit 1
fi

# A provider webhook event can be recorded only once within its tenant/provider scope.
if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 <<'SQL'
INSERT INTO aegis_authority.tool_provider_observations (
 observation_id, tenant_id, execution_id, provider, observation_type,
 provider_event_id, evidence_digest
) VALUES (
 '00000000-0000-4000-8000-000000000006',
 'tenant-a', '00000000-0000-4000-8000-000000000001', 'stripe', 'webhook',
 'evt_test123', decode(repeat('56', 32), 'hex')
);
SQL
then
  echo "ERROR: duplicate provider event unexpectedly succeeded" >&2
  exit 1
fi

# Provider observations are append-only.
if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --command="
 UPDATE aegis_authority.tool_provider_observations
 SET provider_status = 'succeeded'
 WHERE provider_event_id = 'evt_test123';
"; then
  echo "ERROR: provider observation UPDATE unexpectedly succeeded" >&2
  exit 1
fi

if psql "$DATABASE_URL" --set ON_ERROR_STOP=1 --command="
 DELETE FROM aegis_authority.tool_provider_observations
 WHERE provider_event_id = 'evt_test123';
"; then
  echo "ERROR: provider observation DELETE unexpectedly succeeded" >&2
  exit 1
fi

echo "PostgreSQL migrations 0001-0004, durable execution, tenant isolation, provider idempotency, and append-only evidence smoke checks passed."
