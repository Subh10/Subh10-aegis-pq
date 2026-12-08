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

## Dependency compatibility findings (source tags inspected)

- `hkdf 0.13.0` and `hmac 0.13.0` declare Rust 1.85, so their declared MSRV is compatible with this workspace's Rust 1.87 baseline.
- `sha2 0.11.0` declares Rust 1.85 and exposes a `zeroize` feature. Later `sha2 0.11.1` and `0.11.2` tags inspected declare Rust 1.88, so a Rust 1.87-compatible integration would need an exact `=0.11.0` pin (and a lockfile-resolved dependency graph), not a floating `0.11` requirement.
- The released `hmac 0.13.0` tag has a `zeroize` feature forwarding to `digest/zeroize`, but its tagged `src/lib.rs` does not contain the `ZeroizeOnDrop` implementation visible on the repository's current default branch. Do not infer released-crate behavior from default-branch source.
- The `hkdf 0.13.0` tagged implementation derives `Clone` and `Debug` for its internal HKDF state, clones HMAC state during expansion, and materializes intermediate digest outputs. The public API wrapper can hide these traits, but that does not itself erase internal copies or temporary outputs.
- SHA-256's tagged `sha2 0.11.0` core has a conditional `Drop` implementation that zeroizes its internal state when the `zeroize` feature is enabled. That is useful but insufficient evidence for complete HMAC/HKDF intermediate erasure.

**Decision:** dependency MSRV compatibility is feasible with exact pins, but the tagged HKDF/HMAC implementation does not yet provide a sufficiently clear end-to-end zeroization story. Do not implement the integration by simply wrapping the final output. First determine whether a narrowly scoped adapter can explicitly zeroize the PRK and every caller-owned intermediate while honestly documenting backend-internal limits; otherwise seek an established implementation with demonstrable lifecycle guarantees or keep the API blocked. No custom HKDF implementation.

## Further HMAC implementation review (exact published 0.13.0 source)

The published `hmac 0.13.0` source was inspected in addition to its feature metadata:

- `SimpleHmac<D>` derives `Clone` and stores both a digest state and an `opad_key` block. Its implementation has no explicit `Drop` or `ZeroizeOnDrop` implementation. The `zeroize` feature forwards to `digest/zeroize`; it does not, by itself, demonstrate erasure of the HMAC-owned `opad_key` field.
- The block-level `HmacCore<D>` stores two digest core states and is explicitly `Clone`; the published source likewise contains no explicit `Drop`/`ZeroizeOnDrop` implementation for the HMAC core. The optional digest zeroization feature may clear the underlying SHA-256 core state on drop, but this does not establish clearing of all HMAC wrapper/buffer state or cloned instances.
- `hkdf 0.13.0` exposes `SimpleHkdf` as an alternative alias, but it is only an alternate HMAC implementation, not a zeroization solution. Its HKDF expansion still clones HMAC state and holds intermediate digest outputs in `prev`; the source does not explicitly zeroize those outputs.
- Therefore neither `Hkdf<Sha256>` nor `SimpleHkdf<Sha256>` currently meets a strict claim that all PRK/HMAC/HKDF intermediates are erased. A zeroizing wrapper around only the final derived output cannot close this gap.

**Updated decision:** do not implement the proposed HKDF API on the assumption that enabling `hmac/zeroize` or switching to `SimpleHkdf` solves intermediate-secret lifecycle. Keep this increment blocked while evaluating an established alternative whose exact released source demonstrates the required cleanup semantics. If no suitable implementation is found, explicitly narrow the AEGIS-PQ guarantee and obtain a security review before exposing the API; do not write a custom HKDF.

## Alternative candidate review: AWS-LC via `aws-lc-rs`

`aws-lc-rs` is a credible alternative to evaluate, not yet an approved dependency:

- Published `aws-lc-rs 1.18.1` declares Rust 1.71.0, so its own declared MSRV is compatible with this workspace's Rust 1.87 baseline.
- Its HKDF API is RFC 5869 based and offers HKDF-SHA-256. The crate uses AWS-LC through FFI rather than RustCrypto's generic HMAC implementation.
- In the inspected published `aws-lc-rs 1.6.2` HKDF source, `Salt` zeroizes its stored salt buffer on drop; extracted input key material is owned through `ZeroizeBoxSlice`, which zeroizes its boxed bytes on drop; the `Okm` object zeroizes its stored info buffer on drop. The ordinary `Salt::extract` path stores the input secret and salt and invokes AWS-LC HKDF during expansion rather than storing a Rust-side PRK byte array.
- Important caveats: the inspected source is version 1.6.2, not the latest 1.18.1 release; `Prk` is `Clone`; the less-safe PRK construction stores a Rust-side PRK array without an explicit zeroizing drop in that source; and the C backend's internal temporary cleanup still needs exact-version source review. We must use only the `Salt::extract` path if this candidate proceeds.
- The crate requires a C/C++ compiler; build and target support, supply-chain footprint, and project CI/MSRV impact must be measured before adoption. AWS-LC / aws-lc-rs must not be described as FIPS validated merely because a FIPS feature or module exists; validation is module/version/platform specific.

**Current assessment:** `aws-lc-rs 1.18.1` is the strongest candidate found so far because the crate's declared MSRV fits and its API has explicit zeroization for Rust-owned input/info buffers. It is not yet cleared for implementation. Inspect the exact 1.18.1 HKDF source and matching AWS-LC C implementation, verify cleanup semantics and supported targets, then run a minimal feature-gated MSRV/build experiment. Do not rely on the older 1.6.2 source as proof of 1.18.1 behavior.

## Review gates

Before writing the implementation, confirm the exact dependency versions/MSRV and inspect the HKDF crate's zeroization behavior for PRK and HMAC internals. If that behavior is insufficiently documented or cannot be bounded honestly, keep the API explicitly experimental and document the limitation rather than implying complete secret erasure.

## Reference

- RFC 5869: https://www.rfc-editor.org/rfc/rfc5869
