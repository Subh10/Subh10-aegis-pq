# Architecture

## Goals

AEGIS-PQ is a Rust-first platform for adopting standardized post-quantum cryptography (PQC) in applications and enterprise trust systems. The architecture separates stable application-facing APIs, enterprise integrations, and experimental research.

## Workspace boundaries

- `aegis-pq-core`: stable abstractions and, in future milestones, carefully selected integrations with reviewed cryptographic implementations.
- `aegis-pq-trust`: certificate lifecycle, identity, PKI, and HSM/KMS integration boundaries.
- `aegis-pq-research`: experiments, benchmarks, and reproducible research. It is not a production dependency.

## Algorithm policy

The initial standards roadmap evaluates NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), and FIPS 205 (SLH-DSA). The project will prefer mature, independently reviewed implementations and will document exact versions, parameter sets, interoperability constraints, and platform support before exposing APIs.

No algorithm is currently implemented by this scaffold. No cryptographic security or compliance claim is made.

## Design requirements

1. Explicit algorithm and parameter-set identifiers; no silent negotiation downgrade.
2. Versioned, documented serialization and protocol formats.
3. Clear separation between key encapsulation, signatures, key lifecycle, and application policy.
4. Secure defaults and fail-closed behavior for unsupported algorithms or malformed inputs.
5. Dependency provenance, reproducible builds where practical, and a documented update process.
6. Side-channel, memory-safety, randomness, and error-oracle considerations in design reviews.

## Future integration layers

The Trust crate may integrate with external KMS/HSM providers and certificate authorities. Provider-specific adapters must not weaken algorithm policy or imply that an HSM makes an unsupported algorithm secure.

## Release gates

Before any production release: threat-model review, dependency audit, interoperability vectors, fuzzing, negative testing, performance characterization, API review, and independent cryptographic assessment appropriate to the change.
