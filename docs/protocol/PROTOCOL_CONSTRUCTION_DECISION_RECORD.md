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


## 9. Maintainer decision: forward secrecy is mandatory (2026-12-10)

The maintainer has answered the forward-secrecy requirement **YES**.

**Requirement:** Previously recorded protected API sessions must remain confidential if the destination service's long-term private key is compromised later, assuming the negotiated algorithms, ephemeral randomness, endpoint implementations, and credential handling remain secure.

### Preferred construction for evaluation

The preferred standards-based construction to evaluate is **end-to-end TLS 1.3 using X25519MLKEM768 hybrid key agreement from [RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)** (IETF Standards Track Proposed Standard, August 2026). This combines ML-KEM-768 with ephemeral X25519 ECDHE. TLS 1.3 authenticates the handshake transcript; the server identity is authenticated through certificate validation, and client identity requires mutual TLS or a separately specified authenticated application identity.

This is a **direction for evaluation, not final production approval**. No AEGIS-PQ implementation, interoperability result, security review, or deployment capability is implied by this decision. Verify that selected TLS libraries implement RFC 10024 correctly and expose the intended group.

### Deployment condition — non-negotiable

End-to-end means the TLS session's actual peers are the client and destination application service. If a gateway terminates that session and opens another TLS connection to the backend, it can see the plaintext and the required confidentiality property is lost. Therefore, the preferred profile requires an opaque pass-through/tunnel through intermediaries (such as L4 pass-through or a supported CONNECT-style tunnel) with TLS terminating only at the destination.

If an L7 intermediary must decrypt or modify the request, this TLS construction alone does not satisfy the product requirement. In that case, pause implementation and evaluate a standardized, independently reviewed interactive application-layer session protocol that provides forward secrecy. Do not improvise a custom handshake. Ordinary gateway-to-backend re-encryption is not equivalent to client-to-destination end-to-end encryption.

### Authentication, replay, and downgrade policy

1. Authenticate the destination service with TLS 1.3 certificate and identity validation.
2. Require mutual TLS if client identity is to be authenticated at the TLS layer; otherwise specify the application credential and its binding to the protected request.
3. Bind the negotiated hybrid key exchange to the TLS 1.3 authenticated transcript; fail closed on invalid certificates, handshake errors, or unsupported required groups.
4. The AEGIS-PQ strict profile must not silently fall back to classical-only key exchange. Any future compatibility profile must be explicit, separately configured, and visibly distinguishable.
5. Generate fresh ephemeral key material with a cryptographically secure RNG per handshake and follow the TLS implementation's secret-erasure guarantees.
6. Treat TLS 1.3 0-RTT early data as replayable. Disable it for non-idempotent or sensitive API operations unless separately protected by a reviewed anti-replay/idempotency design.
7. Continue to enforce application authorization, request idempotency, and response/request association; transport encryption does not replace these controls.

### Updated candidate disposition

- **Preferred:** end-to-end TLS 1.3 + RFC 10024 X25519MLKEM768, when intermediaries can pass the protected session through opaquely.
- **Not acceptable as final design:** static-recipient HPKE envelope, because it does not meet the mandatory forward-secrecy requirement against later recipient private-key compromise.
- **Fallback architecture question:** if L7 termination is unavoidable, perform a new standards-based construction assessment for a forward-secret interactive application session and obtain independent review. No custom protocol is authorized.
- **Existing PR #37 HPKE work:** retain as isolated interoperability research only; it is not evidence of forward secrecy or production suitability.

### Acceptance gates before implementation

- Verify RFC 10024 group support in chosen TLS stacks and confirm actual negotiation at both endpoints.
- Demonstrate end-to-end TLS termination at the destination across the real gateway topology; prove intermediaries cannot access inner plaintext.
- Test certificate validation, optional client authentication, transcript/handshake failure, required-group enforcement and downgrade attempts.
- Review session resumption, ticket-key lifecycle, 0-RTT policy, ephemeral randomness and secret erasure.
- Test compatibility, key/certificate rotation, operational failure modes and resource limits.
- Obtain independent cryptographic/protocol review before production implementation or security claims.

This decision updates the earlier open question in Sections 4 and 7: forward secrecy is no longer undecided. The exact production profile and deployment feasibility remain subject to the acceptance gates above.


## 10. Rust TLS stack feasibility finding (2026-12-10)

**Feasibility status: a credible Rust implementation candidate exists; AEGIS-PQ integration is not yet demonstrated.**

The current AEGIS-PQ workspace does not depend on Rustls or another TLS implementation. Rustls 0.23.48 (released 2026-12-03) exposes `X25519MLKEM768` through the `aws-lc-rs` provider, and its release notes state that this provider prefers the hybrid group by default regardless of the `prefer-post-quantum` feature. The `ring` provider does not supply this hybrid group. Custom crypto-provider configuration can alter the supported groups and their preference order, so defaults must not be treated as an enforceable security policy.

RFC 10024 assigns the group code point `0x11EC`. Rustls source documentation still links to the earlier hybrid TLS draft; therefore the library capability is a promising starting point, not proof of exact RFC 10024 wire conformance. A pinned interoperability test against a second implementation is required.

### Chosen next engineering gate (no production code authorized)

1. Build an isolated client/server integration harness using a pinned Rustls 0.23.48+ `aws-lc-rs` provider and a committed Cargo.lock.
2. Explicitly configure the required hybrid group and fail closed if the negotiated group is not `X25519MLKEM768`; record the negotiated group programmatically.
3. Verify final RFC 10024 code point/encoding (`0x11EC`) using packet or handshake evidence and a second independent implementation.
4. Test server certificate validation, optional mutual TLS, handshake failures, unsupported groups and downgrade attempts.
5. Evaluate session resumption and ticket-key lifecycle; disable TLS 1.3 0-RTT for sensitive/non-idempotent requests unless separately protected against replay.
6. Test the actual gateway path to prove that the TLS session remains opaque and terminates at the destination service.

No AEGIS-PQ integration harness has yet been added or executed. The Rustls documentation establishes a library capability, not project support, interoperability, forward-secrecy validation, or production readiness. Do not add Rustls to the core workspace until the consuming deployment's TLS ownership and gateway topology are known.

References: [RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html); [Rustls 0.23.48 release notes](https://github.com/rustls/rustls/releases); [Rustls aws-lc-rs key-exchange API](https://docs.rs/rustls/0.23.48/rustls/crypto/aws_lc_rs/kx_group/index.html); [Rustls CryptoProvider API](https://docs.rs/rustls/0.23.48/rustls/crypto/struct.CryptoProvider.html).


## 11. Deployment-topology decision and reference test profile (2026-12-10)

**Decision:** Use opaque gateway pass-through as the preferred AEGIS-PQ reference deployment and first TLS integration-test topology. The gateway routes the TLS connection without terminating it; the destination service is the TLS endpoint and holds the endpoint private key. The intended security property is that the intermediary cannot read or modify the protected application plaintext.

**Important scope boundary:** The actual target deployment topology has not yet been confirmed by the project owner. This is an engineering default for the lab/reference architecture, not a claim that every deployment can use pass-through or that a real gateway has been tested. Document TLS-terminating L7 gateways as a separate compatibility case. If termination is required, the gateway becomes a plaintext trust boundary; do not describe gateway-to-backend re-encryption as end-to-end confidentiality. Reassess the architecture and obtain independent review before selecting a different construction.

**Next test sequence:** (1) create an isolated pinned Rustls client/server harness using the `aws-lc-rs` provider; (2) explicitly require and programmatically assert X25519MLKEM768; (3) verify RFC 10024 wire interoperability against a second implementation; (4) place a non-terminating TCP/L4 forwarding hop between the endpoints and demonstrate that the TLS session remains end-to-end; (5) separately document that an L7 TLS-terminating proxy is outside this pass-through security profile. This lab test will not establish compatibility with the owner's still-unconfirmed production topology.
