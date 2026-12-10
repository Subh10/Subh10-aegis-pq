# PostgreSQL agent-authority migration (experimental)

`0001_agent_authority.sql` is the first PostgreSQL reference schema for the persistent agent registry milestone. It is an executable DDL artifact, but it has **not** been applied to a database and is not connected to an application service.

## Baseline

- Minimum syntax target: PostgreSQL 14+.
- Schema namespace: `aegis_authority`.
- Transactional DDL: the migration is wrapped in `BEGIN` / `COMMIT`.
- Timestamps use `timestamptz`; defaults use database `clock_timestamp()`.
- Opaque identifiers are supplied by the application; this migration does not require an extension.
- Budget limits are integer minor units paired with a three-letter currency code. The application must validate currency codes against its supported-currency registry.
- `resource_scope` and `constraints` are JSONB objects only. The service must validate them against versioned schemas and evaluate them with typed policy code; they must never be converted into SQL or treated as authorization by themselves.

## Tables

- `agents`: tenant-scoped identity, lifecycle, environment and optimistic row version.
- `agent_invocation_bindings`: explicit permission for an authenticated principal to invoke an agent in an environment.
- `tool_grants`: exact tool, operation, schema, side-effect, resource-scope and validity grant.
- `agent_audit_events`: correlated allow/deny and administrative audit events.

Composite tenant-aware foreign keys are used for every agent-owned record. The schema deliberately does not accept tenant or actor identity from model output.

## Deployment requirements before use

1. Apply through a versioned migration runner in a disposable PostgreSQL 14+ test database first; inspect the actual server version and migration plan.
2. Create a dedicated schema/table owner and a separate runtime role. Do not run the service as the owner. Grant only the minimum required SELECT/INSERT/UPDATE privileges per table; do not grant runtime UPDATE/DELETE/TRUNCATE on audit events.
3. Restrict migration credentials to deployment automation. Protect backups, logs, and database administration paths.
4. Add application-level immutable grant versioning and lifecycle transition checks. The current DDL does not by itself enforce every state-machine rule in the design contract.
5. Define the authorization/revocation linearization point and implement it with database transactions/locking at the actual tool-dispatch boundary.
6. Add a migration rollback/forward-fix policy, retention policy, backup/restore tests, and tested failover configuration.
7. Run the shared behavioral suite with multiple independent connections/processes, including concurrent registration, revocation races, restart persistence, audit atomicity and database failure.
8. Implement and run a separate MySQL/InnoDB migration and the same behavioral suite before claiming MySQL support.

## Explicit limitations

This migration does not implement authentication middleware, agent credential issuance, caller-to-agent policy evaluation, tool execution, rate limiting, approval verification, durable idempotency/outbox, tamper-evident external audit retention, or production secrets management. The append-only trigger blocks ordinary row UPDATE/DELETE, but database owners/superusers can alter triggers or privileges; external audit protection and administrative separation remain deployment responsibilities.

No production readiness, security certification, defence accreditation, or dual-database support is implied.
