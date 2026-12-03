# AEGIS-PQ

**A post-quantum cryptography platform for application developers and enterprises.**

AEGIS-PQ is an early-stage, Rust-first project exploring a production-oriented platform for post-quantum cryptography (PQC), enterprise trust infrastructure, and cryptographic research.

> **Security status:** This repository is an initial scaffold, not a production cryptographic implementation. It does not currently provide validated encryption, signatures, key management, or PKI. Do not use it to protect real data.

## Project pillars

- **AEGIS-PQ Core** — developer-facing cryptographic APIs and standardized post-quantum algorithms.
- **AEGIS-PQ Trust** — certificate and identity workflows, enterprise PKI integration, and HSM/KMS interfaces.
- **AEGIS Research Lab** — experimental algorithms, benchmarks, and reproducible research kept separate from production paths.

## Cryptographic direction

The initial standards roadmap prioritizes NIST-standardized algorithms:

- **ML-KEM** (FIPS 203) for key encapsulation.
- **ML-DSA** (FIPS 204) for digital signatures.
- **SLH-DSA** (FIPS 205) for hash-based digital signatures.

Algorithm selection, parameter sets, implementation dependencies, and interoperability profiles must be reviewed before implementation. Experimental algorithms must never be enabled in production by default.

## Repository status

Current milestone: **v0.1.0 — foundation and architecture**

The first milestone establishes repository structure, engineering policy, threat-model documentation, and CI. Subsequent milestones will add carefully reviewed implementations and interoperability tests.

## Development principles

1. Prefer standardized, independently reviewed cryptographic implementations over bespoke primitives.
2. Keep research code isolated from production APIs and release artifacts.
3. Make security claims only when supported by evidence and clearly stated assumptions.
4. Treat constant-time behavior, memory handling, randomness, side channels, and dependency provenance as first-class concerns.
5. Passing tests is necessary but does not establish cryptographic security.

## Planned workspace

```text
crates/
  aegis-pq-core/       # Stable developer-facing abstractions
  aegis-pq-trust/      # PKI and enterprise trust integrations
  aegis-pq-research/   # Experimental work; never a production dependency
docs/
  architecture.md
  threat-model.md
  roadmap.md
```

## Getting started

The workspace is being established. Once the initial Rust crates land, build and test with:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Contributing

Please read [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md), and the architecture and threat-model documents before proposing cryptographic changes.

## License

Apache-2.0. See [LICENSE](LICENSE).
