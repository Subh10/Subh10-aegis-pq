# PR #38 — TLS 1.3 hybrid harness acceptance criteria

**Status:** Maintainer checklist for an isolated experiment. This is not production approval, cryptographic review, or merge authorization.

**Scope:** The experimental Rustls TLS 1.3 `X25519MLKEM768` harness and its test-only application-security model. The harness is outside the root Cargo workspace and is not a production protocol implementation.

## 1. Transport experiment

| Gate | Current disposition | Acceptance evidence / remaining work |
|---|---|---|
| TLS 1.3 only; no custom handshake or manual KEM/KDF/AEAD composition | PASS within harness scope | Pinned Rustls/AWS-LC experiment uses TLS 1.3 and the named hybrid group. Preserve isolation from production dependencies. |
| Hybrid group actually negotiated | PASS within recorded lab scope | Rustls-to-Rustls through an opaque local TCP proxy and OpenSSL 3.5.9 client-to-Rustls server tests recorded hybrid negotiation. Re-run on the current code head before final PR acceptance. |
| Opaque intermediary does not terminate TLS | PASS within local proxy scope | The local TCP proxy forwards the TLS stream. This is not evidence that the owner's production gateway supports pass-through. |
| Certificate chain and endpoint identity validation | PARTIAL | Wrong-SAN and expired-server-certificate negative tests exist. Production trust-root provisioning, identity-to-principal mapping, revocation, live rotation and emergency disablement remain OPEN. |
| mTLS validation | PARTIAL | Negative untrusted/expired client identity and trust-set replacement/overlap/removal snapshots exist. Live CA lifecycle, revocation protocol, reload and distributed propagation remain OPEN. |
| Downgrade resistance | PASS within tested cases | The recorded downgrade tests passed. Expand only against a defined supported-client/server matrix; do not infer broad TLS conformance. |
| Session resumption | PASS within tested case | A resumption test passed. Define production ticket-key protection, rotation and cluster behavior separately. |
| 0-RTT | PASS as a restrictive experiment policy | Early data remains disabled. Do not enable it for consequential or state-changing operations based only on idempotency. |
| Wire-share inspection | LIMITED PASS | Parser checks captured public share lengths/shape only. It cannot validate ML-KEM polynomial/ciphertext semantics, internal shared-secret composition, or internal all-zero shared-secret checks. |
| Independent TLS implementation interoperability | PARTIAL | OpenSSL client and Rustls server test exists. A second independently maintained hybrid-capable server/client stack and broader supported-version matrix remain OPEN. |
| Production gateway compatibility | OPEN | Owner must confirm actual topology and run against the representative gateway. A TLS-terminating L7 intermediary is a different plaintext trust boundary, not opaque pass-through. |

## 2. Application-security model

| Gate | Current disposition | Acceptance evidence / remaining work |
|---|---|---|
| Server-side, deny-by-default authorization model | TEST MODEL ONLY | Current code demonstrates policy checks in an in-memory harness. Define production principal mapping, policy source, approval and audit semantics. |
| Request binding and duplicate-key conflict behavior | TEST MODEL ONLY | In-memory tests cover same-key/same-digest reuse, altered-digest conflict and concurrent duplicates within one process. |
| Durable idempotency | OPEN | No database schema, unique constraint, transaction/isolation rationale, durable outbox, cross-process coordination or retention/tombstone implementation. |
| Crash recovery and stale-worker fencing | OPEN | No durable lease, fencing generation, recovery worker or multi-process crash-injection evidence. |
| Downstream side-effect reconciliation | OPEN | No provider-specific capability contract, stable provider key mapping, status lookup or operational reconciliation process. Never blindly retry an ambiguous consequential operation. |
| Response binding | TEST MODEL ONLY | The verifier performs semantic comparisons in memory. It does not cryptographically authenticate the service identity or result digest and does not provide durable replay tracking. |
| Detached/asynchronous response authentication | OPEN | No signed response format, canonical serialization, signing-key distribution/custody, verifier policy, rotation or independent interoperability test is selected or implemented. |
| Reauthorization before result disclosure/action | TEST MODEL ONLY | Harness checks are not a production authorization boundary. Implement and test against the actual policy store and persistence path. |
| Independent security review | OPEN / REQUIRED | Independent cryptographic and protocol review must examine the final design and implementation before production use or security approval. |

## 3. Current evidence snapshot

The previously recorded successful harness run `48609113949` covered the then-current code and reported:
- application-security suite: 14 passed;
- downgrade suite: 2 passed;
- expired-server-certificate test: 1 passed;
- mTLS suite: 8 passed;
- session-resumption test: 1 passed;
- Rustls/OpenSSL hybrid TLS integration tests passed.

That run predates the latest documentation-only commit `0a0c3eb977ee43a0b62f66cbd77580a3066bf45b`. It is historical evidence for the tested code, not a CI result for the latest PR head. Re-run the workflow on the current head before recording current-head CI acceptance.

The design document's Section 10 defines the required durable idempotency invariants, allowed state transitions, provider capability classes, crash/failure-injection matrix, and production evidence. Those are acceptance requirements, not completed implementation.

## 4. Exit criteria

PR #38 may be considered accepted as an **experimental harness** only after:
1. Current-head CI is green and its exact run is recorded.
2. The transport tests and limitations above are accurately described and reproducible.
3. The experimental harness remains isolated from the production dependency graph.
4. No test-only application model is represented as durable idempotency, cryptographic response authentication, production PKI, or production authorization.
5. The PR's scope and conclusions receive maintainer review.

Production use requires separate completion of the OPEN application-security and operational gates, confirmation of the real deployment topology, and independent cryptographic/protocol review. Passing this experimental checklist does not grant production approval.

**Disposition:** Keep PR #38 draft-only. No merge authorization is granted by this checklist.

## Owner reference-architecture decision (2026-12-11)

**Owner decision: PASS — reference architecture selected.** The owner agrees that opaque TLS pass-through is the AEGIS-PQ reference architecture: the client and destination service terminate one TLS 1.3 session, while intermediaries route the encrypted connection without TLS termination or access to application plaintext.

**Production deployment compatibility: OPEN.** The actual gateway/ingress path and client TLS stacks have not been identified or tested. This criterion passes only after an integration test through the real deployment path proves that TLS terminates at the destination and the intermediary cannot access protected application plaintext. A TLS-terminating L7 gateway plus backend re-encryption is not equivalent and requires a separate architecture/trust-boundary decision.

This owner decision does not close service identity/certificate lifecycle, detached-response authentication, durable idempotency/provider reconciliation, or independent cryptographic/protocol review. It does not authorize production implementation, PR merge, or production security claims.

## HAProxy TCP pass-through candidate gate (2026-12-11)

**Candidate:** HAProxy Layer 4 `mode tcp`, single destination. Configuration/test plan: [`haproxy/README.md`](haproxy/README.md).

| Criterion | Status | Required evidence |
|---|---|---|
| Reference architecture owner decision | PASS | Owner agreed to opaque TLS pass-through as the reference architecture. |
| Candidate gateway selected for first lab experiment | PASS | HAProxy TCP mode proposed as the first candidate; this is not production vendor selection. |
| Minimal TCP-only configuration documented | PASS | Configuration template has no frontend TLS certificate/key, no `ssl` termination, no HTTP mode, and no backend TLS re-encryption. |
| Exact HAProxy version/image digest pinned | PARTIAL — CI resolves digest | Workflow pulls the haproxy:3.2-alpine version line, records its immutable repository digest, and runs the container by digest. Preserve the run log; a source-pinned digest is not yet committed. |
| Rustls client → HAProxy → destination TLS server integration | PENDING CI | A dedicated test mode now routes the Rustls client only through HAProxy to the Rustls destination and asserts the negotiated group at both endpoints. Mark PASS only after the new workflow run succeeds. |
| TLS 1.3 and X25519MLKEM768 asserted at both endpoints | OPEN | Programmatic negotiated-group evidence; fail closed on mismatch. |
| Destination certificate and service-name validation | OPEN | Positive and negative identity tests through the gateway. |
| Byte-stream/handshake pass-through evidence | OPEN | Captures on both sides plus endpoint logs; explain any transport-level segmentation differences. |
| Negative gateway/backend tests | OPEN | Invalid destination identity, unavailable backend, unsupported required group, and termination-misconfiguration cases. |
| Production suitability and operational design | OPEN | Deployment platform, HA/failover, service discovery, limits, health checks, logging, ownership and threat review. |

**Current status: NOT RUN.** A configuration template is not test evidence. No HAProxy runtime or integration workflow has been executed by this documentation change. Independent cryptographic/protocol review remains mandatory; this candidate gate does not authorize production deployment or PR merge.
