# Roadmap

## v0.1.0 — Foundation

- [x] Establish Rust workspace and crate boundaries.
- [x] Document project scope, preliminary threat model, and security policy.
- [ ] Add CI and baseline formatting, lint, and test checks.
- [ ] Add dependency and license review automation.

## v0.2.0 — Standards-based integration evaluation

- [x] Add an ML-KEM (FIPS 203) candidate evaluation plan; no dependency or cryptographic implementation added yet.


- [ ] Evaluate maintained Rust implementations for ML-KEM, ML-DSA, and SLH-DSA.
- [ ] Record implementation provenance, supported parameter sets, platform constraints, and known limitations.
- [ ] Add published test vectors and interoperability tests for selected dependencies.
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
