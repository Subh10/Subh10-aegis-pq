# HPKE-PQ interoperability vector pin

Status: immutable source verified; **five deterministic candidate vector cases have passed in the last completed run; six additional deterministic candidate comparisons have been added and await CI execution; the pinned reference implementation passes all 13 vectors with added strict field assertions. Full-suite candidate conformance is not claimed.**

## Immutable inputs

The HPKE-PQ working repository is pinned to:

- Repository: https://github.com/hpkewg/hpke-pq
- Commit: `6433c8fce0b8b749dfc86c1095081a88698ccfab`
- Commit date: 2026-07-06
- Vector file: `test-vectors.json`
- Vector file Git blob SHA-1: `f63ea7c7e88fb6fc3742d46b2453371ef9661c61`
- Vector file size at the pinned commit: 122,735 bytes
- Total vectors in file: 13
- Reference implementation lockfile blob SHA-1: `fa84a3f671674cd5ef1099b669c53755620ae245`

Immutable vector URL:

`https://raw.githubusercontent.com/hpkewg/hpke-pq/6433c8fce0b8b749dfc86c1095081a88698ccfab/test-vectors.json`

CI verifies the downloaded file's byte length and Git blob identity before tests run.

## Candidate vector results

Latest harness CI run: https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48417947024 (PR #37 merge ref for head `ffcadac6b35442a64ba0098f9fb96e8c05bc1590`; completed successfully on 2026-12-09).

The candidate job ran **17 tests: 17 passed, 0 failed**. This includes five deterministic vector tests, six newly added SHAKE/TurboSHAKE API round-trip smoke tests, and the existing round-trip/negative-input tests. Deterministic candidate vector coverage remains **5/13**; API smoke tests do not count as vector matches.

| Vector index | KEM | KDF | AEAD | Result |
|---:|---|---|---|---|
| 1 | ML-KEM-768 (0x0041) | HKDF-SHA-256 (0x0001) | AES-128-GCM (0x0001) | Pass |
| 2 | ML-KEM-1024 (0x0042) | HKDF-SHA-384 (0x0002) | AES-256-GCM (0x0002) | Pass |
| 3 | ML-KEM-768 + P-256 (0x0050) | HKDF-SHA-256 (0x0001) | AES-128-GCM (0x0001) | Pass |
| 4 | X-Wing (0x647a) | HKDF-SHA-256 (0x0001) | ChaCha20-Poly1305 (0x0003) | Pass |
| 5 | ML-KEM-1024 + P-384 (0x0051) | HKDF-SHA-384 (0x0002) | AES-256-GCM (0x0002) | Pass |

For each case, tests compare deterministic recipient private/public key derivation, KEM shared secret, encapsulated key, all ten ciphertexts, all ten receiver-opened plaintexts, and all five exporter outputs. The nonce field's 12-byte length is checked; nonce bytes, HPKE key, base nonce, and exporter secret are not independently exposed/compared.

**Hybrid RNG note:** vector index 3 supplies 160 bytes in `ikmE`; the candidate consumes the first 64 bytes. The remaining 96 bytes are unused by this implementation's RNG path. Despite that difference, the encapsulated key, shared secret, ciphertexts, and exporter outputs match the vector exactly. Preserve this observation rather than silently treating the RNG consumption patterns as identical.

The full pinned file has now been enumerated by its exact numeric suite identifiers. A direct attempt to add index 0 failed at compile time: `hpke 0.15.2` does not export `MlKem512` in `hpke::kem`. Therefore index 0 is **unsupported by this candidate crate's exposed KEM API**, not a runtime vector failure. Indices 1–5 have deterministic candidate tests; the other seven are identified but untested.

| Index | KEM | KDF | AEAD | Candidate result |
|---:|---|---|---|---|
| 0 | ML-KEM-512 (0x0040) | HKDF-SHA256 (0x0001) | AES-128-GCM (0x0001) | **Unsupported by exposed API:** no `MlKem512` type in `hpke 0.15.2`. |
| 1 | ML-KEM-768 (0x0041) | HKDF-SHA256 (0x0001) | AES-128-GCM (0x0001) | **Pass** |
| 2 | ML-KEM-1024 (0x0042) | HKDF-SHA384 (0x0002) | AES-256-GCM (0x0002) | **Pass** |
| 3 | MLKEM768-P256 (0x0050) | HKDF-SHA256 (0x0001) | AES-128-GCM (0x0001) | **Pass** |
| 4 | X-Wing (0x647a) | HKDF-SHA256 (0x0001) | ChaCha20-Poly1305 (0x0003) | **Pass** |
| 5 | MLKEM1024-P384 (0x0051) | HKDF-SHA384 (0x0002) | AES-256-GCM (0x0002) | **Pass** |
| 6 | DHKEM(P-256) (0x0010) | SHAKE128 (0x0010) | AES-128-GCM (0x0001) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |
| 7 | DHKEM(P-384) (0x0011) | SHAKE256 (0x0011) | AES-256-GCM (0x0002) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |
| 8 | DHKEM(X25519) (0x0020) | TurboSHAKE128 (0x0012) | ChaCha20-Poly1305 (0x0003) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |
| 9 | DHKEM(X448) (0x0021) | TurboSHAKE256 (0x0013) | ChaCha20-Poly1305 (0x0003) | **Unsupported by candidate API:** exact `hpke 0.15.2` source has no X448 DHKEM implementation, X448 dependency, or X448 KEM type; `dhkem.rs` implements X25519 and NIST-P only. |
| 10 | MLKEM768-P256 (0x0050) | SHAKE128 (0x0010) | AES-256-GCM (0x0002) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |
| 11 | X-Wing (0x647a) | SHAKE256 (0x0011) | ChaCha20-Poly1305 (0x0003) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |
| 12 | ML-KEM-1024 (0x0042) | TurboSHAKE256 (0x0013) | AES-128-GCM (0x0001) | **Supported by documented KEM/KDF APIs; deterministic candidate vector not yet implemented.** |

Correction based on the pinned `hpke 0.15.2` public API documentation: all four single-stage KDF implementations (`KdfShake128`, `KdfShake256`, `KdfTurboShake128`, `KdfTurboShake256`) are available behind the `shake` feature. The `mlkem` feature already enables `shake` transitively; the experiment now also names it explicitly for clarity. The six new API smoke tests exercise SHAKE128, SHAKE256, and TurboSHAKE variants with the available P-256, P-384, X25519, X-Wing, and ML-KEM-1024/P-256 KEM combinations. These are round-trip API tests, not deterministic vector comparisons. Index 9 is now classified unsupported by the candidate API after inspecting the exact `hpke 0.15.2` source tag `v0.15.2`: `src/kem.rs` exposes `dhkem` only under `x25519` or `nistp`, and `src/kem/dhkem.rs` implements X25519 and NIST-P KEMs only; `Cargo.toml` has no Curve448/X448 dependency or feature. The README's primitive overview is not evidence that an X448 type is available in this release. Vector 0 remains unsupported because no ML-KEM-512 type is exposed. Candidate deterministic vector execution remains 5/13.

## Reference implementation dependency caveat

The separately pinned reference implementation is built from repository commit `6433c8fce0b8b749dfc86c1095081a88698ccfab`, with lockfile blob `fa84a3f671674cd5ef1099b669c53755620ae245`.

Dependency provenance must distinguish declaration from resolution:

- `reference-implementation/Cargo.toml` declares `ml-kem = "0.3.0-pre.1"`.
- The pinned `Cargo.lock` resolves the registry package to `ml-kem 0.3.0-pre.2`; CI compiler output confirms that resolved version was compiled.
- `concrete-hybrid-kem` is pinned by the lockfile to CFRG Git revision `e76e1939fb5bec71d3d6c206de20ca2c008f1f80`.
- This is not AEGIS-PQ's `ml-kem = 0.3.4`; do not conflate the candidate and reference dependency graphs.

## Reference verifier result and scope

Latest reference CI run: [48417947024](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48417947024). Both jobs completed successfully. The candidate harness reported **17 passed, 0 failed** (five deterministic vector tests; six new KDF API smoke tests). The pinned working-group reference verifier reported **13 passed, 0 failed, 13 total**.

The reference job applied `experiments/hpke-interop-smoke/strict_reference_verifier.py` to the pinned reference source in the CI runner's temporary checkout. In addition to the upstream verifier checks, it compares:
- derived suite identifier against the vector's `suite_id`;
- deterministic sender re-encapsulation output against the vector's `enc`;
- sender-derived shared secret and independently decapsulated receiver shared secret against `shared_secret`;
- derived HPKE context `key`, `base_nonce`, and `exporter_secret` against the corresponding vector fields;
- exporter outputs using the computed context exporter secret.

The strict verifier therefore now checks these previously missing key-schedule and sender-side fields for all 13 vectors in the pinned reference implementation. It is a successful reference implementation vector verification, **not** an independent security audit, a proof of draft-version conformance, or proof that the AEGIS candidate supports all 13 vectors.

The latest uploaded reference evidence artifact is [`hpke-reference-interop-evidence`](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48417947024/artifacts/16341142783), artifact ID `16341142783`. I inspected its contents: the verifier output, 122,735-byte pinned vector JSON, reference Cargo.lock, 102,933-byte feature-resolved dependency graph, and strict verifier patch are present. The artifact SHA-256 is `72d8728da8cd959003007763a4de7ef67f53f3e568db6b0d6d2de18871f7f684`. It is retained by GitHub Actions for 14 days from upload.

Dependency provenance remains distinct:
- `reference-implementation/Cargo.toml` declares `ml-kem = "0.3.0-pre.1"`.
- The pinned reference Cargo.lock resolves `ml-kem 0.3.0-pre.2`; CI compiler output confirms that resolved version was compiled.
- `concrete-hybrid-kem` is pinned to CFRG Git revision `e76e1939fb5bec71d3d6c206de20ca2c008f1f80`.
- These are distinct from the candidate's `ml-kem = 0.3.4`. Candidate and reference dependency graphs are separately recorded.

At the time of the last completed run recorded above, candidate deterministic vector execution coverage was **5 of 13**. The reference's 13/13 result does not increase candidate coverage. Candidate `hpke 0.15.2` does not expose `MlKem512`; vector index 0 remains unsupported by the candidate API. A subsequent candidate-only change adds six deterministic comparisons for indices 6, 7, 8, 10, 11, and 12, using the available P-256, P-384, X25519, MLKEM768-P256, X-Wing, and ML-KEM-1024 KEM APIs with SHAKE/TurboSHAKE KDFs. These new comparisons are **pending execution in GitHub Actions** and do not count toward candidate coverage until the run passes. Index 9 remains unsupported by the exact pinned candidate API (no X448 KEM implementation).

## Candidate limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ support against draft-04. Passing five pinned vectors is evidence for those cases only; it does not establish full draft-05 conformance. Compare the pinned working-group draft text with the exact Datatracker revision before making a draft-version conformance claim.

Base mode does not authenticate the sender. These tests do not establish client/service identity, forward secrecy, replay protection, service-key trust, response authentication, or a production wire protocol.

## Acceptance gate

The vector milestone is complete only when every applicable vector is byte-for-byte reproduced or explicitly classified unsupported, the reference implementation comparison is recorded, negative tests pass, and the lockfile/evidence artifacts are reviewable. Production protocol approval and independent security review remain separate gates.
