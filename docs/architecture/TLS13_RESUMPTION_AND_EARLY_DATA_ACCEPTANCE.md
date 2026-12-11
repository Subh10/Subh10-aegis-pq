# TLS 1.3 Resumption and Early-Data Acceptance Policy

**Status:** Proposed security acceptance profile; not an implementation or production approval.

## Scope

This document defines the minimum policy and evidence required before AEGIS-PQ permits TLS 1.3 session resumption on privileged workload channels. It applies to SaaS, dedicated single-tenant, private-cloud, and customer-managed sovereign deployments. A deployment may choose the stricter option of disabling resumption entirely.

## Normative policy

1. **0-RTT / early data is disabled.** Clients must not send early data. Servers and gateways must reject early data for every AEGIS-PQ endpoint, especially authentication, authorization, policy changes, tool execution, provider dispatch, credential operations, and administrative actions. No consequential operation may execute from early data.
2. **PSK-DHE only, when provably enforced.** Resumption is permitted only when the negotiated TLS 1.3 resumption mode includes fresh (EC)DHE, and the implementation exposes sufficient evidence to assert the negotiated mode. PSK-only resumption is prohibited on privileged channels. If the selected TLS stack or gateway cannot enforce and test this distinction, disable resumption on those channels.
3. **Re-authorize every request.** A resumed TLS session is not a durable authorization grant. Each request must independently bind to the currently authenticated workload principal, tenant, operation, resource, and current authorization state. Revocation and policy changes must take effect according to a documented, tested freshness bound; session resumption must not bypass them.
4. **Ticket-key isolation.** Ticket-protection keys must not be shared across tenants, environments, or independent sovereign customer deployments. Ticket keys must be protected, rotated, access-controlled, and excluded from logs and diagnostic output. Key compromise must trigger invalidation/rotation and a documented recovery procedure.
5. **Bounded ticket lifetime.** Ticket lifetime must be explicitly configured and tested. A numeric value is intentionally not selected here: it must be derived from the deployment's credential lifetime, revocation/freshness objective, operational rotation capability, and threat model. The deployment profile must publish the selected maximum lifetime and demonstrate enforcement.
6. **No authorization by ticket alone.** A ticket or PSK proves continuity of a prior TLS session under the TLS protocol; it does not independently establish current tenant membership, current grant validity, or permission to execute an action.
7. **Fail closed.** Unsupported configuration, unknown negotiated resumption mode, unavailable ticket-key state, failed rotation, or inability to enforce early-data rejection disables resumption or rejects the privileged connection. No downgrade to PSK-only or early data is allowed.

## Required automated tests

- Client early-data attempt is rejected and no application handler is invoked.
- Server advertises/accepts no early data for the privileged listener.
- Resumption succeeds only with PSK-DHE when enabled; a PSK-only attempt is rejected or resumption is disabled.
- A full handshake remains available when resumption is disabled.
- Revoked workload identity / principal binding is denied on a resumed connection.
- Revoked or expired authorization grant is denied on a resumed connection.
- Tenant A ticket cannot resume in tenant B; staging ticket cannot resume in production; one sovereign customer cannot resume another customer's session.
- Expired ticket is rejected.
- Ticket-key rotation invalidates tickets according to the documented overlap policy.
- Emergency ticket-key invalidation is effective across all serving instances.
- Restart and failover do not silently restore retired ticket keys or widen ticket lifetime.
- Telemetry records negotiated mode and policy outcome without logging ticket contents, PSKs, or key material.

## Required runtime evidence

CI tests against the pinned TLS library are necessary but insufficient. Before production approval, capture evidence from the actual gateway and destination path:

- Exact gateway, TLS library, and build versions / immutable image digests.
- Redacted effective configuration and a network-path diagram identifying every TLS termination point.
- Negotiated handshake details proving PSK-DHE (or proof that resumption is disabled).
- Negative evidence for 0-RTT and PSK-only.
- Ticket-key storage, rotation, isolation, expiry, and emergency invalidation behavior.
- Revocation and authorization-freshness tests over resumed sessions.
- Restart/failover behavior and packet-level captures from deployed interfaces.
- Independent review of the implementation and operational controls.

## Deployment profile fields that remain open

Each deployment must explicitly record:
- TLS library and exact version/build.
- Whether resumption is disabled or enabled with PSK-DHE only.
- Maximum ticket lifetime and allowed key-overlap interval.
- Ticket-key storage, rotation cadence, isolation boundary, and emergency invalidation mechanism.
- Maximum authorization/revocation freshness interval.
- How early-data rejection and negotiated key-exchange mode are observed and tested.

Do not copy numeric values from another deployment without validating the local threat model and operations.

## Acceptance boundary

Passing a local unit test or loopback harness does not establish production security. No production approval follows from this proposal. The policy requires implementation, tests, deployment-specific configuration, actual-path runtime evidence, and independent security review.