# AEGIS-PQ Integrate: ML-KEM-768 API design

Status: proposal for the first integration increment  
Feature gate: `ml-kem-eval` (existing opt-in evaluation feature)  
Backend: RustCrypto `ml-kem = 0.3.4`, pinned in the core crate

## Goal

Evolve the existing ML-KEM-768 evaluation spike into a deliberately designed library boundary without implying that it is production-ready. Keep the Discover CLI and Marketplace Action independent of cryptographic execution.

## Non-goals for this increment

- No general-purpose encryption or decryption API.
- No network protocol, TLS, certificate, PKI, HSM, or KMS integration.
- No custom cryptographic primitives or hand-written cryptographic code.
- No claim of FIPS 140 validation, ACVP validation, certification, side-channel resistance, or independent security audit.
- No stable serialization format or long-term key-storage format.
- No automatic enablement of the evaluation feature in default builds.

## Proposed API boundary

The first public API review should decide these boundaries before exposing backend types:

1. **Key generation:** create an ML-KEM-768 keypair using the backend's secure randomness path.
2. **Encapsulation:** accept a recipient public/encapsulation key and return a ciphertext plus a shared secret handle.
3. **Decapsulation:** accept the matching private/decapsulation key and ciphertext, returning the backend's shared-secret result.
4. **Secret handling:** keep private key and shared-secret material opaque by default. Do not add `Debug`, `Display`, or casual byte-conversion implementations for secret-bearing values.
5. **Serialization:** defer until encoding sizes, canonical encoding behavior, validation errors, zeroization, and interoperability requirements have been reviewed. If added later, expose explicit encoded-key types rather than ad-hoc byte vectors.
6. **Errors:** use typed errors that do not leak secret material. Do not collapse malformed input, backend failure, and policy rejection into ambiguous success values.
7. **Feature policy:** retain opt-in gating. Default workspace builds must not pull ML-KEM into downstream consumers unless explicitly enabled.

The exact Rust type signatures must be derived from the pinned `ml-kem` 0.3.4 API and reviewed against its trait contracts; do not guess or copy signatures from a different release.

## Existing evidence to preserve

- The current `ml_kem_eval::self_test` performs a local ML-KEM-768 round trip.
- The repository has a pinned sample-vector suite based on NIST ACVP-Server data.
- A separate OpenSSL harness checks covered deterministic encapsulation and decapsulation outputs.

These tests are useful evidence for their covered cases. They are not ACVP validation, FIPS 140 validation, a side-channel assessment, or a security audit.

## Acceptance criteria for the first code increment

- A documented, feature-gated API with opaque secret-bearing types.
- No secret material in logs, panic messages, `Debug`, or error formatting.
- Unit tests for key generation, encapsulation, and decapsulation round trips.
- Existing NIST sample-vector and OpenSSL interoperability tests remain unchanged and passing.
- Default-feature builds remain free of the optional ML-KEM dependency.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass, plus feature-enabled tests.
- No production-readiness claim until external cryptographic review and broader hardening are complete.

## Open review questions

- Which exact backend key and ciphertext types should be wrapped versus re-exported?
- What is the minimum supported encoding interface, and should serialization remain a separate feature?
- How should callers supply and rotate recipient keys without creating a protocol abstraction prematurely?
- Which zeroization guarantees are provided by the pinned backend and its transitive dependencies?
- What additional malformed-ciphertext and API misuse tests are needed beyond the existing vector suite?

## References

- FIPS 203: https://csrc.nist.gov/pubs/fips/203/final
- RustCrypto ML-KEM: https://github.com/RustCrypto/KEMs/tree/master/ml-kem
- Existing implementation: `crates/aegis-pq-core/src/ml_kem_eval.rs`
- Existing feature declarations: `crates/aegis-pq-core/Cargo.toml`
