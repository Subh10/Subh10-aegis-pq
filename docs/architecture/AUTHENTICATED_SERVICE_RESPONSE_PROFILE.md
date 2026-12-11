# Authenticated Service Response Profile

**Status:** Proposed protocol acceptance profile. Not an implementation, cryptographic approval, or production authorization.

## Purpose

AEGIS-PQ must distinguish semantic correlation of a response to a request from cryptographic authentication of the service that produced the response. Matching request IDs, principal names, operation names, resource names, digests, status fields, or timestamps is not cryptographic authentication by itself.

The existing experimental response-binding verifier checks semantic fields only. It must not be treated as an authenticator or as evidence that a response came from the intended service.

## Profile A — synchronous response on the original authenticated TLS channel

For a synchronous request/response that remains on the same live TLS connection:

1. Authenticate the TLS peer using the configured trust domain and exact expected service identity. Do not use trust-on-first-use, common-name fallback, wildcard identity matching, or model-supplied identity.
2. Bind the request to the authenticated client/workload principal and server identity established by that TLS connection.
3. Bind the response semantically to the original request using at least: request ID, tenant ID, authenticated principal, operation, resource, canonical request digest, and terminal outcome.
4. Accept the response only while it is received on the same authenticated channel and within the request's bounded lifetime. A copied response received on another connection or from an untrusted transport is not authenticated by this profile.
5. Re-check current authorization and revocation state at the point where the result is consumed. TLS peer authentication does not grant permission to perform the requested operation.
6. If the TLS connection is resumed, apply the separately approved resumption policy. A resumed connection does not bypass identity, tenant, request-binding, or authorization checks.

A future implementation may use a TLS exporter/channel-binding value to bind application protocol context to the established channel, but only after selecting a standards-defined exporter label and context construction, verifying the chosen TLS library's API and semantics, and obtaining independent protocol review. Do not invent a custom exporter label or home-grown MAC/signature construction.

## Profile B — detached, queued, persisted, or forwarded response

A response that leaves the original authenticated TLS channel must carry an independently verifiable authenticated envelope. TLS protection on the original connection does not authenticate a later copy after it has been persisted, queued, forwarded, or retrieved through another channel.

COSE_Sign1 is the preferred candidate for evaluation; JWS is an alternative. Neither format, algorithm, canonical payload encoding, or key profile is selected by this document. Selection requires interoperability evidence and independent cryptographic review.

Before any detached response can be trusted, its profile must specify and test:

- Canonical payload encoding and exact signed bytes.
- Issuer/service identity and audience/recipient binding.
- Tenant, request ID, authenticated principal, operation, resource, canonical request digest, and terminal outcome.
- Unique response identifier and replay/duplicate handling.
- Issuer key type, approved algorithm, key identifiers, trust roots, key distribution, rotation, revocation, compromise response, and customer-managed sovereign trust.
- Issued-at and expiry semantics, clock-skew bounds, and stale-response rejection.
- Parser hardening, critical-header handling, algorithm allowlists, and rejection of algorithm/key confusion.
- Signature verification before any response field is acted upon.
- Evidence that unsigned or incorrectly signed responses fail closed.

Do not accept an envelope merely because its JSON fields match an expected request.

## Required negative tests

- Correct semantic fields but no cryptographic authentication are rejected outside the original TLS channel.
- Wrong TLS server identity is rejected.
- Response from a different authenticated service identity is rejected.
- Cross-tenant response substitution is rejected.
- Wrong request ID, principal, operation, resource, or request digest is rejected.
- Duplicate, replayed, expired, or stale response is rejected according to the selected profile.
- Detached response with missing, malformed, untrusted, revoked, or wrong-audience signature is rejected.
- Key rotation and emergency revocation invalidate responses according to the documented trust policy.
- TLS resumption does not bypass current authorization or revocation checks.

## Implementation and acceptance gates

- Select whether the first supported response path is synchronous-only or includes detached responses.
- Pin the TLS implementation and establish the actual peer identity/trust validation path.
- If using channel binding, specify and independently review the exporter construction before implementation.
- If using detached responses, select a standard envelope profile and complete key lifecycle design before implementation.
- Add positive and negative integration tests, including cross-tenant and replay tests.
- Validate on the actual gateway and service topology; loopback tests alone are insufficient.
- Obtain independent protocol/cryptographic review and record findings and remediation.

## Explicit non-claims

This document does not authenticate responses, approve a signature algorithm, select COSE/JWS, establish production PKI, or authorize production deployment. The existing semantic response verifier remains correlation-only until a reviewed cryptographic profile is implemented and tested.

## Initial implementation scope decision

The first AEGIS-PQ response path is **synchronous-only on the original authenticated TLS connection**. Detached, queued, persisted, and forwarded response envelopes are out of the first implementation scope. This avoids selecting a signature envelope and key profile before interoperability and independent review are available. Any future detached-response feature must return through a separate protocol decision and acceptance review.

This scope decision does not mean the current harness already provides authenticated responses. Before synchronous response authentication can be implemented or claimed, the following gaps must be closed:

- The experimental `ResponseVerifier` checks semantic correspondence only; its source explicitly states that it does not authenticate a signature or prove who created the response.
- The current TLS 1.3 resumption smoke test configures no client authentication. It demonstrates a resumed handshake, but does not establish an mTLS workload identity on a resumed connection.
- The current resumption test asserts `HandshakeKind::Resumed`; it does not independently establish that the resumed handshake negotiated PSK-DHE rather than PSK-only. The resumption policy requires PSK-DHE and prohibits PSK-only.
- The existing workload identity mapping accepts DNS SAN strings that are described as already validated; it does not itself parse certificates, validate certificate chains, or authenticate the TLS peer.
- The production gateway topology, service certificate issuance/trust lifecycle, and real deployment path remain unverified.

Therefore, implementation order is: (1) close and test the TLS peer identity and mTLS resumption acceptance gaps, (2) establish the supported TLS channel-binding/exporter API and reviewed context construction if channel binding is required, (3) implement response binding only on that authenticated channel, and (4) add fail-closed negative integration tests. If the chosen TLS stack cannot expose and test the required channel binding, keep the feature disabled rather than substituting an ad hoc MAC or signature.

## First-scope acceptance tests

- Request and response use one authenticated TLS connection with the exact expected server identity.
- Client/workload identity is authenticated from the certificate chain and exact registered SAN; tenant and principal are derived server-side.
- A response received over another connection or detached transport is rejected by this synchronous-only profile.
- The response binds tenant, request ID, principal, operation, resource, canonical request digest, and terminal outcome.
- Authorization and revocation are re-evaluated when the result is consumed.
- A resumed connection is accepted only after the separate resumption gates prove mTLS identity continuity and PSK-DHE; otherwise use a full handshake or fail closed.
- No 0-RTT application data is accepted.
- Cross-tenant substitution, wrong peer identity, stale response, duplicate terminal outcome, and mismatched request fields fail closed.
