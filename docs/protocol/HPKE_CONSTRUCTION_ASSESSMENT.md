# API protocol construction assessment: HPKE and post-quantum key establishment

**Status:** engineering assessment; no protocol construction selected. This document is not a protocol specification, implementation authorization, cryptographic review, or production-readiness claim.

## 1. Decision to make

AEGIS-PQ's API profile targets synchronous request/response protection between a client and a destination application service, while allowing TLS-terminating intermediaries to route traffic without seeing protected payload plaintext. TLS 1.3 remains mandatory.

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

## 4. Questions that must be resolved

1. **Security property:** Is forward secrecy required for captured API traffic if a recipient key is compromised in the future?
2. **Authentication:** How does the service authenticate the client end to end when a gateway terminates TLS? Is an application-level signature required, or can an existing signed workload credential be bound to the protected request?
3. **Service authenticity:** Which trust anchor authenticates the service's ML-KEM key package? What signature profile is required for post-quantum authenticity?
4. **Response authenticity:** How does the client authenticate the service response, and how is the response bound to the exact request and session?
5. **Interaction model:** Is a stateless one-way encrypted request/response envelope sufficient, or is a mutually confirmed session required?
6. **Replay model:** What durable store and transaction boundary atomically couple replay acceptance, authorization, idempotency, and side effects?
7. **Deployment:** Which gateway, WAF, observability, caching, retry, and routing features must operate on visible metadata?
8. **Interoperability:** Which non-Rust clients and server frameworks must be supported?

## 5. Recommended engineering direction

1. Do not write a custom handshake from the current primitive APIs.
2. Track the HPKE standards-track and PQ-suite drafts; pin the exact draft revision for any experimental interoperability work.
3. Prototype candidate suite interoperability in an isolated, explicitly experimental branch only after checking the selected implementation's supported KEM/KDF/AEAD combinations and test vectors.
4. Keep sender authentication, service-key authenticity, response authentication, and authorization as explicit protocol layers; do not imply that ML-KEM provides them.
5. Decide whether a one-way envelope or an interactive session is actually required before defining framing and session state.
6. Obtain independent review of the complete selected construction before merging protocol implementation or making security claims.

## 6. Implementation gate

No production protocol implementation is authorized by this assessment. Before a protocol implementation PR is opened, the project must record a concrete construction choice, exact draft/RFC and suite revision, peer-authentication profile, key-package trust model, forward-secrecy decision, transcript/framing specification, replay/idempotency model, and negative-test matrix. The complete design must receive independent cryptographic/protocol review before production use.

The current AEGIS-PQ primitive APIs remain experimental and feature-gated. No FIPS validation, certification, formal verification, side-channel assessment, independent security audit, or production readiness is claimed.
