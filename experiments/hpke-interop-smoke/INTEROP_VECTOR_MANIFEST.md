# HPKE-PQ interoperability vector pin

Status: immutable source verified; **one deterministic vector case passes in the candidate Rust implementation. Full-suite conformance is not claimed.**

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

## First candidate result

CI run: https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48357119456

Tested vector index 1:

- Mode: Base (0)
- KEM: ML-KEM-768 (0x0041)
- KDF: HKDF-SHA-256 (0x0001)
- AEAD: AES-128-GCM (0x0001)

The test passed byte-for-byte comparisons for:

- deterministic recipient private-key and public-key derivation;
- KEM shared secret;
- encapsulated key;
- all ten ciphertexts;
- all ten corresponding receiver-opened plaintexts;
- all five exporter outputs.

The test also verifies the vector file's immutable identity. This is **one of thirteen vectors**, and only this exact suite/mode/case has been exercised against the pinned vector set. The nonce field's expected length is checked; nonce bytes, HPKE key, base nonce, and exporter secret are not independently exposed/compared by this test. Ciphertext and exporter comparisons exercise the derived context end-to-end.

## Reference implementation dependency caveat

The repository's `reference-implementation/Cargo.toml` currently declares:

- `ml-kem = 0.3.0-pre.1`
- `concrete-hybrid-kem` from the CFRG Git repository

The pinned reference lockfile resolves the latter to commit:

`e76e1939fb5bec71d3d6c206de20ca2c008f1f80`

This is a separate reference implementation and dependency set. Do not treat its old pre-release ML-KEM dependency as interchangeable with AEGIS-PQ's pinned `ml-kem 0.3.4`. Preserve both dependency graphs and report which implementation produced each result.

## Remaining harness behavior

1. Account for all 13 vectors: run supported cases and enumerate unsupported suites explicitly; never count skipped vectors as passes.
2. Cross-check the same supported vector set against the separately pinned working-group reference implementation.
3. Add malformed-key, wrong-suite/context, modified-ciphertext, and negative-input tests.
4. Record the exact Rust toolchain, crate versions, Cargo.lock, vector commit, vector hash, and per-vector outcome in CI artifacts.
5. Commit and review the generated candidate Cargo.lock before treating dependency resolution as repository-pinned.

## Candidate limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ support against draft-04. Passing the one pinned vector is evidence for that case only; it does not establish full draft-05 conformance. Compare the pinned working-group draft text with the exact Datatracker revision before making a draft-version conformance claim.

Base mode does not authenticate the sender. These tests do not establish client/service identity, forward secrecy, replay protection, service-key trust, response authentication, or a production wire protocol.

## Acceptance gate

The vector milestone is complete only when every applicable vector is byte-for-byte reproduced or explicitly classified unsupported, the reference implementation comparison is recorded, negative tests pass, and the lockfile/evidence artifacts are reviewable. Production protocol approval and independent security review remain separate gates.
