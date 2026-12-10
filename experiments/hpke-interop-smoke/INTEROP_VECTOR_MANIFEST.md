# HPKE-PQ interoperability vector pin

Status: immutable source verified; **11 of 13 candidate deterministic vector comparisons pass** on the latest completed candidate run. Two vectors are unsupported by the pinned candidate crate API. The separate pinned working-group reference verifier passes all 13 vectors. This is not full draft conformance, certification, or an independent security audit.

## Immutable inputs

- Repository: https://github.com/hpkewg/hpke-pq
- Commit: `6433c8fce0b8b749dfc86c1095081a88698ccfab`
- Vector file: `test-vectors.json`
- Git blob SHA-1: `f63ea7c7e88fb6fc3742d46b2453371ef9661c61`
- Size: 122,735 bytes; 13 vectors
- Reference lockfile blob SHA-1: `fa84a3f671674cd5ef1099b669c53755620ae245`

CI verifies the downloaded vector file's byte length and Git blob identity before execution.

## Latest candidate result

Candidate workflow run [48427640877](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48427640877), on commit `1b2d184626a302840896972b19bcf38b8d88dd09`, completed successfully. The candidate job ran **23 tests: 23 passed, 0 failed**. The six newly added deterministic comparisons passed, including the X25519 vector after correctly applying RFC 7748 scalar clamping to the private-key representation. The public key, encapsulation, ciphertexts, opened plaintexts, and exporter outputs remain byte-for-byte vector comparisons.

| Vector index | KEM | KDF | AEAD | Candidate result |
|---:|---|---|---|---|
| 0 | ML-KEM-512 (0x0040) | HKDF-SHA256 | AES-128-GCM | **Unsupported:** no ML-KEM-512 type in pinned candidate API |
| 1 | ML-KEM-768 (0x0041) | HKDF-SHA256 | AES-128-GCM | **Pass** |
| 2 | ML-KEM-1024 (0x0042) | HKDF-SHA384 | AES-256-GCM | **Pass** |
| 3 | MLKEM768-P256 (0x0050) | HKDF-SHA256 | AES-128-GCM | **Pass** |
| 4 | X-Wing (0x647a) | HKDF-SHA256 | ChaCha20-Poly1305 | **Pass** |
| 5 | MLKEM1024-P384 (0x0051) | HKDF-SHA384 | AES-256-GCM | **Pass** |
| 6 | DHKEM(P-256) (0x0010) | SHAKE128 | AES-128-GCM | **Pass** |
| 7 | DHKEM(P-384) (0x0011) | SHAKE256 | AES-256-GCM | **Pass** |
| 8 | DHKEM(X25519) (0x0020) | TurboSHAKE128 | ChaCha20-Poly1305 | **Pass** |
| 9 | DHKEM(X448) (0x0021) | TurboSHAKE256 | ChaCha20-Poly1305 | **Unsupported:** exact pinned `hpke 0.15.2` source has no X448 KEM implementation, dependency, or feature |
| 10 | MLKEM768-P256 (0x0050) | SHAKE128 | AES-256-GCM | **Pass** |
| 11 | X-Wing (0x647a) | SHAKE256 | ChaCha20-Poly1305 | **Pass** |
| 12 | ML-KEM-1024 (0x0042) | TurboSHAKE256 | AES-128-GCM | **Pass** |

The candidate vector helper checks deterministic recipient key derivation, KEM shared secret, encapsulated key, all ciphertexts, receiver-opened plaintexts, exporter outputs, and 12-byte nonce length. The X25519 vector's `skRm` contains the original input bytes; the candidate serializes the clamped scalar. The test now compares the candidate serialization against the RFC 7748-clamped input rather than incorrectly comparing it to the unclamped source field.

Hybrid RNG note for vector index 3: vector `ikmE` supplies 160 bytes, while the candidate path consumes the first 64 bytes. Despite the difference in RNG consumption, the tested outputs match the vector exactly. This does not establish identical RNG consumption patterns.

## Independent reference result

The separate pinned working-group reference verifier also passed **13/13 vectors** in the same workflow run [48427640877](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48427640877). Its successful result is separate from the candidate's 11/13 supported-vector result.

The reference source is pinned to commit `6433c8fce0b8b749dfc86c1095081a88698ccfab`. Its Cargo manifest declares `ml-kem = "0.3.0-pre.1"`, while its lockfile resolves `ml-kem 0.3.0-pre.2`; `concrete-hybrid-kem` is pinned to CFRG revision `e76e1939fb5bec71d3d6c206de20ca2c008f1f80`. These differ from the candidate's `ml-kem 0.3.4` dependency graph.

## Scope and limitations

- Candidate coverage is 11/13; ML-KEM-512 and X448 are unsupported by the pinned candidate API, not passing cases.
- The reference implementation's 13/13 result does not increase candidate coverage.
- These tests do not establish full draft-05 conformance or equivalence beyond the exact pinned vectors.
- HPKE base mode does not authenticate the sender.
- These tests do not establish client/service identity, forward secrecy, replay protection, authenticated service-key distribution, response authentication, or a production wire protocol.
- Passing vectors is not an independent cryptographic audit, FIPS/ACVP validation, or certification.

## Acceptance gate

The vector comparison work for the supported suites is complete at 11/13. The two unsupported suites are explicitly classified against the pinned candidate API. Independent protocol/security review and the application-level protocol design gates remain separate requirements.