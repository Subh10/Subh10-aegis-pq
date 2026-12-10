# Application-layer security design gates

**Status:** Proposed design guidance for review; not an implemented protocol or production approval.

This document records the application-layer controls that must sit above the experimental TLS 1.3 X25519MLKEM768 transport. TLS protects a live channel; it does not by itself define business authorization, durable replay handling, idempotency, or the meaning of an application response.

## 1. Security boundary and assumptions

- Treat TLS 1.3 with the selected hybrid group and mutually authenticated peers as transport protection only.
- Derive the caller identity from a validated certificate or another explicitly reviewed workload-identity mechanism. Never trust a caller-supplied identity, tenant, role, or authorization scope.
- Bind the authenticated transport identity to a server-side principal and policy record. Define certificate-to-principal mapping, allowed issuers, name/SAN constraints, revocation/expiry behavior, rotation overlap, and emergency disablement before deployment.
- Authorize every operation at the application boundary. A successful TLS or mTLS handshake is not permission to perform a business action.
- Keep the real gateway/deployment topology unresolved until it is confirmed. If any intermediary terminates TLS, document that it can access plaintext and establish a separate authenticated, authorized hop; do not describe that as end-to-end TLS.

## 2. Request authorization

Every state-changing request must be checked against a server-side policy using at least:

- authenticated principal and tenant/workspace from trusted server context;
- operation/action and target resource;
- requested amount or impact where relevant;
- resource ownership and current state;
- policy version and any required approval state;
- request expiry and idempotency state.

Use deny-by-default authorization. Check authorization on every request, including retries and resumed TLS connections. Do not treat a prior successful handshake, session ticket, client-provided role, or possession of an idempotency key as authorization.

For high-impact actions, separate the requester from the approver and persist the approval decision, approver identity, policy version, scope, and expiry. Enforce limits server-side immediately before committing the action to prevent time-of-check/time-of-use gaps.

## 3. Replay protection and idempotency

For each mutating operation, require a client-generated idempotency key with sufficient entropy and a bounded request lifetime. The server must:

1. Scope the key to the authenticated principal/tenant and operation (and, where appropriate, the target resource).
2. Compute and store a canonical request digest alongside the key. Canonicalization must be versioned and unambiguous.
3. Atomically reserve the key before executing the side effect.
4. Return the original recorded outcome for a retry with the same key and same digest.
5. Reject reuse of the same key with a different digest.
6. Persist a durable state machine (for example: pending, committed, failed-retryable, failed-final) with bounded retention and defined recovery behavior.
7. Coordinate the idempotency record and external side effect using a transactional outbox, provider idempotency support, or reconciliation process. A database row alone cannot guarantee exactly-once behavior across an external payment/API boundary.

Where freshness matters, include a server-validated expiry and reject stale requests. A nonce without durable duplicate tracking does not prevent replay across processes or restarts. Define clock-skew tolerance and key-retention periods explicitly.

## 4. Response authentication and request binding

TLS authenticates and protects responses on the live connection, but applications may need stronger binding when responses are queued, stored, forwarded, or consumed by another service.

Every response to a consequential request should be bound to:
- request ID and idempotency key;
- authenticated caller/principal and tenant;
- operation and target resource;
- canonical request digest;
- outcome/status and canonical result digest;
- server/service identity;
- response creation time and schema/version.

The consumer must verify that the response corresponds to the outstanding request and expected service identity, and must reject mismatched, stale, or duplicate terminal outcomes. Persist the binding with the audit record.

Do not invent a bespoke signature or MAC scheme. If responses must be independently verifiable outside the TLS channel, specify a standard, reviewed signing format, key custody/rotation, algorithm identifiers, canonical serialization, and verification policy in a separate design and obtain cryptographic review before implementation.

## 5. Audit and sensitive-data handling

Record security-relevant decisions: authenticated principal, policy version, operation/resource identifiers, approval evidence, idempotency state transitions, response binding, and reason codes. Use tamper-evident access controls and retention policies appropriate to the deployment.

Never log private keys, session secrets, bearer credentials, full sensitive payloads, or unredacted certificate private material. Protect logs and idempotency records as sensitive application data. Define tenant isolation, access controls, retention, deletion, and incident response.

## 6. Required negative tests

Before a production decision, add tests that prove:
- unauthenticated and unknown principals are denied;
- a valid mTLS identity without the required permission is denied;
- tenant A cannot access tenant B resources;
- expired and malformed requests are rejected;
- duplicate requests with the same key/digest produce one side effect and a stable result;
- the same key with a different digest is rejected;
- concurrent duplicate submissions cannot both commit;
- process restart/retry recovers pending operations safely;
- downstream timeout/ambiguous outcome is reconciled without duplicate side effects;
- stale, mismatched, wrong-principal, wrong-operation, or wrong-request responses are rejected;
- approval requirements and limits cannot be bypassed by retries or resumed sessions.

## 7. 0-RTT policy

TLS 1.3 early data is replayable by design. Keep 0-RTT disabled for all state-changing, authenticated, privacy-sensitive, or otherwise consequential operations. Do not enable it merely because application idempotency exists. Any future 0-RTT use must be restricted to explicitly classified replay-safe reads, with a separate threat review and deployment-specific replay controls.

## 8. Acceptance gates

This design is not complete until the actual topology and trust boundaries are confirmed, principal mapping and authorization policy are specified, idempotency durability/recovery is designed for each side-effect boundary, response-binding requirements are agreed, negative tests pass, and independent security review findings are resolved. This document does not claim implementation, formal verification, or production readiness.
