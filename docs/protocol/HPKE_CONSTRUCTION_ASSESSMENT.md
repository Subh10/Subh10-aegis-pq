# API protocol construction assessment: HPKE and post-quantum key establishment

**Status:** engineering assessment; opaque end-to-end TLS pass-through is the selected reference architecture for evaluation. HPKE remains isolated research only. This document is not a protocol specification, implementation authorization, cryptographic review, or production-readiness claim.

## 1. Decision to make

AEGIS-PQ's reference profile targets synchronous request/response protection between a client and destination application service using end-to-end TLS 1.3. Intermediaries in this profile must pass the TLS connection through opaquely; a TLS-terminating intermediary can see protected payload plaintext and is not compatible with this confidentiality profile. TLS 1.3 remains mandatory.

The existing ML-KEM-768, HKDF-SHA-256, and AES-256-GCM-SIV APIs are primitives only. The protocol documents correctly leave the handshake, transcript, key schedule, peer authentication, message framing, and replay state unresolved. This assessment compares a standards-based construction path before any handshake code is written.

## 2. Relevant standards status

### HPKE

[RFC 9180](https://www.rfc-editor.org/rfc/rfc9180) specifies Hybrid Public Key Encryption: a KEM, KDF, and AEAD composition with base and authenticated modes. It is an IRTF Informational RFC, not an IETF Standards Track specification.

The IETF HPKE working group is revising HPKE for Proposed Standard publication and defining post-quantum and hybrid KEM suites. The active [HPKE specification draft](https://datatracker.ietf.org/doc/draft-ietf-hpke-hpke/) is a moving Internet-Draft and states that it obsoletes RFC 9180 when finalized. The active [post-quantum HPKE draft](https://datatracker.ietf.org/doc/draft-ietf-hpke-pq/) defines candidate standalone ML-KEM and hybrid ML-KEM/classical KEM suites. These drafts must not be treated as finalized standards.

The [IANA HPKE registry](https://www.iana.org/assignments/hpke) currently lists ML-KEM-768 (KEM ID 0x0041) with a draft reference and Auth=no. The registry's hybrid entries also refer to Internet-Drafts. A registry entry does not make the referenced draft a final RFC.

### Important ML-KEM authentication limitation

ML-KEM is a KEM, not a signature scheme. Its HPKE KEM interface does not provide the AuthEncap/AuthDecap operations used by HPKE's KEM-authenticated modes. A deployment using ML-KEM therefore cannot infer sender identity or client authentication from successful encapsulation/decapsulation.

[RFC 9958, Post-Quantum Cryptography for Engineers](https://www.rfc-editor.org/rfc/rfc9958.html) discusses HPKE and post-quantum extensions, including the distinction between ML-KEM and static-ephemeral key exchange. A static recipient ML-KEM key by itself does not provide forward secrecy against later compromise of that recipient private key.

## 3. Candidate construction paths

### A. Standards-track HPKE with a PQ or hybrid KEM suite

Potential advantages:
- Reuses a published, analyzed KEM/KDF/AEAD construction rather than inventing a bespoke composition.
- Defines a sender-to-recipient encryption context and authenticated associated data.
- Could reduce AEGIS-PQ-specific cryptographic protocol code.

Limitations and open decisions:
- The PQ KEM suites are still specified in active Internet-Drafts; exact identifiers, encodings, and interoperability may change.
- ML-KEM HPKE base mode does not authenticate the sender.
- HPKE does not, by itself, define AEGIS-PQ's service identity directory, client authorization, replay/idempotency database, HTTP canonicalization, response association, or application-level session lifecycle.
- A one-way HPKE encryption context is not automatically a mutually authenticated interactive client/server session.
- Static recipient-key encapsulation alone does not provide forward secrecy against later recipient-key compromise.

### B. AEGIS-PQ-specific interactive handshake built from current primitives

This path could be tailored to request/response sessions, but it would require AEGIS-PQ to specify and defend:
- Canonical transcript encoding and transcript hash.
- Identity and recipient-key binding.
- Client authentication and authorization binding.
- Key confirmation.
- Directional key schedule and nonce/sequence management.
- Replay, retries, idempotency, concurrency, restart, and failover behavior.
- Downgrade handling, state machine, parser limits, and error behavior.

This is a new cryptographic protocol construction. The current design documents explicitly require independent cryptographic/protocol review before implementation. We should not bypass that gate or improvise the transcript, KDF labels, or confirmation MAC.

### C. Existing transport/application security without a custom AEGIS-PQ session protocol

A deployment may be able to meet its security goal through TLS 1.3, authenticated workload identity, established authorization, and a reviewed message-protection mechanism already supported by its ecosystem. This should be assessed against the actual intermediary trust boundary before creating a new protocol.

## 4. Decisions and remaining deployment questions

The maintainer has selected opaque TLS pass-through as the reference architecture and first integration-test target. The production gateway's actual capabilities remain unconfirmed; this selection is not evidence that the production environment supports pass-through.

The design decisions and remaining gates are controlled by PR #36, Sections 9–14. In particular, forward secrecy is mandatory; TLS 1.3 with RFC 10024 X25519MLKEM768 is the preferred reference profile; static-recipient HPKE is not an acceptable final construction; and same-channel versus out-of-channel response authentication must be treated separately.

Remaining deployment questions are: (1) can the actual gateway route TLS opaquely without terminating it; (2) which client/server TLS stacks and versions must interoperate; (3) what certificate/workload identity and trust-root lifecycle is operated in production; and (4) whether any deployment is forced to use L7 TLS termination, which would require a separately reviewed construction rather than assuming backend re-encryption is end-to-end.

## 5. Current engineering direction

1. Prioritize an isolated TLS 1.3 client/server integration harness using a pinned implementation and explicit X25519MLKEM768 group configuration; fail closed if the required group is not negotiated.
2. Test opaque pass-through between the TLS endpoints and confirm TLS terminates only at the destination service. A local TCP proxy is a lab proof, not production gateway validation.
3. Verify RFC 10024 interoperability against a second implementation and test certificate validation, mTLS where required, downgrade/failure behavior, session resumption, and 0-RTT policy.
4. Keep service identity, client authentication, response authentication, authorization, replay/idempotency, and certificate lifecycle as separate requirements as defined in PR #36.
5. Keep the HPKE experiment isolated research only. Do not promote static-recipient HPKE as the final construction or add it to the production dependency graph.
6. Obtain independent cryptographic/protocol review before production implementation or security claims.

## 6. Implementation gate

No production protocol implementation is authorized by this assessment. Before a protocol implementation PR is opened, the project must record a concrete construction choice, exact draft/RFC and suite revision, peer-authentication profile, key-package trust model, forward-secrecy decision, transcript/framing specification, replay/idempotency model, and negative-test matrix. The complete design must receive independent cryptographic/protocol review before production use.

The current AEGIS-PQ primitive APIs remain experimental and feature-gated. No FIPS validation, certification, formal verification, side-channel assessment, independent security audit, or production readiness is claimed.


## 7. Standards snapshot and candidate comparison (2026-12-09)

This dated snapshot records the public documents checked on 2026-12-09. Recheck Datatracker and IANA before implementation because Internet-Drafts and registry references can change.

- The current PQ suite draft is draft-ietf-hpke-pq-05, published 2026-07-06 and expiring 2027-01-07. It defines standalone ML-KEM and PQ/traditional hybrid KEM candidates, plus SHA-3-family KDF options. It remains an Internet-Draft, not an RFC.
- The IETF HPKE working group is active and chartered to publish HPKE as a Standards Track specification and define PQ and hybrid suites. Do not infer final approval from the working group's charter or milestone.
- The IANA registry snapshot was last updated 2026-11-10. It lists ML-KEM-768 as 0x0041, MLKEM768-P256 as 0x0050, MLKEM1024-P384 as 0x0051, and MLKEM768-X25519 as 0x647A. All four entries show Auth=no. The registry currently references draft revisions that do not exactly match the current PQ draft revision; treat this as a version-alignment item to verify, not evidence that the draft has been finalized.
- The PQ draft explicitly says its ML-KEM and hybrid KEMs do not support HPKE AuthEncap/AuthDecap. It identifies PSK-authenticated HPKE or digital signatures as possible alternatives. KEM selection alone does not solve client identity.
- The draft's hybrid rationale is defense in depth: assuming ML-KEM security, pure-PQ and hybrid candidates aim to resist quantum attackers; hybrid candidates additionally aim to retain classical security if the PQ component fails. This is a threat-model choice, not a blanket claim that hybrid is always superior.
- Candidate IDs and encodings are draft-sensitive. The draft includes MLKEM768-X25519 under 0x647A and MLKEM768-P256 under 0x0050. Pin the exact draft and test-vector revision for experiments; do not hard-code these values into a stable wire protocol yet.

| Candidate | Registry KEM ID | Properties | Main trade-off |
|---|---:|---|---|
| ML-KEM-768 | 0x0041 | Pure PQ; Auth=no | Simplest PQ candidate, but no KEM-based sender authentication and static recipient key lacks forward secrecy against later recipient-key compromise |
| MLKEM768-P256 | 0x0050 | PQ + P-256 hybrid; Auth=no | Adds a classical hedge if the PQ component fails; larger encapsulation/public-key sizes and still no sender authentication |
| MLKEM768-X25519 | 0x647A | PQ + X25519 hybrid; Auth=no | Similar hybrid rationale with X25519; draft/registry revision alignment must be checked |
| ML-KEM-1024 / MLKEM1024-P384 | 0x0042 / 0x0051 | Higher ML-KEM parameter set / hybrid; Auth=no | Higher security-category target with greater message/key sizes and performance cost |

### Preliminary engineering conclusion (not suite selection)

Keep the HPKE application-envelope path as the leading architecture to evaluate because it avoids inventing a new KEM/KDF/AEAD composition. Do not yet select a KEM/KDF/AEAD suite. The next evidence gate is a reproducible Rust interoperability spike against the exact draft-05 test vectors, plus a written authentication and key-package profile. The spike must be isolated and labelled experimental, must not add a stable public wire format, and must not be merged as production protocol behavior.

Compare a pure ML-KEM candidate and at least one hybrid candidate. Measure actual payload overhead, CPU cost, allocation behavior, and cross-implementation compatibility. Verify candidate identifiers against the exact pinned draft, not merely the live IANA table.

### Authentication and forward-secrecy gates

- Auth=no means the KEM operation itself does not authenticate the sender. HPKE base mode must not be described as mutual authentication. Sender identity requires a signature or authenticated credential bound to the exact request transcript; service-key packages also need an authenticated trust chain.
- The PQ KEM candidates do not provide AuthEncap/AuthDecap. Do not silently substitute an unauthenticated base-mode envelope where a prior design expects HPKE Auth mode.
- Static recipient-key encapsulation does not give forward secrecy against later compromise of that recipient private key. If forward secrecy is required, a fresh interactive ephemeral contribution and authenticated transcript are needed; this is a separate protocol-design gate, not something obtained by choosing a hybrid KEM in a static envelope.
- HPKE does not supply durable replay prevention, application idempotency, authorization, or transactional side-effect control. These remain application protocol requirements.

### Experimental spike acceptance criteria

1. Pin draft-ietf-hpke-pq-05, the relevant base HPKE revision, exact KEM/KDF/AEAD IDs, and test-vector files by immutable revision/hash.
2. Demonstrate Rust sender/receiver agreement against published vectors for pure ML-KEM-768 and one hybrid suite; independently reproduce at least one vector with a second implementation before calling it interoperable.
3. Verify malformed public keys, encapsulations, ciphertexts, wrong suite IDs, altered info/AAD, wrong recipient keys, and cross-suite substitution fail closed.
4. Record encoded public-key and encapsulation lengths, payload overhead, latency distributions, allocations, and memory bounds on pinned hardware/toolchain.
5. Keep authentication, response binding, replay, idempotency, and forward secrecy marked unimplemented until their separate design and review gates are complete.
6. Do not publish a stable wire format, merge protocol behavior, or claim production readiness from this spike. Independent cryptographic/protocol review remains mandatory.


## 8. Rust implementation landscape (checked 2026-12-09)

### Candidate library: RustCrypto `hpke` crate

The current published crate documentation identifies `hpke 0.15.2` (released 2026-11-26) as a pure-Rust RFC 9180 implementation. It documents ML-KEM-768/1024 and hybrid MLKEM768-X25519, MLKEM768-P256, and MLKEM1024-P384 support. However, its own compatibility statement says its pure post-quantum KEMs follow `draft-ietf-hpke-pq-04`, while the hybrid KEMs follow separate draft revisions (`draft-connolly-cfrg-xwing-kem-10`, `draft-irtf-cfrg-concrete-hybrid-kems-03`, and `draft-irtf-cfrg-hybrid-kems-11`). It is therefore a useful experimental implementation candidate, but its published compatibility declaration does not establish full compatibility with the current `draft-ietf-hpke-pq-05` profile.

The crate's default feature set enables getrandom, alloc, ChaCha, X25519, and ML-KEM. Its documented feature matrix indicates that ML-KEM + X25519 enables X-Wing, while ML-KEM + NIST curves enables the P-256/P-384 hybrid constructions. The spike must use an explicit minimal feature set and inspect the resolved dependency graph; do not accept defaults without review.

The crate depends on RustCrypto `ml-kem` 0.3 and `zeroize` 1, among other primitives. This is useful for integration with AEGIS-PQ's RustCrypto-based ML-KEM work, but dependency overlap is not a security audit, and the HPKE crate's API behavior, zeroization properties, side-channel properties, and draft conformance still require source review and tests.

### Reference implementation and test vectors

The IETF working group's `hpkewg/hpke-pq` repository contains the current draft working area, JSON test vectors, and a reference-implementation directory. Its README notes that some hybrid reference crates are not published and must be cloned as local path dependencies. This is valuable as a draft-aligned comparison oracle, but its unpublished dependencies make the setup less convenient and it must be pinned to an immutable repository commit.

The RustCrypto `hpke` project documents a test-vector workflow for PQ and hybrid ciphersuites, with separate vector files tied to reference-implementation commit IDs. The spike should record these exact source commits and vector hashes, not just crate version numbers or moving branch names.

### Initial implementation assessment

| Option | Evidence available | Draft alignment | Spike role |
|---|---|---|---|
| RustCrypto `hpke 0.15.2` | Published crate, pure Rust, documents ML-KEM and hybrid KEMs | PQ support explicitly names draft-04; hybrid support names separate drafts | First candidate for API and performance evaluation; must prove draft-05 vector compatibility rather than assume it |
| `hpkewg/hpke-pq` reference implementation | Working-group repository with draft text, JSON vectors, and reference implementation | Current draft working area; exact commit must be pinned | Independent reference/oracle, subject to reproducible local build and dependency pinning |
| Existing AEGIS-PQ primitives | ML-KEM-768, HKDF-SHA-256, AES-256-GCM-SIV implemented and feature-gated | Not an HPKE implementation | Do not manually compose these into an HPKE substitute |

No candidate is approved for production use. In particular, AEGIS-PQ's current AES-256-GCM-SIV primitive is not among the AEADs listed by the current RustCrypto HPKE crate documentation, which lists AES-GCM-128/256 and ChaCha20-Poly1305. The experimental HPKE spike must use an explicitly supported HPKE AEAD suite and must not silently replace the existing AEGIS-PQ primitive API or claim the resulting profile is the same construction.

### Revised spike sequence

1. Pin `hpke 0.15.2`, its source commit, Cargo.lock, enabled features, and all transitive dependency versions. Record the crate's stated PQ draft-04 and hybrid draft versions.
2. Pin the `hpkewg/hpke-pq` repository commit and `test-vectors.json` SHA-256. Confirm which vectors correspond to the exact draft-05 identifiers and KDF/AEAD combinations.
3. Build the RustCrypto implementation against the selected pure ML-KEM and hybrid vectors. Record pass/fail by vector and do not summarize a partial subset as full draft-05 compliance.
4. Build the working-group reference implementation using its documented local path dependencies and run the same vectors. Compare deterministic intermediate values and final ciphertexts.
5. If the crate fails draft-05 vectors because it implements draft-04 or a distinct hybrid specification, record the exact divergence. Do not patch cryptographic code ad hoc to force a pass; either wait for an upstream implementation update or use a separately reviewed implementation.
6. Only after vector compatibility is demonstrated, benchmark encapsulation, decapsulation, context setup, seal/open, allocation counts, and message-size overhead on pinned hardware/toolchain.
7. Keep this entire spike isolated, non-default-feature, and non-wire-compatible by declaration until the authentication, forward-secrecy, framing, replay, and independent-review gates are resolved.


## 9. Maintainer requirement update: forward secrecy and TLS 1.3 hybrid key exchange (2026-12-10)

The maintainer has confirmed that **forward secrecy is mandatory**: if an attacker records protected API traffic and later obtains a destination service's long-term private key, previously captured sessions must remain confidential, subject to the security of the negotiated algorithms, ephemeral randomness, endpoint implementations, and credential handling.

### Preferred standards-based construction to evaluate

Evaluate **TLS 1.3 using the hybrid key-agreement group X25519MLKEM768 specified by [RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html)** as the first-choice construction for the protected client-to-destination-service session. RFC 10024 is an IETF Standards Track Proposed Standard (August 2026). It combines ML-KEM-768 with ephemeral X25519 ECDHE. The ECDHE contribution supplies classical ephemeral key agreement; ML-KEM supplies the post-quantum contribution. TLS 1.3 binds the negotiated key exchange to its authenticated handshake transcript.

This is a **preferred evaluation direction**, not a claim that AEGIS-PQ has implemented, tested, or independently reviewed it. The exact TLS library, supported group, negotiation behavior, certificate validation, client-authentication profile, and deployment interoperability must be verified before adoption. Do not implement the group by manually composing primitives.

### Authentication and transcript requirements

- Authenticate the destination service using the TLS 1.3 certificate/identity validation appropriate to the deployment.
- Where the service must authenticate the client at the TLS layer, use mutually authenticated TLS 1.3 (client certificates) or document and review a separate application identity mechanism bound to the protected request. Server-authenticated TLS alone does not authenticate the client.
- Require normal TLS 1.3 transcript authentication and certificate validation; reject handshake failures and invalid identities.
- Require policy that rejects fallback to classical-only key exchange where the AEGIS-PQ profile requires the hybrid group. A separate explicitly configured compatibility profile, if ever needed, must not be silently negotiated.
- Use fresh, cryptographically secure ephemeral ECDHE material and ML-KEM encapsulation randomness per handshake; protect RNG quality and erase ephemeral secrets according to the TLS implementation's documented guarantees.
- Treat TLS 1.3 0-RTT early data as replayable. Disable it for non-idempotent or security-sensitive API operations unless the application has a separately reviewed anti-replay design.

### Critical topology constraint

A TLS session is end-to-end only between its actual TLS peers. If a gateway terminates the client's TLS session and creates a second TLS session to the destination, the gateway is an endpoint of the first session and can see its plaintext. To preserve confidentiality from that gateway, the client-to-destination TLS session must traverse the intermediary as an opaque stream/tunnel (for example, a supported L4 pass-through or CONNECT-style tunnel) and terminate only at the destination service. If the deployment requires an L7 gateway to decrypt, inspect, or modify the request, this TLS profile does not satisfy the stated confidentiality boundary; a separately reviewed application-layer construction with forward secrecy would be required. Do not claim that ordinary re-encryption from gateway to backend provides client-to-destination confidentiality.

### Updated disposition

The previous HPKE static-recipient application-envelope candidate is **not acceptable as the final construction under the mandatory forward-secrecy requirement**. Retain the existing HPKE spike only as isolated interoperability research. Do not extend it into a production protocol or claim it meets forward secrecy. Prefer end-to-end TLS 1.3 with RFC 10024 hybrid key agreement wherever the network topology permits it. If the required intermediary topology prevents this, return to architecture review for a standardized, independently reviewed interactive application-session construction; do not invent a bespoke handshake.

Before implementation, verify RFC 10024 support in the selected client/server TLS stacks, confirm both endpoints negotiate the intended group, test downgrade rejection, certificate and optional client authentication, session resumption behavior, 0-RTT policy, key rotation, gateway pass-through, and failure behavior. Obtain independent protocol/cryptographic review before production use.


## 10. Rust TLS implementation support review (2026-12-10)

### Finding: rustls is a viable implementation candidate, subject to a pinned integration test

The current AEGIS-PQ workspace does **not** currently depend on `rustls`, `tokio-rustls`, `hyper-rustls`, or `reqwest`; the root workspace contains only the three AEGIS-PQ crates, and the core crate manifest has no TLS dependency. No existing AEGIS-PQ endpoint or gateway integration has therefore been shown to negotiate RFC 10024.

The Rustls 0.23 line provides the `X25519MLKEM768` group through its `aws-lc-rs` crypto provider. The official Rustls documentation exposes the group in `rustls::crypto::aws_lc_rs::kx_group`; the provider's default key-exchange group list includes it. Rustls 0.23.48 release notes (2026-12-03) state that `aws-lc-rs` now prefers `X25519MLKEM768` regardless of the `prefer-post-quantum` feature. The `ring` provider does not provide this post-quantum group. A custom `CryptoProvider` or custom `kx_groups` list can change the default and must be inspected explicitly.

RFC 10024 assigns `X25519MLKEM768` the TLS Supported Groups code point `0x11EC`. Rustls source documentation currently points to the earlier TLS hybrid draft, so do not infer final RFC conformance from the symbol name alone. Verify the actual wire code point, key-share encoding, and interoperability against an implementation that explicitly supports RFC 10024 before treating this as a completed standards-conformance test.

### Integration recommendation

- Evaluate a pinned rustls 0.23.48 (or later reviewed patch release) with the `aws_lc_rs` provider; do not use the `ring` provider for the required hybrid group.
- Pin the complete dependency graph and feature flags in Cargo.lock in the consuming application. AEGIS-PQ itself should not add a TLS dependency merely to demonstrate the algorithm.
- For strict AEGIS-PQ policy, explicitly inspect/configure the `CryptoProvider.kx_groups` order and reject connections that negotiated a classical-only group. Do not rely only on the library's default preference.
- In an integration harness, record `negotiated_key_exchange_group()` after the handshake and assert that the actual group is X25519MLKEM768; a successful TLS connection alone is insufficient evidence.
- Test both client and server roles, certificate validation, optional mutual TLS, unsupported-group behavior, and interoperability with a second independent implementation using RFC 10024's final code point and encoding.
- Separately review TLS 1.3 resumption and ticket-key lifecycle. Disable 0-RTT for non-idempotent or sensitive API operations unless an application anti-replay design is in place.

### Evidence status and limitations

Official Rustls API/source documentation and the 0.23.48 release notes establish that the Rustls `aws_lc_rs` provider exposes and prefers the named hybrid group. This is **library capability evidence only**. No AEGIS-PQ Rustls client/server harness has been added or run; no wire capture, negotiated-group assertion, RFC 10024 interoperability test, gateway topology test, or external review has been completed. Do not state that AEGIS-PQ currently supports or negotiates RFC 10024.

References checked 2026-12-10:
- [RFC 10024](https://www.rfc-editor.org/rfc/rfc10024.html), including code point 0x11EC.
- [Rustls 0.23.48 release notes](https://github.com/rustls/rustls/releases).
- [Rustls aws-lc-rs key-exchange group API](https://docs.rs/rustls/0.23.48/rustls/crypto/aws_lc_rs/kx_group/index.html).
- [Rustls CryptoProvider configuration](https://docs.rs/rustls/0.23.48/rustls/crypto/struct.CryptoProvider.html).


## 11. Deployment-topology decision and reference test profile (2026-12-10)

**Decision:** Use opaque gateway pass-through as the preferred AEGIS-PQ reference deployment and first TLS integration-test topology. The gateway routes the TLS connection without terminating it; the destination service is the TLS endpoint and holds the endpoint private key. The intended security property is that the intermediary cannot read or modify the protected application plaintext.

**Important scope boundary:** The actual target deployment topology has not yet been confirmed by the project owner. This is an engineering default for the lab/reference architecture, not a claim that every deployment can use pass-through or that a real gateway has been tested. Document TLS-terminating L7 gateways as a separate compatibility case. If termination is required, the gateway becomes a plaintext trust boundary; do not describe gateway-to-backend re-encryption as end-to-end confidentiality. Reassess the architecture and obtain independent review before selecting a different construction.

**Next test sequence:** (1) create an isolated pinned Rustls client/server harness using the `aws-lc-rs` provider; (2) explicitly require and programmatically assert X25519MLKEM768; (3) verify RFC 10024 wire interoperability against a second implementation; (4) place a non-terminating TCP/L4 forwarding hop between the endpoints and demonstrate that the TLS session remains end-to-end; (5) separately document that an L7 TLS-terminating proxy is outside this pass-through security profile. This lab test will not establish compatibility with the owner's still-unconfirmed production topology.


## 12. Authentication decision alignment (2026-12-10)

This assessment is subordinate to the controlling [Protocol Construction Decision Record](https://github.com/Subh10/Subh10-aegis-pq/blob/docs/protocol-construction-decision-record/docs/protocol/PROTOCOL_CONSTRUCTION_DECISION_RECORD.md), Sections 12–14.

- The mandatory forward-secrecy decision rules out static-recipient HPKE as the final construction. PR #37 remains isolated interoperability research only.
- The preferred reference profile remains end-to-end TLS 1.3 with RFC 10024 X25519MLKEM768, only when opaque pass-through allows TLS to terminate at the destination service. The actual owner deployment topology remains unconfirmed.
- TLS server identity must be established by validated certificate path and expected service identity. mTLS is needed when client identity is to be authenticated at the TLS layer; otherwise a separately reviewed application credential must be bound to the request.
- Hybrid key agreement does not imply post-quantum certificate signatures. The certificate/signature migration profile and trust-root lifecycle remain open.
- For any future envelope, a service recipient key package must be independently authenticated, audience/service/environment-bound, fresh, versioned, anti-rollback, rotatable, and disableable. ML-KEM encapsulation or an unauthenticated directory lookup is not authentication.
- A synchronous response on the same authenticated TLS connection relies on TLS channel integrity plus strict server-side request binding. The experiment's semantic response verifier is test-only and is not cryptographic response authentication.
- A response stored, queued, forwarded, or verified outside the original TLS channel requires a standard, independently verifiable signature container/profile and a key bound to the expected service identity. No bespoke signature/MAC format or algorithm is selected here.

These are design constraints, not implementation claims. The signature profile, certificate/key operations, actual gateway topology, durable idempotency design, and independent cryptographic review remain open. No production protocol or wire format is authorized.
