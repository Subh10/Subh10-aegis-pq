# HAProxy L4 TCP Reference Gateway (Candidate)

## Status and scope

This document defines a **reference candidate** for opaque TCP forwarding in AEGIS-PQ. It is not a production deployment, a selected hosting platform, or evidence that any live network path is opaque. The exact HAProxy release must be pinned and tested before deployment.

The intended security boundary is:

```text
Client
  | TLS 1.3 session (end-to-end)
  v
HAProxy listener (TCP mode; forwards bytes only)
  | same TLS byte stream; no TLS termination/re-encryption
  v
Destination service (TLS terminates here)
  - validates certificate chain and exact peer/server identity
  - authenticates workload identity
  - enforces tenant, operation, resource and grant authorization
```

If the actual production topology terminates TLS at a load balancer, ingress, service mesh sidecar, CDN, WAF, or cloud proxy before the destination service, it is **not** this opaque pass-through design. Document that as a different trust boundary and obtain a separate protocol/security review.

## Minimal configuration shape

The following is an illustrative configuration skeleton, not a deployable production configuration. Replace the example addresses, listener, timeouts and resource limits for the target environment; pin the HAProxy package/container by an immutable version and digest.

```haproxy
global
    log stdout format raw local0
    maxconn 4096

defaults
    log global
    mode tcp
    option tcplog
    timeout connect 5s
    timeout client  1m
    timeout server  1m

frontend aegis_tls_passthrough
    bind :443
    mode tcp
    option tcplog
    default_backend aegis_destination

backend aegis_destination
    mode tcp
    server destination 10.0.0.20:443 check
```

Properties deliberately absent:
- No `ssl` on the listener or backend server line.
- No `mode http`, HTTP request/response inspection, header insertion, or header-based identity.
- No PROXY protocol (`send-proxy`, `send-proxy-v2`, or `accept-proxy`).
- No TLS certificate/key configured on HAProxy.
- No TLS termination followed by a second TLS connection.

This skeleton does not define production-grade health checks, HA, access control, DDoS protection, observability, or platform-specific network policy. Those must be added without changing the opaque TLS boundary and reviewed independently.

## Non-negotiable protocol constraints

1. Destination service terminates TLS and validates the complete trust chain plus the exact expected peer/server identity. No TOFU, wildcard, CN fallback, or source-IP identity.
2. TLS 1.3 only for the approved privileged profile; hybrid X25519MLKEM768 where negotiated and verified; no classical fallback.
3. 0-RTT early data is disabled for all consequential operations.
4. PSK-DHE resumption is permitted only if policy and tests prove it; PSK-only resumption is prohibited. If the deployment cannot enforce this, disable resumption on privileged channels.
5. mTLS identity remains bound to the authenticated TLS channel. Authorization, tenant scope, grant version, and revocation/freshness are checked per request.
6. No forwarded header, source address, gateway log field, or model output is an authorization authority.
7. Gateway health checks must not be confused with end-to-end TLS identity or application authorization checks.

## Acceptance test plan

Run these tests on the exact deployed topology, not only against a local process:

| ID | Test | Required result |
|---|---|---|
| GW-01 | Capture traffic on client-facing and backend-facing links | TLS payload is forwarded; no plaintext application data appears at gateway |
| GW-02 | Inspect listener and backend runtime configuration | TCP mode only; no TLS certificate/key or TLS termination configured |
| GW-03 | Attempt HTTP-mode/header inspection configuration | CI/config policy rejects it or security test detects the prohibited mode |
| GW-04 | Send spoofed identity/tenant headers | Destination ignores them; authorization derives from authenticated identity and server-side tenant context |
| GW-05 | Attempt PROXY protocol injection | Rejected/not interpreted as identity; protocol is disabled on this path |
| GW-06 | Present an untrusted or wrong-identity destination certificate | Client fails closed |
| GW-07 | Present invalid/untrusted client workload identity | Destination rejects the connection |
| GW-08 | Attempt TLS 1.2 and classical-only negotiation | Privileged profile fails closed |
| GW-09 | Attempt 0-RTT early data | Rejected/disabled; no consequential operation executes |
| GW-10 | Exercise resumption | PSK-DHE only under approved policy; otherwise no resumption; ticket expiry/rotation/isolation verified |
| GW-11 | Revoke workload identity/grant during session | Subsequent consequential request is denied according to the documented freshness/revocation bound |
| GW-12 | Backend unavailable, timeout, HA failover and restart | Fail closed; no downgrade, alternate identity, or unintended destination |
| GW-13 | Cross-tenant and cross-environment ticket/config tests | No key, session, secret, cache, or authorization state is shared across prohibited boundaries |
| GW-14 | Audit review | Events identify authenticated principal, tenant, destination, decision and correlation ID without logging secrets or TLS plaintext |

For packet evidence, record capture points, timestamps, interface direction, test payload markers, and hashes of the evidence bundle. A packet capture alone does not prove certificate validation or authorization; pair it with endpoint logs and negative tests.

## Deployment evidence required

Before production acceptance, attach:
- Exact HAProxy version, build options, immutable image/package digest, and configuration hash.
- Redacted network diagram and all TLS termination points from client to destination.
- Listener/backend configuration and firewall/security-group rules.
- Packet-level evidence for opaque forwarding.
- TLS negotiated version/group and certificate-validation evidence from both endpoints.
- Resumption, ticket-key lifecycle, 0-RTT, revocation, failover and negative-test results.
- Operational ownership, patching cadence, monitoring, incident response and rollback procedure.
- Independent protocol/cryptographic review and explicit maintainer acceptance.

## Deployment portability

HAProxy is the first reference candidate, not a mandatory product dependency. Customer-managed environments may use another L4 TCP gateway only after demonstrating equivalent behavior against this acceptance suite. Cloud load balancers, ingress controllers, service meshes, WAFs and TLS-terminating proxies must be evaluated as distinct trust-boundary designs; do not assume they preserve end-to-end TLS.

## Current decision

- Reference candidate: HAProxy L4 TCP mode.
- Production gateway product/version: not pinned.
- Hosting environment and actual topology: not selected/verified.
- Production packet-level evidence: absent.
- Independent review: pending.
- Production approval: not granted.
