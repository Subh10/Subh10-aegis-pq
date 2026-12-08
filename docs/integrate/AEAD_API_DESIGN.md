# AEGIS-PQ Integrate: AEAD API design

Status: design-only; AWS-LC AEAD candidates blocked pending backend key-context zeroization; no AEAD implementation is included in this branch
Parent: HKDF integration PR #3, head `cc140f494da33aa3a1dfc4bd9212300225a0ac81`
Candidate backend: pinned `aws-lc-rs = 1.18.1`, already used by the HKDF feature
Candidate construction: AES-256-GCM-SIV (RFC 8452), 256-bit key, 96-bit nonce, 128-bit tag

## Goal

Add a small, opt-in authenticated-encryption boundary that consumes the 32-byte key derived by AEGIS-PQ's ML-KEM-768 + HKDF-SHA-256 path. Use an established library implementation; do not implement AES, POLYVAL, GCM-SIV, nonce generation, or tag verification ourselves.

This is an AEAD primitive wrapper, not a complete secure messaging protocol. ML-KEM does not authenticate the peer or the encapsulation sender. AEAD authenticates ciphertext under a key and supplied AAD; it does not independently establish identity, prevent replay, or define a key exchange protocol.

## Candidate and rationale

The published `aws-lc-rs 1.18.1` AEAD API includes `AES_256_GCM_SIV` and `RandomizedNonceKey`. The algorithm documentation specifies 128-bit tags and 96-bit nonces, and describes GCM-SIV as nonce-reuse resistant. The randomized-nonce wrapper supports AES-256-GCM-SIV and creates a 96-bit nonce using the crate's random source before sealing. It returns the nonce to the caller, and the opening operation accepts that nonce.

For this initial integration, AES-256-GCM-SIV is preferred over ordinary AES-256-GCM because the wrapper can generate a fresh nonce and the construction is designed to reduce the damage from accidental nonce reuse. This does not make nonce management irrelevant: use fresh random nonces, bind the nonce into the serialized envelope, and document the construction's usage limits. Do not intentionally reuse nonces or treat GCM-SIV as a replay defense.

The choice is provisional until exact-version source review and RFC 8452 test coverage are complete. AES-GCM-SIV is not interchangeable with AES-GCM, and its support/interoperability profile differs. Do not claim FIPS approval or validation for this construction.

## Proposed feature boundary

- Add an opt-in `ml-kem-aead` feature depending on `ml-kem-kdf`; keep default features empty.
- Reuse the exact pinned `aws-lc-rs 1.18.1` dependency already used by HKDF; do not add another crypto backend without a clear reason.
- Use only `aws_lc_rs::aead::RandomizedNonceKey` with `AES_256_GCM_SIV` for the first API.
- Do not expose a generic caller-selected algorithm parameter in v1.
- Do not expose raw AES keys, raw key bytes, arbitrary nonce generation, or lower-level `LessSafeKey` APIs.
- Keep this module separate from ML-KEM, HKDF, inventory/discovery, and Marketplace action code.

## Proposed API shape (subject to source review)

Conceptual API:

```rust
pub struct AeadCiphertext {
    nonce: [u8; 12],
    ciphertext_and_tag: Vec<u8>,
}

pub struct AeadPlaintext(Zeroizing<Vec<u8>>);

pub fn seal(
    key: &MlKem768DerivedKey,
    plaintext: &[u8],
    aad: &[u8],
) -> Result<AeadCiphertext, AeadError>;

pub fn open(
    key: &MlKem768DerivedKey,
    envelope: &AeadCiphertext,
    aad: &[u8],
) -> Result<AeadPlaintext, AeadError>;
```

- `AeadCiphertext` may expose read-only nonce/ciphertext accessors and a carefully specified serialization format. Ciphertext and nonce are public; do not derive `Debug` if doing so would encourage logging large or protocol-sensitive payloads.
- `AeadPlaintext` must not implement `Debug`, `Clone`, or `Copy`. Expose plaintext only through a closure-scoped borrow; its backing buffer is zeroizing on drop.
- The key remains the existing `MlKem768DerivedKey` wrapper. Borrow it through the existing scoped API and construct the AWS-LC key wrapper locally for each operation.
- The 12-byte nonce is returned by AWS-LC during sealing and serialized with the ciphertext. Opening reconstructs the backend nonce from the envelope bytes using the checked 12-byte nonce constructor.
- The authentication tag is appended to the ciphertext as required by the backend API; the first version uses the backend's full 128-bit tag.
- The fixed AEGIS-PQ AEAD domain separator is prepended to caller AAD. Caller AAD must be an unambiguously encoded protocol context; it should bind relevant protocol version, algorithm suite, sender/recipient roles or identities, and message metadata. These are protocol design responsibilities, not inferred by the library.

This API shape is a proposal only. Confirm ownership, error semantics, nonce conversion, and zeroization behavior against the exact 1.18.1 source before writing code.

## Input bounds and failure behavior

Initial proposed API limits (must be confirmed against backend limits and documented):
- Plaintext: at most 16 MiB per record.
- Caller AAD: at most 64 KiB.
- Nonce: exactly 12 bytes.
- Authentication tag: exactly 16 bytes, appended by the backend.

On open:
- Do not return or expose plaintext until authentication succeeds.
- Decrypt into a temporary `Zeroizing<Vec<u8>>` buffer.
- If tag verification fails, return one generic authentication error; do not return partially decrypted bytes or distinguish tag/padding details.
- The backend documents that an in-place buffer may be overwritten in an unspecified way on authentication failure. The temporary zeroizing buffer must therefore be discarded on every failure path.
- Reject malformed envelopes (too-short ciphertext/tag, invalid nonce length, excessive size) before invoking the backend.
- Never log plaintext, key bytes, derived key material, or secret-bearing backend details.

## Nonce, key, and protocol lifecycle

- Fresh random nonce for each seal operation; serialize the returned nonce with the ciphertext.
- Do not intentionally reuse a nonce. GCM-SIV's nonce-misuse resistance is a damage-limiting property, not permission to reuse nonces.
- The caller/protocol remains responsible for replay detection, message ordering, sender authentication, peer identity, key confirmation, rekeying, key expiry, and session lifecycle.
- Do not use a single derived key across unrelated protocols or purposes. HKDF context separation must be specific to the protocol and key purpose.
- AAD is authenticated but not encrypted. Do not place secrets in AAD.
- ML-KEM encapsulation alone does not authenticate who created the ciphertext or who holds the shared secret. A secure protocol needs a separate authentication mechanism.
- Do not define wire compatibility, key storage, persistence, KMS/HSM integration, or TLS integration in this increment.

## Required tests before implementation is accepted

1. RFC 8452 AES-256-GCM-SIV known-answer vectors for empty and non-empty plaintext/AAD, including multi-block cases.
2. Seal/open round trip with a derived key, checking nonce length and tag length.
3. Negative tests for tampered ciphertext, tampered tag, tampered nonce, and altered AAD; all must fail authentication.
4. Verify that no plaintext is returned on authentication failure and that the temporary plaintext buffer is zeroizing.
5. Boundary tests for 0-byte plaintext, maximum plaintext, over-limit plaintext, empty AAD (if allowed), maximum AAD, and over-limit AAD.
6. Test distinct keys and contexts do not interoperate.
7. Verify default feature builds do not enable the AEAD feature or pull its optional dependency path.
8. Test on stable and Rust 1.87, plus existing NIST ML-KEM vector and OpenSSL interoperability workflows.
9. Review serialization parsing for length overflow, truncation, and allocation denial-of-service.

## Explicit non-goals

- No custom cryptographic primitive or mode implementation.
- No complete KEM + KDF + AEAD handshake or messaging protocol.
- No peer authentication, signatures, identity binding by assumption, replay defense, or key confirmation.
- No nonce persistence service, counter-based distributed nonce coordination, key rotation, KMS/HSM, or storage layer.
- No FIPS 140 validation, ACVP validation, certification, side-channel assessment, independent security audit, or production-readiness claim.

## Source review references

Exact-version public documentation/source inspected for the initial candidate:

- `aws-lc-rs 1.18.1` `aead::AES_256_GCM_SIV`: https://docs.rs/aws-lc-rs/1.18.1/aws_lc_rs/aead/constant.AES_256_GCM_SIV.html
- `aws-lc-rs 1.18.1` randomized nonce source: https://docs.rs/aws-lc-rs/1.18.1/src/aws_lc_rs/aead/rand_nonce.rs.html
- The randomized nonce source supports AES-256-GCM-SIV, creates a 12-byte nonce through `crate::rand::fill`, returns it from sealing, and accepts a `Nonce` for opening. It also documents that authentication failure may leave the in-place buffer overwritten in an unspecified way.

The randomized nonce wrapper source alone is not a complete key-lifecycle review. The exact pinned GCM-SIV cleanup callback has now been inspected and is empty, so this candidate is blocked. Before choosing any AEAD, inspect the exact pinned source for the underlying AEAD key/context destruction and AWS-LC C cleanup paths. Verify the 16 MiB/64 KiB API limits against backend and protocol constraints. Record the exact `aws-lc-sys` and AWS-LC source pins from the lockfile. Do not infer FIPS status from the dependency name or available feature flags.

## Review gate

Do not start implementation with AWS-LC AES-256-GCM-SIV or AES-256-GCM under the current secret-handling requirement: both exact pinned cleanup callbacks are empty, and the common context free path does not call the available context-zeroing function before freeing. Select another established backend with a demonstrable key lifecycle, or obtain an explicit security decision to narrow the key-zeroization guarantee before coding. Then verify backend size constraints and envelope ownership/serialization. Keep the AEAD feature opt-in and experimental through independent review.


## Exact pinned AWS-LC AES-GCM-SIV cleanup review (blocking)

The existing HKDF integration lockfile resolves `aws-lc-sys 0.45.0`, whose manifest pins AWS-LC source commit `02561621ffa4cf17c0c4f70bc11a82df36b42ae9`. The exact `crypto/cipher_extra/e_aesgcmsiv.c` file at that commit was fetched and inspected:

- Both `aead_aes_gcm_siv_cleanup(EVP_AEAD_CTX *ctx)` and `aead_aes_gcm_siv_asm_cleanup(EVP_AEAD_CTX *ctx)` have empty function bodies.
- The non-assembly context stores an expanded AES key schedule and key-generation block function in `aead_aes_gcm_siv_ctx`; the assembly context stores an expanded AES key schedule in `aead_aes_gcm_siv_asm_ctx`.
- The GCM-SIV record path also uses temporary record keys, key material, counters, tags, and scratch arrays. Some are stack temporaries; the reviewed cleanup callback does not explicitly cleanse the long-lived context state.

This is a concrete lifecycle gap for the current candidate. Do not describe the backend key context as zeroized on drop, and do not proceed on the assumption that zeroizing the input key buffer clears the expanded backend key schedule. The API may still be usable under a narrower, explicitly reviewed threat model, but that requires a deliberate security decision rather than an implicit promise.

**Next source-review task:** inspect `crypto/cipher_extra/e_aesgcmsiv.c` alternatives and the exact `EVP_aead_aes_256_gcm_randnonce` implementation at the same pinned AWS-LC commit. Determine whether its cleanup callback clears key-bearing state and whether its internal nonce-generation API satisfies the AEGIS-PQ lifecycle constraints. No algorithm selection or implementation is approved until that review is complete.


## Exact pinned AWS-LC AES-GCM cleanup review (blocking)

The same AWS-LC source commit `02561621ffa4cf17c0c4f70bc11a82df36b42ae9` was inspected for the ordinary AES-GCM internal-random-nonce implementation:

- `crypto/fipsmodule/cipher/e_aes.c` defines `aead_aes_gcm_cleanup(EVP_AEAD_CTX *ctx) {}` with an empty body. The AES-GCM context stores an expanded AES key schedule and GCM key state.
- The `EVP_aead_aes_256_gcm_randnonce` method uses that same init and cleanup callback. It generates a 96-bit nonce through AWS-LC's `RAND_bytes`, appends the nonce to the output, and recovers it from the envelope on open.
- `crypto/fipsmodule/cipher/aead.c` defines `EVP_AEAD_CTX_free` as calling `EVP_AEAD_CTX_cleanup(ctx)` and then `OPENSSL_free(ctx)`. `EVP_AEAD_CTX_cleanup` calls the algorithm cleanup callback and clears the algorithm pointer. The same file has an `EVP_AEAD_CTX_zero` function that overwrites the complete context, but the inspected `EVP_AEAD_CTX_free` implementation does not call it.
- Therefore the inspected source does not establish that the retained AES-GCM key schedule/GCM key state is cleansed before the context allocation is freed. This is a concrete limitation, not an inference from the Rust wrapper's behavior.

**Decision:** do not use AWS-LC's current AES-GCM or AES-GCM-SIV wrapper under an API contract that requires demonstrable backend key-context zeroization. Randomized nonce handling does not address this key-lifecycle gap. Evaluate another established backend and inspect its exact release source, or explicitly revisit the threat model with an independent cryptographic reviewer. Do not add custom cleanup code or claim zeroization that the backend does not provide.
