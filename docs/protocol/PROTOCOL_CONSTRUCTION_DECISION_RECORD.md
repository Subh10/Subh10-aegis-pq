# AEGIS-PQ Protocol Construction Decision Record

**Status:** Draft — reference architecture selected; production profile and deployment gates remain open  
**Scope:** API-first end-to-end protection using opaque TLS pass-through as the selected reference topology; TLS-terminating deployments require a separate architecture decision  
**Related:** `docs/protocol/HPKE_CONSTRUCTION_ASSESSMENT.md`, protocol requirements and threat-model documents  
**Decision owner:** AEGIS-PQ maintainers  
**Security status:** Not independently reviewed; not approved for production

## 1. Context

AEGIS-PQ currently provides ML-KEM-768, HKDF-SHA-256 derivation, and AES-256-GCM-SIV as separate opt-in primitives. These primitives are not, by themselves, a secure end-to-end protocol. In particular, an ML-KEM public key does not authenticate its owner, and a KEM shared secret does not define peer identity, transcript binding, key confirmation, replay handling, or response authentication.

The owner-selected reference topology is opaque end-to-end TLS pass-through: the client and destination application service are the TLS endpoints, and intermediaries route the encrypted connection without terminating that session or receiving its application plaintext. TLS 1.3 remains mandatory. A deployment that terminates TLS at an L7 gateway is a distinct trust model; ordinary backend re-encryption does not preserve client-to-destination confidentiality. If the actual deployment requires L7 termination, pause this reference profile and perform a separate standards-based architecture assessment rather than assuming this TLS design satisfies that requirement.

## 2. Constraints that are already decided

1. **Do not replace or disable TLS 1.3.** Application-layer protection supplements TLS.
2. **Do not design a new cryptographic handshake from scratch.** A bespoke handshake would add protocol risk and require substantial formal and independent review.
3. **Do not treat ML-KEM as authentication.** The peer's key ownership and authorization must be established separately.
4. **Do not claim forward secrecy from static-recipient ML-KEM encapsulation.** Later compromise of a static recipient private key can expose previously recorded encapsulations unless the construction provides an appropriate forward-secret mechanism.
5. **Do not equate encryption with authorization.** Destination services must still authenticate callers and authorize each operation.
6. **Do not claim metadata confidentiality.** Routing fields, sizes, timing, and any explicitly exposed headers may remain visible.
7. **Fail closed.** Unknown suite identifiers, unsupported versions, malformed frames, failed authentication, missing replay state, and untrusted key packages must not fall back to weaker protection.
8. **No production implementation before the construction, key trust model, replay model, and independent review gate are satisfied.**
9. **TLS-terminating deployments are a separate trust model.** If a gateway terminates TLS before the destination application service, that gateway can access plaintext; the selected opaque pass-through TLS reference profile does not satisfy client-to-destination confidentiality in that topology. Any such deployment requires a separate, standards-based application-layer protection assessment and independent review before implementation.

## 3. Candidate construction paths

The dispositions below reflect the maintainer's current reference-architecture decision and supersede the preliminary HPKE-first recommendation in earlier assessment text.

| Path | Potential role | Main unresolved risks | Current disposition |
|---|---|---|---|
| End-to-end TLS 1.3 with RFC 10024 X25519MLKEM768 | Reference architecture when the client and destination service are the TLS endpoints and intermediaries pass traffic opaquely | Actual production gateway compatibility, TLS stack conformance, certificate/signature lifecycle, independent review | **Preferred reference profile and first integration-test target.** Not production-approved. |
| HPKE-based application envelope | Possible separate profile only if TLS termination at an intermediary is unavoidable and end-to-end TLS cannot meet deployment needs | Forward secrecy, authenticated key packages, client/service authentication, response authentication, replay/idempotency, evolving PQ suite status | **Research only; static-recipient HPKE is not an acceptable final construction.** Reassess only through a new standards-based design and independent review. |
| Bespoke interactive session protocol | Theoretical fallback if mature standards cannot meet a demonstrated requirement | Highest design and implementation burden; transcript, identity, downgrade, replay, state rollback, concurrency and key confirmation risks | **Not authorized.** Do not implement without external protocol design review. |
| TLS-terminating L7 intermediary with backend re-encryption | A distinct deployment trust model | Intermediary can read/modify plaintext; backend TLS does not restore client-to-destination confidentiality | **Not equivalent to the reference profile.** Requires an explicit trust-boundary decision and a separately reviewed construction if end-to-end payload confidentiality remains mandatory. |

## 4. Current engineering direction

The maintainer has selected **opaque TLS pass-through as the reference architecture and first integration-test target**. This is a reference/lab decision, not confirmation that the actual production gateway supports it. The actual production topology remains an explicit owner/deployment verification gate.

- Keep TLS 1.3 end-to-end between the client and destination application service, using the RFC 10024 X25519MLKEM768 profile where the selected TLS implementations support and correctly negotiate it.
- Intermediaries in this profile route the encrypted connection without terminating TLS or receiving protected application plaintext. A local TCP proxy test demonstrates pass-through mechanics only; a real production gateway integration test remains open.
- Do not treat an L7 TLS-terminating gateway plus backend re-encryption as equivalent. Such a gateway is inside the plaintext trust boundary and does not satisfy client-to-destination confidentiality.
- Keep HPKE work isolated research only. Static-recipient HPKE does not satisfy mandatory forward secrecy. Reopen application-layer envelope research only if the actual deployment makes pass-through infeasible and a new construction can meet forward secrecy and authentication requirements under independent review.
- Retain the service identity, client authentication, response authentication, authorization, replay/idempotency, and certificate/key lifecycle requirements in Sections 12–13. Do not conflate transport confidentiality with these controls.
- No protocol implementation, production dependency, or production security claim is authorized by this reference-architecture decision.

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


## 12. Authenticated service identity and key distribution decision (2026-12-10)

### 12.1 Reference TLS profile: do not invent a separate static service KEM key

For the preferred reference profile—TLS 1.3 with RFC 10024 X25519MLKEM768 negotiated end-to-end—the service's authenticated identity is established by normal TLS 1.3 certificate-path and endpoint-name validation, and the hybrid key agreement is bound to the authenticated TLS handshake transcript. The ML-KEM component is used as part of the ephemeral TLS key exchange; it is not a standalone long-lived service public key that clients fetch from an unauthenticated directory.

Accordingly:

- The destination service certificate and its validated chain are the trust anchor for the TLS server identity. Verify the expected DNS/service identity (SAN or the applicable workload-identity profile), issuer constraints, validity period, key usage, algorithm policy, and revocation/disablement policy.
- A client must not accept a service key merely because it was returned by the service, a gateway, DNS, a cache, or an untrusted directory. Discovery may locate a certificate or endpoint; it does not establish trust.
- If client identity is required at the TLS layer, require mTLS and validate the client certificate to a configured trust root and expected client identity. Otherwise, specify a separate workload credential and bind it to the exact request at the application layer. Never infer client identity from ML-KEM encapsulation.
- Keep certificate issuance, trust-root custody, renewal, overlap, retirement, revocation, emergency disablement, clock policy, and propagation across replicas as explicit operational controls. The current ephemeral self-signed harness does not implement these controls.
- RFC 10024 hybrid key agreement does not by itself make the certificate signature post-quantum. The required server/client authentication signature profile (classical, PQ, or hybrid), supported certificate ecosystem, and migration policy remain an explicit cryptographic policy decision; do not advertise post-quantum authentication from hybrid key agreement alone.

### 12.2 Future application-envelope key packages: mandatory authenticated package contract

If a deployment cannot use end-to-end TLS and a future independently reviewed application-envelope construction is selected, its recipient-key package must be authenticated independently of HPKE/KEM encapsulation. No production envelope or key-directory protocol is selected here. Before implementation, the package contract must include:

- A canonical, versioned representation with protocol/profile identifier, environment, service identity and audience, key identifier, public-key bytes, KEM/suite identifier, key purpose, not-before and expiry, issuance time, issuer/key identifier, and monotonic key epoch or equivalent anti-rollback value.
- A signature over the complete canonical package using a standard, reviewed signature container and an explicitly approved signature profile. The signature must bind the service identity, audience, environment, algorithm identifiers, key bytes, key purpose, validity, and epoch. Do not create a bespoke signature/MAC construction.
- A trust bootstrap that pins or securely provisions the package-signing trust roots independently of the package being verified. Validate the complete signer chain, intended service identity, permitted algorithms, validity, key usage, and revocation/disablement state.
- Freshness and anti-rollback: reject expired, not-yet-valid, wrong-audience, wrong-environment, wrong-purpose, lower-epoch, duplicate-key-ID-with-different-material, and unknown-critical-field packages. Define trusted-clock and maximum-cache-age behavior.
- Rotation: publish new and old keys during a bounded overlap; clients must pin the package version/key ID used for each request; stop issuing to retired keys after the cutover; retain decryption capability only for the documented in-flight/retention window; provide an emergency disable path with defined propagation and fail-closed behavior.
- Directory integrity and availability are not trust substitutes. A compromised directory may deny service or replay old data; signature verification, freshness, epoch checks, and explicit revocation/disablement must prevent it from substituting an attacker key or rolling clients back silently.
- Test substitution, wrong service/audience/environment, altered package fields, forged signature, untrusted issuer, expired/not-yet-valid package, stale cache, rollback, duplicate key ID, overlap, retirement, emergency disablement, and unavailable trust/revocation state.

The package-signature algorithm, encoding/container, trust-root governance, key-directory protocol, and PQ/hybrid signature migration profile are intentionally not guessed here. They require standards/status review and independent cryptographic review before a package format is frozen.

## 13. Response authentication and request/response binding decision (2026-12-10)

### 13.1 Live synchronous TLS response

For the reference profile where a response is returned on the same authenticated TLS 1.3 connection, TLS record protection and the validated server certificate authenticate the live channel and protect response integrity in transit. The application must still bind the response to the outstanding request using server-controlled request state. At minimum, validate the request/correlation ID, authenticated principal and tenant, operation, resource, idempotency key, canonical request digest, response status, and result digest; do not accept caller-supplied identity fields as authority.

A semantic match alone is not cryptographic response authentication. The current `ResponseVerifier` in the experiment is a test-only semantic model: it has no signature/MAC, canonical wire encoding, cryptographic service-key binding, or durable replay state. It must not be used as production middleware or represented as a production-grade verifier.

### 13.2 Responses that leave the live TLS channel

If a response is stored, queued, forwarded through another trust domain, or verified later by a party that does not rely on the original live TLS session, TLS channel authentication is insufficient. The response must carry an independently verifiable authentication object using a standard, reviewed signature container/profile (for example, a reviewed COSE or JOSE profile selected after ecosystem analysis). Do not invent a bespoke response MAC or signature format.

Before selecting that profile, specify and review:

- Exact canonical serialization and content type; protected algorithm and key identifier fields; protocol/schema version; strict algorithm allowlist; rejection of unknown critical fields and non-canonical encodings.
- A signed payload binding the service identity, intended audience/consumer, environment, request ID, idempotency key, authenticated principal/tenant, operation, resource, canonical request digest, terminal outcome, canonical result digest or protected result reference, issue time, expiry, and response schema version.
- A signature key whose public key is bound to the expected service identity through the same independently provisioned trust model described in Section 12; key purpose separation, custody, rotation, overlap, retirement, compromise response, and revocation/disablement.
- Verification of signature, service identity, audience, environment, request correspondence, request/result digest, allowed terminal status, freshness, and replay/duplicate-terminal-outcome state. A valid signature from the wrong service or for the wrong request must fail.
- Durable consumer-side replay/terminal-outcome state where duplicate processing matters. A timestamp or nonce without persistent/shared state does not prevent replay across restart or replicas.
- Negative tests for altered payload/result, wrong signer/key ID, wrong service/audience/environment, wrong request/principal/tenant/operation/resource, stale/future response, unsupported algorithm/version, malformed/non-canonical encoding, revoked/retired key, duplicate terminal outcome, and key rotation during in-flight work.

The exact signature algorithm and container are not selected by this record. In particular, do not assume that RFC 10024 hybrid key agreement supplies post-quantum signatures. The signature profile must be selected from mature, interoperable standards and reviewed for the actual client ecosystem before implementation.

### 13.3 Authorization, idempotency, and response authentication remain separate

A valid TLS channel or response signature proves properties about the channel or signer; it does not authorize the requested business operation, prove that a side effect occurred exactly once, or make a replay-safe result. Re-check authorization on retries; persist the idempotency state and result under the scoped key; reconcile ambiguous external outcomes; and return only the outcome associated with that authenticated request. No universal exactly-once guarantee is claimed.

## 14. Decisions closed versus implementation gates still open

**Closed as design constraints:**
1. TLS 1.3 remains mandatory.
2. Forward secrecy is mandatory; static-recipient HPKE is not an acceptable final construction.
3. Preferred reference topology is opaque pass-through with TLS terminating at the destination; the actual production topology remains unconfirmed.
4. The reference TLS service identity is authenticated by validated certificate identity and TLS transcript authentication; mTLS is required when client identity is to be established at the TLS layer.
5. ML-KEM is not an identity/authentication mechanism.
6. Same-channel synchronous responses rely on TLS channel authentication plus strict application request binding.
7. Any response independently consumed outside that live channel requires a standard, reviewed signature profile and cryptographic service-key binding.
8. Any future application-envelope recipient key package must be signed/authenticated, fresh, audience-bound, versioned, rotatable, and rollback-resistant.

**Still open; must not be papered over:**
- Owner confirmation of the actual gateway/L7 termination topology and client ecosystem.
- Required PQ/hybrid signature profile for certificate and out-of-channel response authentication.
- Production CA/workload identity, trust-root provisioning, revocation, renewal, rotation, and emergency disablement operations.
- Exact signed key-package and response container/profile, algorithm identifiers, canonicalization, and trust governance if an envelope or detached response signature is needed.
- Durable idempotency database/transaction model and downstream provider reconciliation.
- Independent cryptographic/protocol review and remediation.

These are implementation and deployment gates, not reasons to invent cryptographic mechanisms in this documentation change. No production protocol, service-key directory, key package, response signer, or cryptographic verifier is implemented or approved by this record.



## 15. Provider-neutral workload identity and certificate lifecycle requirements (2026-12-11)

**Provider status: OPEN / NOT SELECTED.** No deployment owner confirmation has been supplied that the target environment uses SPIFFE/SPIRE, a cloud private CA, an internal PKI, or another workload-identity provider. This section records requirements only; it does not select a vendor, trust root, certificate profile, or production identity architecture.

### 15.1 Service identity and trust configuration

Before production implementation, the deployment owner must document:

- The authoritative workload identity namespace and exact service identity format for each client and destination service.
- How a workload identity is bound to a private key and certificate, and how that binding is protected against export, substitution, or unauthorized issuance.
- The configured trust anchors and intermediate issuers, how they are provisioned to clients, and how trust configuration changes are authenticated and audited.
- The required certificate name constraints and service-identity matching rules (for example, exact DNS SAN or a specifically defined URI SAN); do not rely on Common Name fallback or caller-supplied identity strings.
- The mapping from a validated certificate identity to tenant, workload, and application principal, including authorization policy ownership. A valid certificate authenticates an identity; it does not itself authorize business operations.
- Environment and audience separation so development, staging, and production identities and credentials cannot be substituted across environments.

### 15.2 Issuance, renewal, rotation, and expiry

The selected provider and consuming TLS stacks must have documented and tested behavior for:

- Authenticated workload enrollment and issuance, including proof that the requester is entitled to the requested service identity.
- Private-key generation, storage, access control, backup policy (if any), and destruction; prefer non-exportable or hardware-backed custody where supported by the deployment.
- Certificate lifetime, renewal thresholds, retry behavior, clock-skew tolerance, and trusted time source.
- Planned rotation with an explicit old/new trust overlap window, in-flight connection behavior, and a deterministic retirement point for the old credential.
- Failure behavior when renewal fails or a certificate expires; fail closed for new authenticated connections rather than silently accepting an expired identity.
- Audit records for issuance, renewal, rotation, trust changes, and administrative actions without logging private key material or protected payloads.

### 15.3 Revocation and emergency disablement

The deployment owner must select and test an explicit revocation/disablement model appropriate to the TLS stacks and operating environment. The design must state whether it relies on CRL, OCSP, short-lived certificates with bounded expiry, provider-native workload revocation, or a documented combination. Do not assume that deleting a certificate from an issuance system immediately invalidates copies already trusted by running services.

Required evidence includes:

- Maximum revocation/disablement propagation time to every client and service replica.
- Behavior during unavailable or stale revocation information, including whether the system fails closed and under what bounded availability exception, if any.
- Emergency removal of a compromised identity or trust anchor, including distribution, acknowledgement, audit, and rollback protection.
- Tests proving that a disabled or retired identity is rejected after the documented propagation bound, while unaffected identities continue to work.
- Procedures for suspected private-key compromise, issuer compromise, and recovery/re-issuance.

### 15.4 mTLS and application-principal binding

If client identity is established at the TLS layer, require mTLS and validate the client certificate against the configured trust and identity policy. The application must derive the authenticated principal from the verified TLS peer identity or a separately reviewed credential binding; it must not trust identity, tenant, or role fields supplied only in the request body or untrusted headers. Document how identity is propagated across any trusted internal boundary and prevent spoofing of forwarded identity metadata.

If mTLS is not used, the alternative application credential and its binding to the protected request remain an explicit design decision requiring separate review. Do not treat server-authenticated TLS alone as proof of client identity.

### 15.5 Acceptance tests and evidence

Before production approval, provide reproducible tests and operational evidence for:

1. Valid chain and expected service identity accepted; wrong SAN/URI identity, wrong issuer, unknown root, expired certificate, and malformed chain rejected.
2. Client certificate authentication and certificate-to-principal mapping, including wrong tenant/service and unauthorized identity rejection.
3. Trust-root and leaf-certificate rotation with overlap, retirement, and in-flight connection behavior.
4. Revocation/disablement propagation across all replicas within the declared bound; stale or unavailable revocation state follows the documented policy.
5. Emergency identity disablement and compromised-issuer response, including audit and recovery.
6. Renewal failure, clock skew, expiry, provider outage, and restart behavior.
7. No cross-environment identity substitution and no trust of spoofed forwarded identity headers.

These tests must run against the selected provider and representative deployment topology; local trust-store snapshot tests alone do not establish live revocation or distributed propagation.

### 15.6 Exit gate

This gate remains **OPEN** until the deployment owner identifies the target workload-identity/PKI provider or explicitly chooses a managed/manual alternative, supplies the trust and lifecycle configuration, and provides evidence from the real deployment path. Provider-neutral requirements do not authorize production code. Independent cryptographic/protocol review remains mandatory, and PRs #35–#38 remain draft-only.


## 16. Response authentication: live-channel and detached-response profiles (2026-12-11)

### 16.1 Two distinct consumption cases

**A. Synchronous response on the original TLS connection.** When the client receives the response on the same authenticated TLS 1.3 connection that carried the request, TLS record authentication protects the response in transit and binds it to that live channel. The application must still verify semantic correspondence to the outstanding request: authenticated service identity, request/trace identifier, tenant and principal, operation/resource, request digest, response status, and expected response schema. This is channel protection plus application request binding; it is not a portable, independently verifiable signature over the response.

**B. Detached, asynchronous, stored, forwarded, or later-verified response.** If a response is consumed outside the original live TLS channel, TLS record authentication no longer accompanies the response. The response must carry an independently verifiable digital signature under a reviewed standard container/profile. A plain response digest, a server-name string, a bearer token, or a MAC whose key is shared with the verifier is not a substitute for public-key-verifiable response authentication.

### 16.2 Candidate standard containers — no selection yet

The standards evaluation should compare at least:

- **COSE_Sign1** with deterministic/canonical CBOR encoding and a tightly profiled protected-header and payload schema; and
- **JWS** using a precisely specified serialization and detached/unencoded-payload policy where required by the use case.

Neither option is selected by this record. Selection must be based on the actual client/server language and library ecosystem, detached-payload support, canonicalization and parser behavior, key-discovery model, interoperability, operational key custody, and the required classical-to-post-quantum signature migration path. Do not create a proprietary signature envelope or invent an algorithm identifier. Do not assume that a hybrid KEM group provides post-quantum signature authentication.

### 16.3 Minimum signed semantics

The eventual profile must define a versioned, unambiguous payload schema and cryptographically cover all security-relevant fields, including at minimum:

- profile/type and schema version;
- signing service identity (issuer) and intended audience;
- issued-at and expiry/freshness information;
- unique response identifier;
- original request identifier and request digest;
- tenant and authenticated principal (or an explicitly defined privacy-preserving binding);
- operation and resource;
- terminal response status and result/body digest;
- content type and any schema or encoding identifier needed to interpret the result.

The profile must define exact byte-level signing input and serialization rules. It must prevent cross-service, cross-audience, cross-tenant, cross-operation, cross-environment, and cross-protocol substitution. Sensitive fields should not be duplicated into the signed object without a privacy/data-minimization review.

### 16.4 Verification and key-management requirements

The verifier must:

- use a configured algorithm allowlist and reject the none algorithm, unknown algorithms, unsupported critical parameters, malformed encodings, ambiguous duplicate fields, and algorithm/key-type confusion;
- validate the signing key's authenticated association with the expected service identity, audience, environment, and validity period; an untrusted key ID or key URL is only a lookup hint, never a trust anchor;
- verify the signature over the exact canonical/profile-defined bytes before accepting any claims;
- enforce audience, issuer, request binding, tenant/principal, operation/resource, status, expiry, and bounded clock skew;
- apply durable replay/duplicate policy to the response identifier and request binding where the application requires one;
- keep signature verification separate from authorization and from durable side-effect/idempotency handling.

The signing-key lifecycle must define authenticated key publication/distribution, activation, overlap, rotation, retirement, compromise response, revocation/disablement propagation, and historical verification policy. Long-lived stored responses require an explicit policy for verifying signatures after key rotation or expiry; do not silently accept retired or compromised keys merely to preserve historical verifiability.

### 16.5 Signature algorithm and PQ migration gate

The signature algorithm and profile remain **OPEN**. The design must separately assess current interoperable classical signature options and a standards-based post-quantum signature migration path, including exact standard status, library support, key/signature sizes, performance, hardware/provider support, certificate/key distribution, and mixed-version negotiation. Do not claim post-quantum authentication until the selected signature scheme and complete identity/key-distribution path provide it and have been independently reviewed.

### 16.6 Required negative and interoperability tests

Before production approval, test at least:

1. Valid signature and matching service/audience/request accepted.
2. Modified payload, signature, protected header, request digest, result digest, status, or identity rejected.
3. Wrong issuer, audience, tenant, principal, operation, resource, environment, key ID, key type, or algorithm rejected.
4. Unknown/critical header, duplicate/ambiguous field, malformed or non-canonical encoding, unsupported profile version, and algorithm-confusion attempts rejected.
5. Expired/not-yet-valid signature, excessive clock skew, replayed response ID, stale request binding, and duplicate delivery follow explicit policy.
6. Key rotation overlap, retirement, compromised-key disablement, stale key metadata, and historical verification follow the documented lifecycle policy.
7. Independent implementation interoperability using committed test vectors and exact serialization fixtures.

### 16.7 Exit gate

The response-authentication profile, container, schema, signature algorithm, key-discovery model, and historical verification policy remain **OPEN / NOT SELECTED**. This section authorizes design evaluation only, not production implementation. The current in-memory response verifier remains a test-only semantic correspondence model and does not implement cryptographic response authentication. Independent cryptographic/protocol review remains mandatory.


## 17. Durable idempotency and crash recovery acceptance gate (2026-12-11)

The detailed storage and failure-recovery contract is recorded in PR #38 at `experiments/rustls-hybrid-tls13/APP_LAYER_SECURITY_DESIGN.md`, Sections 9–10. This is a cross-reference and acceptance requirement, not authorization to implement production middleware.

The required design invariants are: unique tenant/principal/operation/key scope; immutable versioned request-digest binding; atomic local transaction for business intent, idempotency record, and outbox event; lease ownership protected by fencing generations; no blind retry after an ambiguous downstream submission; immutable terminal outcomes; authorization rechecked before action or result disclosure; and retention/tombstones that prevent unsafe key reuse.

Each downstream provider must be classified by its actual idempotency and status-lookup guarantees. If the provider cannot prove whether an ambiguous operation committed and offers no safe same-key deduplication, automatic retry is prohibited; reconcile manually or redesign the integration. The system must not claim universal exactly-once effects across arbitrary external systems.

Required production evidence includes database uniqueness and transaction semantics, durable outbox, multi-worker fencing, provider-specific key semantics, failure-injection tests for every crash window, reconciliation operations, and independent review. The experimental Rust Mutex<HashMap> model is single-process and test-only; it does not satisfy these requirements.

**Status: OPEN.** Database/provider choices, canonicalization, retention, reconciliation policy, and deployment-specific failure tests remain unselected or unverified. No production implementation or merge authorization is granted.

## 18. Owner confirmation: opaque TLS pass-through reference architecture (2026-12-11)

The project owner has explicitly agreed with the recommendation to use **opaque TLS pass-through as the AEGIS-PQ reference architecture**. This confirms the reference-architecture choice; it does **not** confirm that the owner's actual production gateway, ingress, service mesh, load balancer, or client ecosystem supports that topology.

### Confirmed reference profile

- The client and destination application service are the TLS 1.3 endpoints.
- Intermediaries route the encrypted TLS connection opaquely and do not terminate the protected TLS session or receive its application plaintext.
- Evaluate RFC 10024 X25519MLKEM768 as the required hybrid key-exchange profile where both endpoint TLS implementations correctly support and negotiate it; do not silently fall back to classical-only key exchange in the strict profile.
- The destination service validates the client/service identity according to the separately specified TLS and application authentication policy.
- TLS-terminating L7 gateways are a distinct deployment trust model. Backend re-encryption does not restore client-to-destination confidentiality and must not be represented as equivalent to pass-through.

### Still-open deployment acceptance gate

The actual production topology and gateway compatibility remain **OPEN / NOT VERIFIED**. Before production approval, identify the real gateway and ingress path, establish whether it can pass the client TLS session through without termination, verify destination-side TLS termination, and run an integration test through that actual path. If the environment requires L7 termination, pause this reference-profile deployment and reopen architecture assessment rather than silently treating backend TLS as equivalent.

This owner confirmation does not close service identity/certificate lifecycle, detached-response authentication, durable idempotency/provider reconciliation, or independent cryptographic/protocol review gates. It does not authorize production implementation, merging, or a production security claim.

## 19. Proposed first gateway candidate: HAProxy TCP mode (2026-12-11)

**Recommendation:** Use HAProxy in Layer 4 `mode tcp` as the first reference-gateway candidate for the pass-through integration experiment. This is a practical, vendor-neutral lab candidate, not a production vendor/platform selection and not evidence that any deployment has been tested.

The first profile is deliberately a single-destination TCP forwarder. The client and destination application service remain the TLS 1.3 endpoints; HAProxy forwards the TLS byte stream and holds no endpoint certificate or private key. Do not configure frontend TLS termination, backend TLS re-encryption, HTTP mode, or HTTP-layer routing in this profile. The HAProxy configuration and test plan are maintained at `experiments/rustls-hybrid-tls13/haproxy/README.md` in PR #38.

**Why this candidate:** HAProxy's official configuration manual distinguishes Layer 4 TCP mode, which forwards bidirectional traffic, from Layer 7 HTTP mode, which processes HTTP requests and responses. TCP mode is therefore a straightforward first test of the agreed opaque pass-through topology. Official reference: https://www.haproxy.com/documentation/haproxy-configuration-manual/new/latest/.

**Required validation before treating the candidate as accepted:** pin the exact HAProxy binary/container version and digest; run the Rustls hybrid TLS client/server through HAProxy; assert TLS 1.3 and X25519MLKEM768 at the endpoints; validate the destination service certificate/name; capture and compare traffic on both sides; test negative certificate, backend, and unsupported-group cases; record reproducible logs and CI evidence. A TCP health check alone is not TLS or application health evidence.

**Trade-offs:** the initial profile does not provide HTTP path routing, WAF inspection, HTTP header mutation, or application-layer observability at the gateway. If these become requirements, evaluate them without terminating the protected TLS session or explicitly reopen the trust-boundary decision. SNI-based routing, if needed, is a separate follow-up and must not expose application plaintext.

**Status: LAB INTEGRATION PASS; PRODUCTION SUITABILITY OPEN.** PR #38 workflow run [`48642964028`](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48642964028) completed successfully on commit `81ac255118508a7982cc8e1850baba7ede39630e`. The run started HAProxy using its resolved immutable image digest and passed the Rustls client → HAProxy TCP pass-through → Rustls destination hybrid handshake, classical-only rejection, wrong-destination-SAN rejection, unavailable-backend fail-closed test, and remaining isolated tests. This is lab evidence only. Actual production topology, HA/failover, service discovery, operational ownership, and production suitability remain OPEN; independent cryptographic/protocol review is still mandatory.


## 20. Recommended service-key distribution and response-authentication profile (2026-12-11)

**Disposition: RECOMMENDED DESIGN BASELINE; owner confirmation and deployment evidence still required.** This section advances the open gates without authorizing production code.

### 20.1 Service-key distribution for the opaque TLS reference profile

For the selected opaque TLS pass-through architecture, do not introduce a separate application-layer recipient-key directory merely to establish the destination service's live TLS identity. Use a provider-neutral workload PKI / certificate lifecycle:

1. The destination service generates or receives a service private key through an authenticated workload-enrollment process. Prefer non-exportable or hardware-backed key custody where supported; never distribute private keys through the directory.
2. An authorized issuer binds the public key to an exact service identity and issues a short-lived certificate. Clients validate the chain to explicitly provisioned trust anchors and match the expected service identity (exact DNS SAN or a specifically profiled URI SAN); no Common Name fallback or trust-on-first-use.
3. Trust anchors and issuer metadata are delivered through an authenticated, integrity-protected configuration/deployment channel. A certificate or key ID supplied by the peer is a lookup hint, not a trust anchor.
4. Use mTLS when the server must authenticate the calling workload at the TLS layer. Map the validated peer identity to an application principal using server-side policy; never trust identity/tenant/role values supplied only in request bodies or untrusted forwarding headers.
5. Keep service identity, tenant, environment, and audience distinct. Prevent staging/development credentials from authenticating production services.
6. Define issuance authorization, renewal, overlap, expiry, revocation/disablement propagation, emergency trust-anchor removal, audit, and compromise recovery before deployment. Short-lived certificates reduce exposure but do not replace a tested emergency disablement procedure.

**Key separation:** TLS authentication keys and any detached-response signing keys should be separate key pairs with separate usage policy and lifecycle. Do not reuse a TLS private key as an application response-signing key. Do not distribute or export private signing keys to verifiers.

This baseline is compatible with the pass-through reference profile: intermediaries forward the TLS session but do not receive endpoint private keys or protected plaintext. The actual issuer, workload identity provider, trust roots, key custody service, and certificate profile remain **NOT SELECTED** until the deployment owner supplies the target environment.

### 20.2 Response authentication: two profiles, not one mechanism

**Synchronous response on the original TLS connection — recommended default.** Rely on TLS 1.3 record authentication and the validated destination service identity for in-transit response authenticity. Bind the response at the application layer to the outstanding request using an unambiguous request ID, request digest, authenticated principal/tenant, operation/resource, response status, and result digest/schema. Reject mismatches. This does not create a portable signature for later verification.

**Detached, asynchronous, stored, or forwarded response — recommended candidate for evaluation: COSE_Sign1.** Use a standard public-key signature container rather than a bespoke envelope or shared-key MAC. COSE_Sign1 is the preferred candidate to prototype because the response is a structured, typed object and deterministic CBOR can define exact signed bytes. JWS remains a comparison candidate if the eventual ecosystem is materially more interoperable with JOSE. Neither container is approved until parser behavior, canonical encoding, detached-payload needs, independent interoperability, and operational fit are demonstrated.

The detached signed object must cover, at minimum, profile/version, issuer service identity, audience/environment, issue and expiry times, unique response ID, original request ID and request digest, tenant/principal binding, operation/resource, terminal status, content type/schema identifier, and result/body digest. Define exact canonical serialization and byte-level signing input. Minimize sensitive claims.

### 20.3 Signing algorithm and key-discovery policy

The signature algorithm is **OPEN / NOT SELECTED**. Evaluate standards-track classical and post-quantum signature options separately; do not infer post-quantum authentication from X25519MLKEM768, which is a key-agreement group. Do not ship an algorithm identifier or custom hybrid signature composition until standards status, library support, key/signature sizes, certificate/key distribution, performance, and independent review are established.

A detached-response verifier must use a locally configured trust policy and an authenticated key-to-service-identity binding. A `kid`, URL, embedded public key, or response-provided certificate may select a candidate key but must never establish trust by itself. Publish verification keys through authenticated, integrity-protected trust metadata (or a signed trust bundle) with issuer, service identity, audience/environment, key usage, algorithm, activation and retirement times, and revocation/disablement status. Enforce rollback protection and bounded cache freshness. Historical verification must explicitly define treatment of expired, retired, and compromised keys.

### 20.4 Required implementation-independent tests

Before production implementation, create profile fixtures and negative tests for:
- trusted service certificate and expected identity accepted; wrong SAN/URI, issuer, root, environment, expired or disabled identity rejected;
- mTLS peer identity mapped to the intended principal and tenant; spoofed forwarded identity rejected;
- trust-bundle signature/tampering, rollback, stale metadata, unknown key ID, wrong key usage, wrong audience, and compromised-key disablement;
- valid detached signature accepted; modified payload/header/request digest/result digest/status rejected;
- wrong issuer, audience, environment, tenant, principal, operation, resource, expiry, response ID, algorithm, or key type rejected;
- malformed/non-canonical CBOR, duplicate/ambiguous fields, unknown critical parameters, algorithm confusion, and unsupported profile version rejected;
- rotation overlap, retirement, historical verification, revocation propagation, and independent implementation interoperability.

### 20.5 Decisions still required from the deployment owner

1. Identify the actual workload-identity/PKI provider and trust-root governance, or explicitly select a managed/manual alternative.
2. Decide whether client identity is required at TLS layer (mTLS) for each API client class.
3. Identify whether responses are ever stored, forwarded, queued, or independently verified after the original TLS connection; if not, retain the synchronous TLS-bound response profile and avoid needless detached signatures.
4. If detached signatures are required, confirm the intended consumer ecosystem before selecting COSE_Sign1 versus JWS and a signature algorithm.
5. Set operational bounds for certificate/signing-key rotation, revocation/disablement propagation, clock skew, response expiry, and historical verification.


### 20.6 Owner-selected provider-neutral defaults (2026-12-11)

The project owner asked the maintainers to recommend and apply defaults rather than leave the client-authentication and response-authentication policy undecided. The following policy defaults are therefore selected for the **reference profile**. They do not select a deployment vendor, PKI provider, signature algorithm, or production implementation.

1. **Internal workload callers:** require TLS 1.3 mTLS by default. Validate the client certificate chain and exact workload identity, then map that identity to an application principal and authorize each operation server-side.
2. **Public and third-party callers:** do not require universal client-certificate mTLS. Use a separately specified, standards-based client authentication mechanism appropriate to the client ecosystem (OAuth 2.0 / OpenID Connect where applicable), validate issuer, audience, expiry and scopes/claims, and map the authenticated subject to an application principal. Where a partner can reliably operate client certificates, mTLS may be added as a defense-in-depth requirement for that client class.
3. **Destination service identity:** always authenticate the destination with TLS certificate validation against explicitly provisioned trust anchors and the expected service identity. No trust-on-first-use or Common Name fallback.
4. **Certificate lifecycle:** prefer short-lived workload certificates and automated renewal with a bounded overlap. Maintain an explicit emergency disablement/revocation process, trust-anchor governance, audit trail and compromise recovery. Numeric lifetime and propagation SLOs remain deployment-specific and must be set before production.
5. **Synchronous responses:** use the authenticated original TLS 1.3 channel for in-transit authenticity and confidentiality, and bind every response to its outstanding request and authenticated principal/tenant/operation. Do not add detached signatures to responses consumed only on that same connection.
6. **Detached responses:** if a response is persisted, queued, forwarded, or verified outside the original TLS connection, require a separately reviewed detached-signature profile. Evaluate COSE_Sign1 first and compare JWS against actual consumer interoperability. Neither format nor any signature algorithm is selected by this default.
7. **Cryptographic algorithm:** leave detached-signature algorithm selection open. No custom hybrid signature, algorithm identifier, or production signer/verifier is authorized.

These are selected policy defaults for the reference design, not evidence that a real deployment currently supports mTLS, OAuth/OIDC, automated PKI, or detached verification. The concrete client classes, token issuer, PKI provider, trust roots, key custody, certificate lifetime, revocation propagation and operational SLOs must be mapped to the actual deployment before production implementation.


### 20.7 Provider-neutral workload identity profile (2026-12-11)

**Selected reference-profile convention: exact DNS Subject Alternative Name (SAN).** For internal workload mTLS, identify a workload using one exact, fully qualified DNS SAN under the deployment owner's governed internal workload namespace. Use the naming shape `<service>.<environment>.<workload-domain>` (for example, a deployment-defined production namespace), with no wildcard matching and no Common Name fallback. The literal domain and naming registry are deployment-owned and are not selected here.

The verifier must:
1. Validate the certificate chain to the trust anchors explicitly configured for the target environment.
2. Match the expected workload DNS SAN exactly against the server-side workload registry; do not accept a name supplied only by the peer, request body, or forwarding header.
3. Enforce environment separation using both the expected SAN namespace and environment-scoped trust/authorization policy. A staging identity must not authenticate to production even if a certificate chains to a generally trusted CA.
4. Map the validated workload identity to a server-side principal and allowed service roles. Tenant, audience, operation, and resource authorization remain separate policy inputs; do not overload DNS names as authorization claims.
5. Reject wildcard SANs, ambiguous/multiple identity matches, unregistered names, wrong-environment names, and certificates lacking the required DNS SAN.

**Why DNS SAN rather than a custom URI-SAN scheme:** DNS SAN is an established X.509 service-identity mechanism and avoids inventing an AEGIS-specific URI namespace or implying SPIFFE/SPIRE adoption. URI SAN may be reconsidered only if the selected workload-identity provider and consumer ecosystem require it and a separate profile is reviewed.

This is a provider-neutral reference convention, not a production PKI selection or proof that the current harness implements certificate-to-principal mapping. The exact workload domain, registry source, issuer, trust roots, certificate issuance authorization, and deployment-specific exception policy remain open.


### 20.8 Deployment-specific decisions still open

1. Identify the actual workload-identity/PKI provider and trust-root governance, or select a managed/manual alternative.
2. Inventory internal, public and partner client classes; map each to the defaults above and identify exceptions.
3. Identify whether any response is persisted, queued, forwarded, or independently verified outside the original TLS connection.
4. If detached signatures are needed, validate COSE_Sign1 versus JWS with the real consumer libraries and independently reviewed schema/algorithm profile.
5. Set numeric bounds for certificate lifetime, renewal overlap, revocation/disablement propagation, clock skew, response expiry, and historical verification.
6. Confirm that the production ingress and gateway preserve opaque TLS pass-through and that the destination service actually terminates the session.

**Status:** Provider-neutral authentication and response-authentication defaults are selected for the reference design. Provider, trust roots, client inventory, operational bounds, detached-signature format/algorithm (if needed), production topology, and independent cryptographic/protocol review remain open. No production service-key directory, signer, verifier, or protocol implementation is authorized.
