# Roadmap

## v0.1.0 — Foundation

- [x] Establish Rust workspace and crate boundaries.
- [x] Document project scope, preliminary threat model, and security policy.
- [x] Add CI and baseline formatting, lint, and test checks.
- [ ] Add dependency and license review automation.

## v0.2.0 — Standards-based integration evaluation

- [x] Add opt-in RustCrypto ML-KEM-768 evaluation integration and pinned NIST FIPS 203 vector tests.
- [x] Pass 80 pinned ML-KEM-768 NIST test cases across key generation, encapsulation, decapsulation, and key checks.
- [x] Pass independent OpenSSL 3.5.10 byte-for-byte comparison for 25 encapsulation and 10 decapsulation vectors.
- [ ] Add bounded fuzzing and malformed-input boundary tests; no public byte-parsing API exists yet.


- [x] Evaluate a maintained Rust implementation for ML-KEM-768; ML-DSA and SLH-DSA evaluations remain open.
- [ ] Record implementation provenance, supported parameter sets, platform constraints, and known limitations.
- [x] Add pinned NIST ML-KEM-768 vectors and OpenSSL interoperability tests for the selected ML-KEM dependency.
- [ ] Review API and serialization design before stabilizing public interfaces.

## v0.3.0 — Developer preview

- [ ] Implement narrowly scoped wrappers around selected reviewed dependencies.
- [ ] Add fuzzing, malformed-input, and negative tests.
- [ ] Publish examples with explicit limitations and no production-readiness claims.

## v1.0.0 — Production consideration

- [ ] Independent security review and remediation.
- [ ] Documented support policy, compatibility guarantees, and release process.
- [ ] Reproducible release artifacts and software bill of materials.
- [ ] Production readiness decision based on evidence, not test status alone.

Dates and scope may change based on review findings and upstream standards or implementation changes.
