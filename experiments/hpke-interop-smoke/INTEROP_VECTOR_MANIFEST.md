# HPKE-PQ interoperability vector pin

Status: immutable source verified; **five deterministic vector cases pass in the candidate Rust implementation. Full-suite conformance is not claimed.**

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

Latest harness CI run: https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48371920651 (PR head `248ffd631ac76cb05bd7be3eb6726db6f7418740`; completed successfully on 2026-12-09).

Eleven tests passed, including five deterministic vector tests and negative-input rejection coverage.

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

| Index | KEM ID | KDF ID | AEAD ID | Candidate result |
|---:|---:|---:|---:|---|
| 0 | 0x0040 | 0x0001 | 0x0001 | Unsupported: no `MlKem512` type exported by `hpke 0.15.2` |
| 1 | 0x0041 | 0x0001 | 0x0001 | **Pass** |
| 2 | 0x0042 | 0x0002 | 0x0002 | **Pass** |
| 3 | 0x0050 | 0x0001 | 0x0001 | **Pass** |
| 4 | 0x647a | 0x0001 | 0x0003 | **Pass** |
| 5 | 0x0051 | 0x0002 | 0x0002 | **Pass** |
| 6 | 0x0010 | 0x0010 | 0x0001 | Untested |
| 7 | 0x0011 | 0x0011 | 0x0002 | Untested |
| 8 | 0x0020 | 0x0012 | 0x0003 | Untested |
| 9 | 0x0021 | 0x0013 | 0x0003 | Untested |
| 10 | 0x0050 | 0x0010 | 0x0002 | Untested |
| 11 | 0x647a | 0x0011 | 0x0003 | Untested |
| 12 | 0x0042 | 0x0013 | 0x0001 | Untested |

This table intentionally records registry identifiers rather than guessing human-readable names for every KDF/AEAD combination. Candidate support and vector compatibility must be established separately for each tuple. The suite inventory is now accounted for at the identifier level; vector execution coverage remains **5/13**. The failed index-0 probe was removed from the harness after confirming the candidate API limitation; its failed CI run is retained as evidence for this classification.

## Reference implementation dependency caveat

The repository's `reference-implementation/Cargo.toml` currently declares:

- `ml-kem = 0.3.0-pre.1`
- `concrete-hybrid-kem` from the CFRG Git repository

The pinned reference lockfile resolves the latter to commit:

`e76e1939fb5bec71d3d6c206de20ca2c008f1f80`

This is a separate reference implementation and dependency set. Do not treat its old pre-release ML-KEM dependency as interchangeable with AEGIS-PQ's pinned `ml-kem 0.3.4`. Preserve both dependency graphs and report which implementation produced each result.

## Remaining work

1. Execute the seven remaining identified but untested vectors where the pinned candidate supports the exact suite; record unsupported combinations with crate/API evidence, never count skipped vectors as passes.
2. Cross-check the same supported vector set against the separately pinned working-group reference implementation.
3. Expand malformed-key and wrong-suite coverage; altered AAD, altered `info`, and modified-ciphertext rejection are now exercised.
4. Commit and review the generated candidate Cargo.lock before treating dependency resolution as repository-pinned.
5. Record exact toolchain, crate versions, lockfile, vector commit/hash, and per-vector outcomes in CI artifacts. Latest successful pinned lockfile/dependency/vector artifact: `16317716715` (SHA-256 `a5c3662d26d013279667bb9e1a6e7b82f0b03c299792e1deb7290ea45a39ac5c`). The repository now commits `experiments/hpke-interop-smoke/Cargo.lock`; CI runs both `cargo test --locked` and `cargo tree --locked` without generating or changing the lockfile. The later ML-KEM-512 probe run `48366341507` failed as expected at compile time because the crate exports no `MlKem512` type; the probe has been removed.

## Candidate limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ support against draft-04. Passing five pinned vectors is evidence for those cases only; it does not establish full draft-05 conformance. Compare the pinned working-group draft text with the exact Datatracker revision before making a draft-version conformance claim.

Base mode does not authenticate the sender. These tests do not establish client/service identity, forward secrecy, replay protection, service-key trust, response authentication, or a production wire protocol.

## Acceptance gate

The vector milestone is complete only when every applicable vector is byte-for-byte reproduced or explicitly classified unsupported, the reference implementation comparison is recorded, negative tests pass, and the lockfile/evidence artifacts are reviewable. Production protocol approval and independent security review remain separate gates.
