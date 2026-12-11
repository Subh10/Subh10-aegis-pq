# Runtime Verifier-Profile Lifecycle and Rotation Contract

Status: experimental Rust/PostgreSQL reference implementation.

## Purpose

Define controlled runtime transitions for durable verifier profiles after monotonic version allocation and registration. This contract does not approve a production PKI, TLS gateway, or external dispatch deployment.

## Trusted operator boundary

- Lifecycle operations require a non-deserializable `VerifiedProfileLifecycleContext` created only by trusted in-crate server authentication and authorization code.
- The context binds tenant, actor, correlation ID, and an explicit set of permitted actions.
- The repository rejects an action not present in that verified permission set before opening a database transaction.
- Tenant and actor transaction-local PostgreSQL settings are context carriers, not credentials. The application database credential must not be exposed to request/model/worker-controlled SQL callers.
- Production identity proofing, role mapping, approval policy, separation of duties, DB role provisioning, and operator session controls remain deployment integration requirements.

## Allowed state transitions

| Current state | Activate | Disable | Revoke |
|---|---|---|---|
| pending | active | denied | revoked |
| active | denied | disabled | revoked |
| disabled | denied | denied | revoked |
| revoked | denied | denied | denied |

Every update requires the caller's expected `row_version`. A mismatch is a stale command and has no effect. The database lifecycle trigger independently enforces one-way transitions, exactly-one row-version increments, immutable verifier configuration, and advancing `updated_at`.

## Rotation and overlap

1. Register a new immutable profile version in `pending` using the monotonic reservation repository.
2. Activate it with an explicit `rotation_from` reference to the expected row version of the currently active version.
3. The repository locks both versions in ascending version order, validates that the replacement is pending and the old version is active at the expected row version, then activates the replacement and appends a `profile_rotated` audit event in one transaction.
4. Both versions remain active during the explicitly managed overlap. This is intentional; activation does not silently disable the old version.
5. Disable or revoke the old version in a separate authorized command after the operator has established that dependent acceptors/connections have safely moved.
6. Revoking an exact profile version causes dispatch checks bound to that version to fail closed; a newer version is never inherited by an old connection.

There is no implicit "latest profile" selection, automatic overlap expiry, automatic fallback, or silent reactivation.

## Concurrency and audit

- Lifecycle changes lock the exact tenant/profile rows and use optimistic row-version checks.
- Rotation locks both versions in stable ascending order to reduce deadlock risk.
- Dispatch already takes a shared lock on the exact verifier-profile row. A conflicting disable/revoke therefore linearizes against dispatch: whichever obtains the database lock first determines whether the dispatch authorization check can proceed.
- Lifecycle state change and append-only audit event are committed in the same transaction.
- Audit events include tenant, actor, correlation ID, reason code, target version, and explicit old/new rotation version metadata.
- Audit mutation is blocked by the existing database trigger.
- A successful lifecycle database transition is not proof that every in-memory acceptor has refreshed; production acceptor construction and profile-version pinning must be wired to the authoritative registry before deployment.

## Test acceptance

The PostgreSQL integration test exercises:
- pending-to-active activation;
- explicit v1-to-v2 overlap with both versions active;
- action permission denial;
- stale row-version rejection;
- explicit old-version disablement;
- emergency revocation;
- audit event count and transactionally persisted lifecycle events.

Existing concurrent revocation/dispatch tests remain part of CI. A dedicated lifecycle-vs-dispatch race test and production authorization integration are still required before enabling consequential dispatch.

## Explicit non-goals and limitations

- No provider/network dispatch is performed.
- No CA, certificate issuance, renewal, OCSP/CRL, trust-root distribution, or production gateway is implemented here.
- No claim of FIPS validation, defence certification, classified readiness, procurement eligibility, or independent security assurance is made.
- This is an experimental reference implementation; production rollout remains blocked on independent review, deployment-specific PKI/trust operations, least-privilege database role provisioning, and end-to-end tests with the actual server acceptor configuration.
