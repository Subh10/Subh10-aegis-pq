# AEGIS-PQ API Protocol — Independent Review Package

**Status:** reviewer briefing material; not a completed review, protocol approval, or implementation authorization.

## Purpose

Request an independent pre-implementation review of the proposed AEGIS-PQ synchronous API communication profile. The intended property is application-layer confidentiality and integrity between a client and its destination service even when TLS-terminating intermediaries are not trusted with protected plaintext. TLS 1.3 remains mandatory on every network hop.

This package is intended to help a qualified reviewer assess the complete design, identify blocking flaws, and define what must change before implementation.

## Documents in scope

Review these documents together, not as isolated primitive designs:

1. [Protocol v1 requirements](../protocol/PROTOCOL_V1_DESIGN_REQUIREMENTS.md) — PR #7.
2. [API communication profile](../protocol/API_COMMUNICATION_PROFILE.md) — PR #8.
3. [API identity and recipient-key design](../protocol/API_KEY_IDENTITY_DESIGN.md) — PR #9.
4. [API session and key-schedule design](../protocol/API_SESSION_AND_KEY_SCHEDULE_DESIGN.md) — PR #10.
5. [API message framing design](../protocol/API_MESSAGE_FRAMING_DESIGN.md) — PR #11.
6. [Consolidated threat model and review checklist](API_PROTOCOL_THREAT_MODEL_AND_REVIEW_CHECKLIST.md) — PR #12.

Record all commit SHAs reviewed.

## Review questions

### Identity and key authenticity
- Is the proposed service identity to recipient-KEM-key binding adequate?
- Are tenant, environment, deployment, key version, validity, rotation, revocation, and rollback handled?
- Is client authentication correctly separated from recipient-key possession and application authorization?
- Are trust-anchor and signing-authority compromise consequences explicit?

### Handshake and key schedule
- Is the handshake based on an established, reviewed construction suitable for the stated threat model?
- Are roles, identities, capabilities, suite selection, and ephemeral values bound into a canonical transcript?
- Are downgrade, reflection, cross-protocol, and transcript-splicing attacks addressed?
- Are directional and purpose-separated keys, key confirmation, nonce use, key limits, and erasure claims justified?
- What forward-secrecy properties, if any, are actually provided under static and ephemeral recipient-key compromise?

### Messages and application semantics
- Are all semantically relevant request and response fields authenticated?
- Are HTTP normalization, proxy rewriting, duplicate headers, path/authority canonicalization, and content-type handling unambiguous?
- Are responses bound to the correct request, session, direction, and identity?
- Is replay protection durable and concurrency-safe across retries, restarts, failover, and rollback?
- Is idempotency atomic with business side effects?

### Implementation and deployment
- Are parser bounds, error behavior, logging, telemetry, rate controls, WAF compatibility, and resource-exhaustion controls sufficient?
- What negative tests, fuzzing, independent implementations, and interoperability evidence are required?
- Are the proposed primitive choices and their composition appropriate, or should the design adopt an established higher-level protocol?

## Candidate primitives — not a finalized protocol

The repository contains experimental ML-KEM-768, HKDF-SHA-256, and AES-256-GCM-SIV integrations. These are primitive-level work only. Their presence does not establish a secure handshake, authenticated key distribution, a canonical transcript, a complete key schedule, replay safety, or end-to-end post-quantum security.

The reviewer should assess the composition and protocol construction independently. No bespoke cryptographic construction should be accepted merely because its components have passing unit tests.

## Requested reviewer qualifications

The review should be conducted by a person or team with demonstrated expertise in applied cryptography and secure protocol design, including key establishment, authenticated encryption, transcript binding, and protocol state-machine analysis. A general code review or automated scanner is not a substitute.

## Required review report

Please record:
- Reviewer identity, relevant expertise, and any conflicts of interest.
- Exact commit SHAs and document versions reviewed.
- Threat model and assumptions accepted, rejected, or missing.
- Findings with severity, rationale, affected document/section, and reproducible evidence where possible.
- Required changes, retest criteria, and unresolved risks.
- Explicit exclusions: source code, implementation, deployment, formal verification, certification, or other areas not reviewed.
- Review date and final disposition: approved for next design stage, changes required, or rejected.

A review of the documents alone is a design review, not an implementation audit or certification.

## Implementation gate

Do not finalize the handshake, wire format, or production protocol until critical findings are resolved and the selected construction has been documented with explicit security properties. After design approval, require at least two independent implementations to interoperate, including negative tests, before making interoperability claims.

## Current evidence boundary

The current state is design-stage requirements plus experimental primitive integrations. No independent protocol review, end-to-end security assessment, FIPS validation, certification, formal verification, side-channel assessment, or production-readiness determination is claimed.
