# AEGIS-PQ Protocol Construction Decision Record

**Status:** Draft — architecture decision pending  
**Scope:** API-first end-to-end payload protection across TLS-terminating intermediaries  
**Related:** `docs/protocol/HPKE_CONSTRUCTION_ASSESSMENT.md`, protocol requirements and threat-model documents  
**Decision owner:** AEGIS-PQ maintainers  
**Security status:** Not independently reviewed; not approved for production

## 1. Context

AEGIS-PQ currently provides ML-KEM-768, HKDF-SHA-256 derivation, and AES-256-GCM-SIV as separate opt-in primitives. These primitives are not, by themselves, a secure end-to-end protocol. In particular, an ML-KEM public key does not authenticate its owner, and a KEM shared secret does not define peer identity, transcript binding, key confirmation, replay handling, or response authentication.

The target deployment requirement has been confirmed: protected API payloads must remain confidential after passing through TLS-terminating gateways, reverse proxies, load balancers, or service meshes, so that only the destination application service can decrypt them. TLS 1.3 remains the mandatory transport baseline. Intermediaries may route using explicitly permitted metadata but must not receive protected payload plaintext.

## 2. Constraints that are already decided

1. **Do not replace or disable TLS 1.3.** Application-layer protection supplements TLS.
2. **Do not design a new cryptographic handshake from scratch.** A bespoke handshake would add protocol risk and require substantial formal and independent review.
3. **Do not treat ML-KEM as authentication.** The peer's key ownership and authorization must be established separately.
4. **Do not claim forward secrecy from static-recipient ML-KEM encapsulation.** Later compromise of a static recipient private key can expose previously recorded encapsulations unless the construction provides an appropriate forward-secret mechanism.
5. **Do not equate encryption with authorization.** Destination services must still authenticate callers and authorize each operation.
6. **Do not claim metadata confidentiality.** Routing fields, sizes, timing, and any explicitly exposed headers may remain visible.
7. **Fail closed.** Unknown suite identifiers, unsupported versions, malformed frames, failed authentication, missing replay state, and untrusted key packages must not fall back to weaker protection.
8. **No production implementation before the construction, key trust model, replay model, and independent review gate are satisfied.**
9. **Application-layer payload protection is a confirmed product requirement** for deployments where TLS terminates before the destination application service; endpoint TLS alone does not satisfy that deployment profile.

## 3. Candidate construction paths

| Path | Potential role | Main unresolved risks | Current disposition |
|---|---|---|---|
| Standardized hybrid/PQ TLS between client and destination service | Preferred where deployment can make the client and destination service the TLS endpoints | Endpoint topology, ecosystem support, suite standardization/status, certificate and key lifecycle | Evaluate first; does not by itself solve deployments where intermediaries terminate the endpoint TLS |
| HPKE-based application envelope | Candidate for protecting request/response payloads across TLS-terminating intermediaries | Sender authentication, recipient key-package trust, forward secrecy, response authentication, replay/idempotency, evolving PQ suite draft status | Evaluate as the leading application-envelope candidate; no suite or wire format selected |
| Interactive session protocol built from KEM + KDF + AEAD | Could address session freshness and bidirectional key confirmation if rigorously specified | Highest design and implementation burden; transcript, identity, downgrade, replay, state rollback, concurrency and key confirmation risks | Do not pursue unless standard constructions cannot meet requirements and an external protocol design review approves the proposal |
| TLS/application security without AEGIS-PQ envelope | Appropriate where endpoint TLS is genuinely end-to-end | Does not protect payload from TLS-terminating intermediaries | Valid deployment profile; do not add unnecessary custom cryptography |

## 4. Provisional direction

The next engineering task is a standards and interoperability evaluation, not handshake implementation. Because application-layer payload confidentiality across TLS-terminating intermediaries is required, the HPKE-based application-envelope path is the primary candidate to evaluate. This is a candidate selection for evaluation only, not approval of HPKE, a particular PQ suite, or a production protocol.

- First determine whether the deployment can terminate TLS 1.3 at the actual destination service. If yes, prefer standard transport security and avoid a second protocol layer unless a documented requirement remains.
- Where TLS termination by an intermediary is unavoidable, evaluate an HPKE-based application envelope against the requirements below. Do not assume RFC 9180's classical base/auth modes automatically provide a post-quantum authenticated protocol. The exact PQ KEM/KDF/AEAD suite and its standards status must be pinned and independently assessed.
- Require authenticated, versioned recipient key packages with explicit service identity, key identifier, validity/rotation rules, and a defined trust bootstrap. HPKE base mode alone does not authenticate the sender.
- Define how the destination authenticates and authorizes the caller, and how the caller authenticates the response. Encryption to a service key is not a substitute for caller identity.
- Explicitly decide whether forward secrecy is required. If required, reject static-recipient envelope designs that cannot meet it; do not imply that a static KEM key provides it.
- Specify replay prevention and idempotency separately from AEAD integrity. Define durable replay state, expiry, concurrency behavior, and restart/rollback handling.
- Keep protocol metadata minimal and documented. Assess compatibility with WAF inspection, rate limiting, tracing, logging, and incident response before adoption.

## 5. Mandatory acceptance criteria before implementation

A selected construction must have written answers and review evidence for all of the following:

1. **Endpoint and trust model:** client, intermediary, destination service, key directory, identity provider, and trust roots.
2. **Construction and standards status:** exact RFC or draft revision, suite identifiers, algorithm parameters, implementation dependencies, and downgrade policy.
3. **Authentication:** client-to-service authentication, service identity binding, response authentication, key ownership and rotation.
4. **Forward secrecy:** required or not required; compromise analysis for ephemeral and static keys.
5. **Transcript/context binding:** protocol version, roles, identities, key IDs, request/response direction, algorithm suite, and application context.
6. **Key schedule:** directional and purpose-separated keys, confirmation behavior, rekey/expiry policy, and secret lifetime.
7. **Framing:** canonical encoding, maximum sizes, content-type/context binding, versioning, malformed-input behavior.
8. **Replay/idempotency:** nonce or sequence semantics, durable state, duplicate handling, concurrency, restart and rollback behavior.
9. **Operational compatibility:** visible metadata, WAF, gateways, observability, rate limits, retries, and error handling.
10. **Independent review:** protocol construction and threat model reviewed by qualified external cryptographic/protocol reviewers before production use.

## 6. Required negative and interoperability tests

At minimum, the eventual implementation plan must cover:

- wrong, expired, revoked, substituted, or wrong-service recipient key package;
- unsupported version/suite, downgrade attempt, unknown critical field, and non-canonical encoding;
- altered encapsulation, ciphertext, associated data, context, direction, identity, or key identifier;
- cross-service, cross-environment, cross-session, and cross-protocol substitution;
- replayed request, duplicate request under concurrency, stale response, and replay-state loss/rollback;
- client authentication failure and forged or misbound service response;
- key rotation during in-flight requests and old-key retirement;
- oversized, truncated, malformed, and resource-exhaustion inputs;
- independent implementation interoperability using published vectors and pinned test fixtures.

Passing these tests is necessary but not sufficient for security approval.

## 7. Explicit non-decisions

This record does **not** select a final HPKE PQ suite, define a wire format, define an identity/key-directory protocol, establish a forward-secrecy guarantee, or authorize cryptographic implementation. Those decisions remain blocked on standards review, deployment requirements, and independent protocol review.

## 8. Exit criteria for this milestone

This decision-record milestone is complete when maintainers document the actual deployment topology and requirements, compare the viable standards-based constructions against the acceptance criteria, select one construction with explicit trade-offs, and obtain independent review of that choice. Until then, continue primitive-level testing and documentation only; do not expose a production protocol API.
