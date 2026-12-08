# AEGIS-PQ API communication profile: design decisions

**Status:** design-stage requirements and decision record. This document does not define a cryptographic protocol, handshake, wire format, or production deployment profile.

## 1. Intended first use case

The first target is request/response communication between API clients and API services, including service-to-service and agent-to-service calls. The initial profile should prioritize:

- Clear server and, where required, client identity.
- Confidentiality and integrity in transit.
- Explicit authorization at the application layer.
- Replay-safe handling of consequential requests.
- Bounded parsing, predictable errors, and operational observability without secret leakage.
- Interoperability with existing HTTP API infrastructure.

Asynchronous messaging, group communication, offline delivery, anonymity, and traffic-analysis resistance are out of scope for this first profile.

## 2. Architecture principle: do not replace TLS

The default transport security layer for network API traffic remains a maintained, standards-based TLS 1.3 deployment with certificate validation and appropriate server identity checks. Client authentication should use an established mechanism selected by the application (for example OAuth 2.0 access tokens or mutual TLS), not an identity claim inferred from successful decryption.

The current AEGIS-PQ ML-KEM → HKDF → AES-256-GCM-SIV primitives are not a replacement for TLS. They do not currently provide an authenticated handshake, certificate validation, peer identity, downgrade protection, forward secrecy guarantees, or a complete key schedule.

Before any application-layer envelope is implemented, the project must establish a concrete requirement that TLS does not satisfy—for example, confidentiality across an untrusted intermediary that terminates transport TLS. If no such requirement exists, prefer TLS 1.3 and do not add a custom cryptographic envelope.

## 3. Security goals and trust boundaries

The application threat model must identify which components can read or modify plaintext:

- API client process.
- Client-side proxy, gateway, or service mesh.
- Network and load balancer.
- API gateway / reverse proxy.
- Application service.
- Downstream services, queues, logs, tracing, and storage.

For every boundary, specify whether it is trusted, partially trusted, or untrusted. An application-layer envelope is useful only when its sender/recipient keys and plaintext boundaries are defined consistently with this trust model.

The design must distinguish:
- Transport peer authentication from end-user or workload authorization.
- Encryption to a public key from authentication of that key's owner.
- Message integrity from request freshness and replay prevention.
- A successful AEAD open from authorization to perform an application action.

## 4. Request and response semantics

If an application-layer envelope is justified, its future specification must define:

- Whether requests, responses, or both are encrypted.
- How request and response keys are separated by direction and purpose.
- How the method, authority, path, content type, API version, and selected headers are bound as authenticated context.
- How a response is cryptographically bound to its originating request and session.
- Which metadata remains visible to intermediaries.
- How streaming, pagination, retries, and large bodies are handled.
- Whether each request uses a fresh encapsulation or a defined session key schedule.

No HTTP canonicalization rule or header encoding is selected here. Ambiguous or lossy canonicalization must not be improvised in implementation.

## 5. Replay, retries, and consequential actions

AEAD authentication alone does not stop a valid request from being replayed. A future API profile must define:

- A session or key epoch identifier.
- A unique request identifier and/or monotonic sequence mechanism.
- A bounded freshness window and receiver-side replay state.
- Persistence, concurrency, failover, and restart semantics for replay state.
- Retry behavior and how legitimate retries are distinguished from replay attacks.
- Idempotency semantics for payments, provisioning, administrative actions, and other side effects.

Replay and authorization checks must complete before application side effects. A cryptographically valid duplicate must not execute a consequential action twice. Idempotency keys are application semantics; they must be authenticated and scoped to the correct principal and operation.

## 6. Key establishment and identity

Before choosing a key schedule, decide:

- Which party owns or provisions the recipient ML-KEM public key.
- How that public key is authenticated, rotated, expired, and revoked.
- Whether client identity is required and how it is authenticated.
- Whether server identity is bound to a DNS name, service identity, certificate, workload identity, or another established trust anchor.
- Whether the threat model requires forward secrecy and post-compromise recovery.
- How keys are scoped to tenant, principal, API, environment, direction, and purpose.

ML-KEM encapsulation does not authenticate either peer. A public key fetched from an unauthenticated or substitutable directory is not a trustworthy identity binding.

## 7. Operational and API safety requirements

Any future implementation must specify:

- Strict maximum request, response, header, AAD, and ciphertext sizes.
- Canonical versioned framing independent of Rust struct layout.
- Fail-closed behavior for unknown versions, suites, malformed lengths, and authentication failures.
- Rate limits and resource controls before expensive cryptographic work.
- Secret-safe logging, tracing, metrics, crash reporting, and error handling.
- Key rotation, revocation, expiry, and emergency disablement.
- Compatibility and migration behavior when clients and servers have different capabilities.

No secrets, derived keys, private keys, or plaintext may be written to logs or telemetry.

## 8. Required decision gates

Do not implement an API-specific protocol until the project has:

1. A concrete deployment diagram and explicit plaintext trust boundaries.
2. A written explanation of why TLS 1.3 alone is insufficient for the intended use case.
3. A selected client/server authentication and authorization model.
4. An authenticated ML-KEM public-key distribution and rotation model.
5. A reviewed transcript, context-binding, directional key schedule, and key-confirmation design, if a custom envelope is still justified.
6. A canonical message format and strict parser/resource limits.
7. Replay, retry, and idempotency behavior tested under concurrency, restart, and failover.
8. Independent cryptographic and protocol review before production use.
9. Interoperability tests between independently implemented clients and servers.

## 9. Open decisions

The following remain unresolved and must not be guessed in code:

- Is application-layer encryption required, or is hybrid post-quantum TLS sufficient?
- Which intermediaries are outside the trust boundary?
- Is client authentication required, and which established identity system provides it?
- Is the API synchronous request/response only, or does it require streaming?
- How are KEM public keys authenticated and rotated?
- What are the replay-store consistency and availability requirements?
- What latency, payload-size, and throughput budgets apply?
- Which API frameworks and language implementations must interoperate?

## 10. Current project boundary

The existing feature-gated ML-KEM-768, HKDF-SHA-256, and AES-256-GCM-SIV code remains a set of experimental primitives. It is not a secure API protocol and should not be exposed as one. CI, selected test vectors, and interoperability checks do not establish FIPS validation, certification, side-channel resistance, independent audit, or production readiness.

**Recommended next step:** obtain answers to the deployment-boundary and TLS-sufficiency questions before designing a handshake or wire format. If TLS already meets the requirement, stop at the primitive/library level rather than creating a new protocol.
