# AEGIS-PQ Integrate: HKDF-SHA-256 API design

Status: proposed design; implementation not yet added  
Parent baseline: ML-KEM-768 API foundation on `feat/aegis-pq-integrate-ml-kem-foundation`  
Standard: HKDF as specified by RFC 5869, using SHA-256

## Goal

Derive purpose-specific key material from an ML-KEM-768 shared secret using a reviewed, standard HKDF implementation. Keep key derivation separate from ML-KEM and do not introduce a custom KDF or encryption primitive.

## Proposed API boundary

- Add an opt-in `hkdf-api` feature; default workspace builds remain unchanged.
- Gate the feature on `ml-kem-api` and reviewed HKDF/SHA-256 dependencies.
- Provide a const-generic derivation operation conceptually shaped as:
  `derive_key<const N: usize>(secret: &MlKem768SharedSecret, salt: &[u8], info: &[u8]) -> Result<DerivedKey<N>, KdfError>`.
- `DerivedKey<N>` owns a zeroizing fixed-size byte array. It must not implement `Debug`, `Clone`, `Copy`, or public byte serialization.
- Expose derived bytes only through a closure-scoped borrow, matching the existing shared-secret wrapper.
- Require non-empty, caller-defined `info` for protocol/context domain separation. Treat `salt` as public input; document that applications may transmit it with the encapsulation ciphertext.
- Reject `N = 0` and lengths above HKDF-SHA-256's RFC 5869 limit of 255 * 32 = 8160 bytes.
- Do not silently invent a default `info`, protocol label, salt, or application context.

## Cryptographic composition

1. ML-KEM-768 produces a shared secret; it does not authenticate the sender or ciphertext.
2. HKDF-SHA-256 derives purpose-specific key material from that secret.
3. The caller must use a separately reviewed authenticated-encryption construction and a protocol that binds identities, roles, algorithms, transcript/context, and replay protections as appropriate.
4. A successful derivation is not evidence that a peer is authenticated or that a protocol is secure.

## Secret handling requirements

- Do not expose the ML-KEM shared secret as an ordinary `Vec<u8>` or public byte array.
- Avoid unnecessary intermediate copies. Review the selected HKDF crate's handling and lifetime of its extracted PRK and internal HMAC state before claiming zeroization.
- Store the derived output in a zeroizing owner; document that callers can still deliberately copy bytes borrowed inside the closure.
- Do not log secrets, derived key bytes, or secret-bearing error/debug output.
- Do not claim that zeroization eliminates memory remanence, compiler copies, crash-dump exposure, or process-memory disclosure.
- Keep key storage, rotation, serialization, and KMS/HSM integration out of this increment.

## Error and input policy

- Return a narrow error for invalid output length and HKDF expansion failure; do not include secret input in errors.
- Bound or explicitly document accepted `salt` and `info` sizes to avoid unbounded caller-controlled allocations or work.
- Do not treat empty or attacker-controlled `info` as an acceptable protocol default.
- Keep API semantics explicit about which inputs are public and which are secret.

## Required tests before implementation is accepted

- RFC 5869 SHA-256 test vectors, including extract-and-expand behavior.
- Deterministic test proving different `info` values derive different outputs.
- Deterministic test proving different salts derive different outputs.
- Output-length boundary tests: zero, 1, 8160, and 8161 bytes.
- End-to-end ML-KEM round trip followed by matching HKDF derivation on both sides.
- Compile-time/API-surface checks that `DerivedKey` is not `Clone`, `Copy`, or `Debug`.
- Feature-isolation checks proving default builds do not enable ML-KEM/HKDF.
- Workspace formatting, Clippy, tests, MSRV 1.87, NIST sample-vector, and OpenSSL interoperability regressions.

## Explicit non-goals

- No custom KDF, AEAD, encryption/decryption API, wire protocol, TLS integration, or key exchange protocol.
- No automatic key confirmation, peer authentication, or sender authentication.
- No serialization, persistence, rotation, HSM/KMS integration, or production-readiness claim.
- No FIPS 140 validation, ACVP validation, certification, side-channel assessment, or independent security audit.

## Implementation review findings (upstream source inspection)

The current RustCrypto HKDF source inspected during planning exposes an `Hkdf` state that derives `Clone` and `Debug`, internally clones HMAC state during expansion, and materializes PRK/output blocks as digest output buffers. The inspected `hkdf` manifest does not expose a crate-level `zeroize` feature. The companion HMAC source has an optional `zeroize` feature, but this alone does not establish that every HKDF intermediate is erased.

This is not a reason to reject HKDF or substitute a custom implementation. It is a concrete implementation gate: pin the intended HKDF/HMAC/SHA-256 versions, verify which transitive zeroization features can be enabled, inspect the exact tagged source, and document residual limitations. Do not claim complete zeroization of HKDF internals. The implementation may proceed only with a clearly bounded and reviewed secret-handling story.

## Review gates

Before writing the implementation, confirm the exact dependency versions/MSRV and inspect the HKDF crate's zeroization behavior for PRK and HMAC internals. If that behavior is insufficiently documented or cannot be bounded honestly, keep the API explicitly experimental and document the limitation rather than implying complete secret erasure.

## Reference

- RFC 5869: https://www.rfc-editor.org/rfc/rfc5869
