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

The separately pinned reference implementation is built from repository commit `6433c8fce0b8b749dfc86c1095081a88698ccfab`, with lockfile blob `fa84a3f671674cd5ef1099b669c53755620ae245`.

Dependency provenance must distinguish declaration from resolution:

- `reference-implementation/Cargo.toml` declares `ml-kem = "0.3.0-pre.1"`.
- The pinned `Cargo.lock` resolves the registry package to `ml-kem 0.3.0-pre.2`; CI compiler output confirms that resolved version was compiled.
- `concrete-hybrid-kem` is pinned by the lockfile to CFRG Git revision `e76e1939fb5bec71d3d6c206de20ca2c008f1f80`.
- This is not AEGIS-PQ's `ml-kem = 0.3.4`; do not conflate the candidate and reference dependency graphs.

## Reference verifier result and scope

Reference CI run `48377776777` consumed the exact 13-vector JSON at the pinned commit and reported `Passed: 13, Failed: 0, Total: 13`. The source implementation in `reference-implementation/src/test_vectors.rs` dispatches all 13 suite tuples and, per vector, re-derives the recipient key pair, checks serialized recipient keys, performs receiver-side decapsulation and decryption, checks each sequence nonce, and verifies exporter outputs.

This is meaningful reference-implementation execution, but **not a complete field-by-field comparison of every JSON vector field**. The verifier does not directly compare the supplied `shared_secret`, `key`, or `base_nonce` fields against independently derived values; its exporter check uses the vector's supplied `exporter_secret`, rather than explicitly comparing that field to the computed context exporter secret. It also does not independently re-encapsulate from `ikmE` to compare the sender-side `enc` and shared secret. Preserve these limitations in any summary.

The five candidate vector tests independently compare their candidate outputs against the same immutable vector values, including recipient key derivation, encapsulated key, shared secret, ten ciphertexts, ten opened plaintexts, and five exporter outputs. The reference run and candidate run therefore provide complementary evidence against the same vectors, but should be described as a **partial cross-implementation cross-check**, not a strict all-fields equivalence proof.

The reference job's verifier step passed. Its overall workflow was marked failed only because the subsequent dependency-graph step initially used the wrong checkout path; that path has since been corrected and a rerun is underway. The successful verifier output is retained in artifact `16321072773`.

## Remaining work

1. Execute the seven remaining candidate-uncovered vectors where the pinned candidate supports the exact suite; classify unsupported combinations with crate/API evidence, never count skipped vectors as passes.
2. Strengthen the reference comparison if strict field-by-field equivalence is required, by independently checking the reference implementation's derived shared secret, key, base nonce, exporter secret, and sender-side encapsulation against the vector.
3. Expand malformed-key and wrong-suite coverage; altered AAD, altered `info`, and modified-ciphertext rejection are now exercised.
4. Review the committed candidate lockfile and preserve the separate reference lockfile and resolved dependency graph.
5. Record exact toolchain, crate versions, lockfiles, vector commit/hash, and per-vector outcomes in CI artifacts. Candidate coverage remains 5/13; the reference verifier's 13/13 result does not change candidate coverage. The later ML-KEM-512 probe run `48366341507` failed at compile time because the candidate crate exports no `MlKem512` type; the probe was removed.

## Candidate limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ support against draft-04. Passing five pinned vectors is evidence for those cases only; it does not establish full draft-05 conformance. Compare the pinned working-group draft text with the exact Datatracker revision before making a draft-version conformance claim.

Base mode does not authenticate the sender. These tests do not establish client/service identity, forward secrecy, replay protection, service-key trust, response authentication, or a production wire protocol.

## Acceptance gate

The vector milestone is complete only when every applicable vector is byte-for-byte reproduced or explicitly classified unsupported, the reference implementation comparison is recorded, negative tests pass, and the lockfile/evidence artifacts are reviewable. Production protocol approval and independent security review remain separate gates.
