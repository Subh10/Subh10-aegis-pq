# Database and transaction architecture comparison for durable idempotency

**Status:** Maintainer recommendation for owner/deployment mapping. This is an architecture comparison, not a database selection, migration, implementation, benchmark, or production approval.

**Related:** DURABLE_IDEMPOTENCY_REFERENCE_PROFILE.md; APP_LAYER_SECURITY_DESIGN.md Sections 9–11.

## 1. Recommendation

Use **PostgreSQL as the preferred reference implementation candidate** for the first durable idempotency prototype, provided the target deployment can operate it reliably. Keep the design portable enough for MySQL/InnoDB if an existing supported production estate makes that the lower-risk operational choice.

Do not use SQLite as the authoritative multi-worker production store for consequential operations unless the deployment is deliberately constrained to a single-host/single-writer architecture and its locking, backup, and recovery limits are explicitly accepted. SQLite remains useful for unit tests and local development, not as evidence of distributed concurrency safety.

**No database is selected by this document.** The owner must identify the actual hosting environment, operations capability, existing data platform, durability requirements, and failover topology before committing to a vendor.

## 2. Decision criteria

The authoritative store must provide:

1. Enforced unique constraints under concurrent writers for the full scoped idempotency key.
2. ACID transaction boundaries covering idempotency reservation, business intent, and outbox insertion.
3. Conditional updates/compare-and-swap for state version and fencing generation.
4. Row-level concurrency control suitable for multiple independent workers.
5. Explicit durability and acknowledged-commit semantics, including understood failover behavior.
6. A supported backup/restore and point-in-time recovery strategy.
7. Operational observability for lock contention, replication lag, failed transactions, storage pressure, and recovery.
8. A documented and tested isolation-level strategy; correctness must not depend on application-process mutexes.

## 3. Candidate comparison

| Candidate | Strengths for this workload | Risks / conditions | Disposition |
|---|---|---|---|
| PostgreSQL | Mature ACID transactions, unique constraints, row locking, conditional updates, SKIP LOCKED worker-claim patterns, transactional outbox in ordinary tables, strong constraint/index features | Must choose isolation and retry behavior carefully; failover/replication durability depends on deployment configuration; operational ownership still required | **Preferred prototype candidate**, conditional on deployment fit |
| MySQL with InnoDB | Mature transactions, unique constraints, row-level locking, conditional updates, broad managed-service availability; viable transactional outbox | Must verify exact isolation/locking behavior, engine/table configuration, replication/failover acknowledgement and duplicate-key handling; avoid assumptions based on non-InnoDB tables | **Strong alternative**, especially if already operated by the target environment |
| SQLite | Simple embedded setup, transactional semantics useful for local tests and single-process development | Single-writer characteristics and file/host coupling make it a poor default for independent multi-host workers and high-availability failover; WAL does not turn it into a distributed database | **Local/test use only by default**; production exception requires explicit single-host constraints and review |

This comparison is qualitative. It is not a benchmark or claim that one database is inherently secure. The selected version, configuration, storage, replication mode, and operational practices determine the actual guarantees.

## 4. Reference transaction model

The following is the logical contract; exact SQL and isolation settings must be validated against the selected engine/version.

### 4.1 Reserve and persist intent

Within one short database transaction:

1. Authenticate and authorize using trusted server-side principal and tenant context.
2. Compute the versioned canonical request digest.
3. Insert the idempotency row under the unique key (tenant_id, principal_id, operation_id, idempotency_key).
4. On uniqueness conflict, load the existing row and compare the stored canonicalization version, operation version, and request digest. Same digest observes existing state; different digest returns conflict.
5. Persist the business intent and approval evidence references.
6. Insert one outbox event linked to the operation.
7. Commit.

Do not make provider/network calls while holding this transaction open. Do not use a read-then-insert sequence without a unique constraint; the database constraint is the concurrency arbiter.

### 4.2 Claim outbox work

Workers claim eligible outbox rows using a short transaction and a database-enforced claim/lease update. A claim increments a monotonically increasing generation. The worker carries that generation on every subsequent state write.

A PostgreSQL implementation may evaluate SELECT FOR UPDATE SKIP LOCKED or a conditional UPDATE RETURNING claim pattern. A MySQL/InnoDB implementation must use an equivalent engine/version-supported locking or conditional-update pattern and test it under the configured isolation level. Do not copy SQL between engines without verifying semantics.

### 4.3 Dispatch and reconcile

1. Persist a stable provider idempotency key before dispatch.
2. Call the provider outside the local database transaction.
3. Persist provider reference and authoritative outcome using a conditional update that matches the current generation/state version.
4. If submission may have happened but no authoritative outcome is available, persist UNKNOWN; do not treat lease expiry as proof of non-execution.
5. Reconciliation obtains a new generation and queries provider status or reuses the same provider key only under documented provider deduplication semantics.
6. A stale worker's later response cannot overwrite the newer generation's state.

The local outbox provides durable at-least-once dispatch. It does not alone guarantee exactly-once external effects.

## 5. Required schema-level constraints

At minimum, the selected schema should enforce:

- Unique scoped idempotency identity: (tenant_id, principal_id, operation_id, idempotency_key).
- Non-null request digest, canonicalization profile/version, operation version, state and state version.
- Monotonically increasing fencing generation or an equivalent non-reusable ownership version.
- Unique outbox event identity and a foreign-key/link to the durable operation intent.
- Constraints restricting state values and preventing invalid terminal-state mutation where practical.
- Provider idempotency key uniqueness within the documented provider/account/operation scope.
- Tombstone retention that prevents unsafe reuse after sensitive result payload deletion.

Application checks supplement database constraints; they do not replace them.

## 6. Isolation, retry and failover requirements

- Start with the selected engine's documented transaction isolation and locking behavior; explicitly document why it prevents duplicate reservation and lost updates.
- Unique-key conflicts are expected concurrency outcomes and must be handled deterministically.
- Serialization failures, deadlocks, and transient connection errors may require retrying the local transaction with bounded backoff. Such a retry must not repeat an external side effect.
- Never infer that an acknowledged commit survived failover without checking the configured synchronous/asynchronous replication and durability contract.
- Define what happens when a failover loses an acknowledged write, when replicas lag, and when two workers race across a failover boundary.
- Test restore/recovery so that idempotency records, business intent and outbox events cannot become inconsistent.
- Use fencing generations whose authority is stored in the same authoritative consistency domain as operation state. A process-local counter or lease cache is insufficient.

## 7. Minimum prototype and acceptance tests

After a database and version are selected, implement a disposable integration environment and prove:

1. Many concurrent connections reserve one scoped key: exactly one durable operation and one outbox intent.
2. Same key/different digest conflicts; same key/same digest returns or observes the existing operation.
3. Transaction rollback leaves no partial intent or dispatchable outbox row.
4. Multiple worker processes claim distinct events without lost or duplicate ownership.
5. A stale fencing generation cannot update state after a newer generation claims it.
6. Process termination at every transaction/dispatch boundary recovers according to the reference profile.
7. Provider acceptance followed by response loss enters UNKNOWN and never triggers an unsafe second side effect.
8. Database restart/failover and restore preserve uniqueness, state and outbox consistency under the documented durability model.
9. Deadlocks, serialization conflicts and connection loss do not cause external calls to be repeated.
10. Retention/tombstone cleanup cannot reopen an idempotency key during the defined replay-risk window.

Use separate processes and independent database connections. In-memory locks, mocks, and single-process tests do not satisfy these criteria.

## 8. Owner/deployment inputs required before selection

- Existing production database(s), versions, hosting model and operational owner.
- Whether AEGIS-PQ must integrate with an existing application database or can own a separate transactional store.
- Required availability, RPO/RTO, acknowledged-commit durability and failover topology.
- Expected write concurrency, throughput, payload/result size and retention volume.
- Backup, point-in-time recovery, encryption, access control, audit and data-residency constraints.
- Queue/outbox dispatch runtime and worker deployment model.
- Per-operation downstream provider and idempotency/status lookup contract.

## 9. Exit status

**Recommendation:** PostgreSQL is the first prototype candidate; MySQL/InnoDB is an acceptable alternative when it matches the actual operated environment; SQLite is for local/test use by default.

**Status: DATABASE NOT SELECTED.** Selection requires owner confirmation against the actual deployment and operational constraints. Implementation acceptance requires engine/version-specific schema, multi-connection/multi-process failure tests, failover/recovery evidence, provider reconciliation tests, and independent application-security review.