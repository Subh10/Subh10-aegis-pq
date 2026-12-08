# AEGIS-PQ Integrate: ML-KEM-768 API design

Status: first feature-gated API increment; under review  
Feature gate: `ml-kem-api` (opt-in; default features remain empty)  
Backend: RustCrypto `ml-kem = 0.3.4`, pinned in the core crate

## Goal

Evolve the existing ML-KEM-768 evaluation spike into a deliberately scoped library interface without implying that it is production-ready. Keep the Discover CLI and Marketplace Action independent of cryptographic execution.

## Current implementation

The initial API exposes key generation, encapsulation, and decapsulation through aliases of the pinned backend's key, ciphertext, and shared-key types. This is a provisional thin API, **not** an opaque wrapper abstraction. Backend traits and type behavior remain visible to callers. A future revision must decide whether to introduce wrapper types after reviewing the backend's guarantees and the compatibility cost.

The feature is opt-in. The existing `ml-kem-eval` feature depends on `ml-kem-api` so the evaluation and vector tracks continue to use the same backend.

## Non-goals for this increment

- No general-purpose encryption or decryption API.
- No network protocol, TLS, certificate, PKI, HSM, or KMS integration.
- No custom cryptographic primitives or hand-written cryptographic code.
- No claim of FIPS 140 validation, ACVP validation, certification, side-channel resistance, or independent security audit.
- No stable serialization format or long-term key-storage format.
- No automatic enablement of ML-KEM in default builds.

## API boundary and review requirements

1. **Key generation:** uses the pinned backend's key-generation path and its configured cryptographic randomness source.
2. **Encapsulation:** accepts a recipient public/encapsulation key and returns a ciphertext plus shared key material.
3. **Decapsulation:** accepts the matching private/decapsulation key and ciphertext. FIPS 203 implicit rejection means a returned shared secret is not an authenticity signal.
4. **Secret handling:** the current aliases expose backend types; do not describe them as opaque. Verify the exact zeroization behavior of the pinned backend and transitive dependencies. Applications remain responsible for key lifecycle, storage, and preventing secret disclosure.
5. **Serialization:** deliberately deferred until encoding sizes, canonical encoding behavior, validation, zeroization, and interoperability requirements have been reviewed. If added later, expose explicit encoded-key types rather than ad-hoc byte vectors.
6. **Errors:** the current backend operations do not introduce an application-level error abstraction. Do not invent malformed-ciphertext errors for implicit-rejection decapsulation. Review any future parsing or policy errors separately and ensure they do not leak secrets.
7. **Key derivation and encryption:** ML-KEM establishes shared key material; it does not encrypt application data. A protocol must use a reviewed KDF with appropriate context binding and an authenticated-encryption scheme. Protocol design is out of scope here.
8. **Feature policy:** retain opt-in gating. Default workspace builds must not enable the optional ML-KEM dependency.

The exact Rust type signatures are derived from the pinned `ml-kem` 0.3.4 API. Changes must be checked against that version's trait contracts, not copied from a different release.

## Existing evidence to preserve

- The current `ml_kem_eval::self_test` performs a local ML-KEM-768 round trip.
- The repository has a pinned sample-vector suite based on NIST ACVP-Server data.
- A separate OpenSSL harness checks covered deterministic encapsulation and decapsulation outputs.

These tests are useful evidence for their covered cases. They are not ACVP validation, FIPS 140 validation, a side-channel assessment, or a security audit.

## Acceptance criteria for this increment

- A documented, feature-gated API with its current backend-type exposure stated accurately.
- No project-added logging or formatting of secret material.
- Unit tests for key generation, encapsulation, and decapsulation round trips.
- Existing NIST sample-vector and OpenSSL interoperability tests remain unchanged and passing.
- Default-feature builds remain free of the optional ML-KEM dependency.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass, plus feature-enabled tests.
- No production-readiness claim until external cryptographic review and broader hardening are complete.

## Open review questions

- Should backend key and shared-secret types be wrapped to provide a narrower public API?
- What zeroization guarantees are provided by the pinned backend and its transitive dependencies, including copies and temporary values?
- What is the minimum supported encoding interface, and should serialization remain a separate feature?
- How should callers supply and rotate recipient keys without creating a protocol abstraction prematurely?
- What additional malformed-input and API-misuse tests are appropriate beyond the existing vector suite?

## References

- FIPS 203: https://csrc.nist.gov/pubs/fips/203/final
- RustCrypto ML-KEM: https://github.com/RustCrypto/KEMs/tree/master/ml-kem
- Existing implementation: `crates/aegis-pq-core/src/ml_kem_eval.rs`
- Feature declarations: `crates/aegis-pq-core/Cargo.toml`
