# PR #35–#37 review and acceptance criteria

**Status:** Maintainer review checklist; not an approval or merge authorization.  
**Baseline:** Protocol decision record in [PROTOCOL_CONSTRUCTION_DECISION_RECORD.md](PROTOCOL_CONSTRUCTION_DECISION_RECORD.md), especially Sections 9–14.  
**Security status:** Independent cryptographic/protocol review remains mandatory.

## Cross-PR acceptance gates

A PR may be accepted only when its claims match its evidence and it does not silently authorize a production protocol.

1. TLS 1.3 remains mandatory; no custom handshake or manual KEM/KDF/AEAD composition is introduced.
2. Forward secrecy is mandatory. Static-recipient HPKE is research only and cannot be presented as the final construction.
3. The preferred reference profile is end-to-end TLS 1.3 with RFC 10024 X25519MLKEM768 through opaque pass-through, with TLS terminating at the destination. The owner's actual gateway topology remains unconfirmed; a TLS-terminating intermediary is a different trust boundary.
4. Server identity is validated using a configured trust chain and expected service identity. Client identity is mTLS or a separately reviewed credential bound to the request. ML-KEM does not authenticate either peer.
5. Hybrid key agreement does not imply PQ certificate signatures. The certificate/signature algorithm migration policy remains open and must be explicit.
6. Any future envelope recipient-key package must be signed/authenticated, service/audience/environment-bound, fresh, versioned, anti-rollback, rotatable, and revocable/disableable. No unauthenticated directory key is trusted.
7. Same-channel synchronous response integrity relies on the live TLS channel plus strict server-side request binding. A semantic in-memory verifier is not cryptographic response authentication.
8. Responses consumed outside the live TLS channel require an independently verifiable standard signature container/profile, bound to service identity, audience, request, principal/tenant, operation/resource, request/result digests, status, and freshness. Do not invent a MAC/signature format.
9. Authorization, durable replay/idempotency, and external side-effect reconciliation remain separate from encryption and signatures. No exactly-once claim.
10. Draft-only status remains until design gaps and independent review are resolved. Green CI is necessary evidence, not security approval.

## PR #35 — HPKE and PQ handshake construction assessment

**Disposition:** Accept as an architecture assessment only after reconciling it with the mandatory forward-secrecy decision and the Section 12–13 authentication decisions.

Acceptance criteria:
- Clearly label HPKE as isolated research/application-envelope candidate only; explicitly reject static-recipient HPKE as final because it fails the forward-secrecy requirement.
- Retain end-to-end TLS 1.3 + RFC 10024 X25519MLKEM768 as preferred reference profile only where opaque gateway pass-through is possible.
- State that a TLS-terminating L7 intermediary can read plaintext and that backend re-encryption does not restore client-to-destination confidentiality.
- Distinguish hybrid key agreement from certificate-signature strength; do not claim PQ authentication from X25519MLKEM768.
- Include the Section 12 service identity/key-package rules and Section 13 response-authentication split (same-channel TLS vs out-of-channel signed response).
- Mark actual topology, signature profile, trust-root lifecycle, durable idempotency and independent review as open gates.
- No protocol implementation, stable wire format, or production security claim.

**Required evidence:** documentation diff reviewed against PR #36 decision record; no conflicting statement that static HPKE is the leading final construction.

## PR #36 — protocol construction decision record

**Disposition:** Keep draft; this is the controlling decision record. Accept only when its decisions and open gates are internally consistent and the owner confirms the deployment assumptions.

Acceptance criteria:
- Sections 9–14 are present and cross-referenced from PR #35.
- Preferred TLS profile and opaque pass-through condition are explicit; owner confirmation of actual topology is not falsely claimed.
- Server certificate identity validation, optional/required mTLS decision, trust-root provisioning, certificate lifecycle, and PQ signature gap are explicit.
- Future envelope key package contract is authenticated, canonical, versioned, service/audience/environment-bound, fresh, anti-rollback, and includes rotation/retirement/emergency disablement tests.
- Response rules distinguish live same-channel TLS from out-of-channel asynchronous/detached response verification.
- Out-of-channel response profile does not invent an algorithm or wire format; standard container/profile selection and independent review remain required.
- Current in-memory response verifier is explicitly classified as test-only semantic correspondence, not production cryptographic authentication.
- Replay/idempotency and external side effects remain durable application controls, separate from response signatures.
- No production implementation is authorized until independent review and topology/identity decisions are complete.

**Required evidence:** a second maintainer read-through, exact document links, and a recorded external-review plan. CI alone cannot close this gate.

## PR #37 — isolated HPKE interoperability experiment

**Disposition:** Keep isolated and draft-only; research evidence only. It cannot satisfy the final construction, forward-secrecy, service authentication, or response authentication gates.

Acceptance criteria:
- Remains outside the root workspace and default/production dependency graph.
- Exact candidate crate versions, features, Cargo.lock, vector file commit/hash, reference implementation commit/hash, and build provenance are reproducible.
- Candidate result is reported as 11/13 supported vectors; ML-KEM-512 and X448 are explicitly unsupported by the pinned candidate API. The reference verifier's 13/13 result is not attributed to the candidate.
- Claims are limited to the exact pinned vectors and suites; no full draft-05 conformance or broad interoperability claim.
- Base mode is explicitly unauthenticated. No claim of client/service authentication, authenticated service-key distribution, forward secrecy, replay protection, or response authentication.
- Altered AAD/info/ciphertext and wrong-key/suite/context failure tests remain covered; vector methodology and deterministic outputs are independently reviewed.
- No production wire format, API, dependency, or behavior is introduced. Research results cannot override the PR #36 forward-secrecy decision.

**Required evidence:** latest locked CI run on the current PR head, committed lockfile and exact vector manifest, plus independent cryptographic review of test methodology before treating the research as accepted evidence.

## Review result template

For each criterion, record **PASS** only with a path, line/section, test name, or immutable CI run proving it. Use **FAIL** for a contradiction or missing required artifact; use **OPEN** when an external decision or review is required. Do not convert OPEN to PASS because CI is green.

| PR | Current review state | Blocking items |
|---|---|---|
| #35 | OPEN | Reconcile assessment with Sections 12–13 and avoid describing HPKE as final direction |
| #36 | OPEN | Complete owner topology confirmation, signature profile/trust operations, independent review |
| #37 | OPEN / research-only | Current-head locked reproducibility, precise 11/13 claim, no protocol/security claims, independent methodology review |

No PR is approved or merged by this checklist.