# Authenticated Dispatch Authority-Denial Acceptance Matrix

Status: implementation and execution pending. This document defines the next database-dispatch acceptance milestone after the real-handshake certificate, issuer, verifier-profile, and lease-expiry denials.

## Objective

Prove that a previously authenticated hybrid-mTLS workload cannot cross the durable `leased -> dispatching` boundary when its current application authority is revoked, expired, mismatched, or outside its grant. Authentication is necessary but never sufficient: the database dispatch gate must re-evaluate current tenant-scoped agent, invocation-binding, grant, resource, operation, and lease state at the authorization linearization point.

All tests are experimental lab acceptance. They must stop before provider transport or external side effects.

## Required fixture

Each case starts with a fresh tenant-scoped PostgreSQL fixture and a real rustls TLS 1.3 handshake using the required hybrid key-exchange profile and mandatory client authentication. The authenticated peer leaf must come from the completed server-side connection. The fixture must contain an active verifier profile, issuer, workload, certificate, service agent, invocation binding, least-privilege grant, pending execution intent, and live lease.

Use the production repository/lifecycle APIs where available. Any direct SQL mutation must be confined to disposable test fixtures, use transaction-local `aegis.tenant_id`, and be clearly labelled as test setup—not as a supported production lifecycle operation.

## Negative acceptance cases

| ID | Mutation or mismatch after authentication | Required denial |
|---|---|---|
| AUTHZ-01 | Revoke the exact invocation binding used by the authenticated service subject | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-02 | Disable or revoke the exact grant referenced by the intent | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-03 | Expire the grant validity window before dispatch | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-04 | Expire or disable the registered agent after intent creation | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-05 | Disable the registered workload identity while its previously authenticated connection remains open | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-06 | Change/revoke the invocation binding version after the intent was created | Stale binding/version is denied; intent remains `leased` |
| AUTHZ-07 | Intent operation is not in the grant's allowed operation set | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-08 | Intent resource is outside the grant's exact resource scope | Dispatch gate returns denial; intent remains `leased` |
| AUTHZ-09 | Intent tenant differs from the authenticated connection's tenant | Dispatch gate returns denial without cross-tenant reads or writes |
| AUTHZ-10 | Grant, binding, agent, or workload belongs to another tenant | Dispatch gate returns denial; no cross-tenant record is exposed |
| AUTHZ-11 | Lease owner or monotonic fencing token differs from the current durable lease | Dispatch gate returns denial; intent remains in its current non-dispatching state |
| AUTHZ-12 | Lease expires between worker claim and dispatch authorization | Dispatch gate returns denial; intent remains `leased` unless the separately specified recovery transition has already committed |

For every denied case, assert the exact execution ID, persisted status, tenant boundary, and absence of provider transport invocation. Do not accept a generic error caused by a broken fixture as proof of the intended denial.

## Positive controls

1. An active, exact invocation binding plus active least-privilege grant authorizes the registered operation and resource under a current lease.
2. The same grant denies a different operation and a different resource.
3. Revocation of one binding or grant does not accidentally revoke or authorize a separate tenant's independent binding or grant.

Only the first positive control may produce one durable `leased -> dispatching` transition. No positive control sends a provider request.

## Concurrency and linearization requirements

- Race binding revocation against dispatch authorization.
- Race grant revocation against dispatch authorization.
- Race agent/workload disablement against dispatch authorization.
- Verify the documented row-lock order and transaction isolation make each outcome serializable at the authorization boundary: either dispatch commits before revocation, or revocation commits first and dispatch is denied. There must be no outcome in which revocation commits first but stale authority is accepted.
- Record both transaction outcomes, execution state, and exact commit SHA.
- Never claim that a database fencing token alone fences an already-running worker at an external provider. Provider-side idempotency/reconciliation remains a separate prerequisite.

## Evidence required

- Exact head SHA and exact-head CI run IDs.
- Test output for each case showing the intended denial reason/layer.
- Persisted execution status after each denial.
- Positive-control transition evidence.
- Concurrency race evidence with both transaction outcomes.
- Proof the tests invoke no provider transport or external network side effect.
- Clear distinction between experimental PostgreSQL/lab evidence and production assurance.

## Non-claims

This matrix is a specification, not implementation or passing test evidence. Even after these tests pass, they do not establish production PKI, external-provider fencing, revocation freshness outside the tested database transaction, independent cryptographic review, FIPS validation, defence certification, or production readiness.
