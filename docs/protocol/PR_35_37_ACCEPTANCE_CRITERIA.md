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

## Maintainer evidence review snapshot (2026-12-10)

This snapshot records a documentation/evidence review of the current PR heads. **PASS means only that the stated repository artifact or CI evidence satisfies that bounded criterion; it is not cryptographic approval.** Any criterion requiring owner deployment evidence or independent review remains OPEN.

### PR #35 — construction assessment

| Criterion | Result | Evidence / reason |
|---|---|---|
| No custom handshake or production protocol implementation | PASS | PR changes documentation only; one added assessment document. |
| Correctly distinguishes ML-KEM encapsulation from authentication | PASS | Assessment Sections 2–5 and 9–13 explicitly separate KEM, identity, authorization, and response authentication. |
| Forward secrecy and static-recipient HPKE disposition | PASS | Sections 9–13 record mandatory forward secrecy and reject static-recipient HPKE as final. |
| Reference architecture aligned to opaque TLS pass-through | PASS after current update | Section 1 and Sections 4–5 now identify end-to-end TLS and explicitly state that a TLS-terminating intermediary can see plaintext. |
| No unsupported production/security claim | PASS | Document states no implementation authorization, independent review, or production-readiness claim. |
| Actual production gateway compatibility | OPEN | No production gateway integration evidence; reference topology is a selected lab target only. |
| Certificate/signature lifecycle and independent protocol review | OPEN | Operational profile and qualified external review remain outstanding. |

Current PR head after alignment: `f89f643605ea17bbebe3f67022693f31676cb3c8`. The updated PR-head workflow runs 48612094252, 48612094094, 48612094051, and 48612094007 have now all completed successfully; the previously completed Marketplace Action and released-action install-smoke runs also passed. This closes the CI wait for this head, but does not constitute cryptographic review or production approval.

### PR #36 — controlling protocol decision record

Current PR head: `a5339531b4dd85f84c6615c92091f0ca149a2fd0`. The latest changes are documentation-only; no workflow run was returned for this head at review time.

| Criterion | Result | Evidence / reason |
|---|---|---|
| TLS 1.3 and mandatory forward secrecy | PASS as documented design constraints | Sections 9 and 14. |
| Opaque pass-through selected as reference architecture, not falsely claimed as production topology | PASS after current update | Sections 3–4 and 11 distinguish reference/lab decision from unconfirmed production topology. |
| Service identity, client authentication and ML-KEM limitations | PASS as design requirements | Section 12.1. |
| Authenticated future key-package contract | PASS as design requirements only | Section 12.2; no package format or signer profile is implemented/selected. |
| Live-channel vs detached response authentication | PASS as design requirements only | Section 13; detached signature profile remains unselected. |
| Durable replay/idempotency and authorization separated from cryptographic channel | PASS as design requirements | Sections 13.3–14. |
| Actual production topology and gateway compatibility | OPEN | Requires owner/environment confirmation and real gateway test. |
| Certificate authority, trust-root, revocation, PQ signature migration and detached signature profile | OPEN | No production operational or signature profile selected. |
| Independent cryptographic/protocol review | OPEN | Mandatory before production implementation or approval. |

### PR #37 — isolated HPKE experiment

Current PR head: `efcf65d222a12534f8834086a4a153cad7d51938`. All seven associated workflow runs completed successfully, including the experimental HPKE candidate and separate reference-verifier jobs.

| Criterion | Result | Evidence / reason |
|---|---|---|
| Experiment outside root workspace/default production dependency graph | PASS | Standalone manifest declares its own workspace; all experiment files remain under `experiments/hpke-interop-smoke/`. |
| Exact candidate versions and locked CI | PASS | `Cargo.toml`, committed `Cargo.lock`, CI uses `cargo test --locked`; latest PR-head workflow run 48610364048 passed both candidate and reference jobs. |
| Accurate candidate vector scope | PASS | Manifest records 11/13 candidate vectors; ML-KEM-512 and X448 are unsupported by the pinned candidate API. |
| Reference result kept separate from candidate result | PASS | Reference verifier's 13/13 is explicitly attributed only to the separate reference implementation. |
| No authentication/forward-secrecy/production claim | PASS | README explicitly says base mode is unauthenticated and experiment does not establish forward secrecy, service-key auth, response auth, replay or production protocol. |
| Independent methodology review | OPEN | CI/vector matching is not an external cryptographic review. |
| Promote experiment into selected AEGIS-PQ protocol | FAIL / NOT PERMITTED | It is static-recipient HPKE research and cannot meet the mandatory forward-secrecy requirement as the final construction. |

### Overall disposition

- **Documentation alignment:** PASS after the current PR #35 and #36 edits.
- **PR #37 research evidence:** PASS within the narrow, pinned-vector scope; unsupported suites remain unsupported.
- **Production protocol acceptance:** OPEN.
- **Independent cryptographic/protocol review:** OPEN and mandatory.
- **CI:** PR #35 updated head checks now pass; PR #37's seven associated checks pass; PR #36's latest docs-only head has no returned workflow run.
- **Merge authorization:** none. Keep PRs #35–#37 draft-only until the OPEN gates and independent-review requirement are resolved.



## Provider-neutral identity lifecycle gate update (2026-12-11)

PR #36 Section 15 now records provider-neutral requirements for workload identity and certificate lifecycle. The provider remains **OPEN / NOT SELECTED**; no assumption is made that the deployment uses SPIFFE/SPIRE, a cloud private CA, or internal PKI.

For PR #36 acceptance, keep the following OPEN until owner/deployment evidence exists:

- Identify the authoritative workload identity provider or explicitly selected alternative, trust roots, service identity format, and certificate-to-principal mapping.
- Define issuance, private-key custody, renewal, expiry, rotation overlap, retirement, and trusted-clock behavior.
- Select and test revocation/emergency disablement, including propagation bounds across replicas and behavior with stale/unavailable status.
- Define mTLS client identity requirements or a separately reviewed application credential binding.
- Run representative deployment tests for wrong identity/issuer, expiry, rotation, revocation propagation, emergency disablement, provider outage, and cross-environment substitution.

Local trust-store snapshot tests do not close live revocation or distributed propagation gates. This documentation update is not production approval and does not authorize merging PR #36 or any related PR. Independent cryptographic/protocol review remains mandatory.


## Detached-response authentication gate update (2026-12-11)

PR #36 Section 16 now separates same-channel TLS response protection from detached/asynchronous response authentication. The detached profile remains **OPEN / NOT SELECTED**.

Acceptance gates still open:

- Compare COSE_Sign1 and JWS against the actual client/server ecosystem, serialization/canonicalization behavior, detached-payload needs, key-discovery model, interoperability, and PQ-signature migration requirements.
- Define a versioned signed payload binding service issuer, audience, freshness, response ID, request ID/digest, tenant/principal, operation/resource, terminal status, result digest, and content/schema type.
- Define authenticated signing-key distribution, algorithm allowlist, verification policy, rotation/retirement, compromise disablement, and historical verification.
- Test malformed/ambiguous encodings, algorithm confusion, wrong issuer/audience/identity, altered payloads, expiry/clock skew, replay, key rotation, and independent implementation interoperability.
- Keep same-channel synchronous response validation distinct: TLS channel authentication plus application request binding is not a portable detached signature.
- Do not select a signature algorithm or implement a proprietary envelope before standards and independent review.

The existing in-memory response verifier remains test-only semantic correspondence; it is not cryptographic signature verification. No production implementation or merge authorization is granted. Independent cryptographic/protocol review remains mandatory.

## Owner confirmation update (2026-12-11)

The owner has agreed to opaque TLS pass-through as the AEGIS-PQ reference architecture. This closes the owner-choice question for the **reference architecture only**. It does not establish that the actual production gateway supports pass-through. The actual gateway/ingress topology, endpoint TLS stacks, and real-path compatibility test remain OPEN. A TLS-terminating L7 intermediary remains a separate plaintext trust boundary; backend re-encryption is not equivalent to end-to-end client-to-destination confidentiality. Independent cryptographic/protocol review remains mandatory, and no PR merge or production approval is authorized by this update.

## Proposed gateway candidate update (2026-12-11)

The owner has agreed to opaque TLS pass-through as the reference architecture and has asked for a gateway recommendation. **HAProxy Layer 4 `mode tcp` is recommended as the first lab candidate**, using a single-destination byte-stream forwarding profile. This is not a production platform selection and has not been runtime-tested. PR #38 now contains the candidate configuration template and test plan at `experiments/rustls-hybrid-tls13/haproxy/README.md`.

The candidate must not terminate TLS, hold the destination endpoint's private key, use HTTP mode for the protected connection, or re-encrypt to the backend. The client and destination remain the TLS endpoints. The exact HAProxy version/digest, endpoint hybrid negotiation, certificate identity, traffic pass-through, negative cases, and reproducible CI evidence are all OPEN. Actual production gateway compatibility and independent cryptographic/protocol review also remain OPEN.
