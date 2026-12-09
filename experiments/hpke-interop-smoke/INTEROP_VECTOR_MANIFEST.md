# HPKE-PQ interoperability vector pin

Status: pinned source material; **no vector conformance result is claimed**.

## Immutable inputs

The HPKE-PQ working repository is pinned to:

- Repository: https://github.com/hpkewg/hpke-pq
- Commit: `6433c8fce0b8b749dfc86c1095081a88698ccfab`
- Commit date: 2026-07-06
- Vector file: `test-vectors.json`
- Vector file Git blob SHA-1: `f63ea7c7e88fb6fc3742d46b2453371ef9661c61`
- Vector file size at the pinned commit: 122,735 bytes
- Reference implementation lockfile blob SHA-1: `fa84a3f671674cd5ef1099b669c53755620ae245`

Immutable vector URL:

`https://raw.githubusercontent.com/hpkewg/hpke-pq/6433c8fce0b8b749dfc86c1095081a88698ccfab/test-vectors.json`

The pinned working repository contains the PQ/hybrid HPKE draft text and its corresponding vector set. Before describing any test result as draft-05 conformance, compare the pinned draft text at this commit with the exact Datatracker revision and record any divergence.

## Reference implementation dependency caveat

The repository's `reference-implementation/Cargo.toml` currently declares:

- `ml-kem = 0.3.0-pre.1`
- `concrete-hybrid-kem` from the CFRG Git repository

The pinned reference lockfile resolves the latter to commit:

`e76e1939fb5bec71d3d6c206de20ca2c008f1f80`

This is a separate reference implementation and dependency set. Do not treat its old pre-release ML-KEM dependency as interchangeable with AEGIS-PQ's pinned `ml-kem 0.3.4`. Preserve both dependency graphs and report which implementation produced each result.

## Required harness behavior

1. Fetch the immutable vector URL, verify its exact byte length and Git blob identity, and fail closed on mismatch.
2. Parse vectors without silently skipping unknown KEM, KDF, AEAD, or mode identifiers.
3. For each supported vector, reproduce the deterministic recipient and ephemeral key material and compare:
   - encapsulated key;
   - KEM shared secret;
   - HPKE key, base nonce, and exporter secret;
   - every ciphertext and exporter output.
4. Mark unsupported suites separately from failed vectors. Never count skipped vectors as passes.
5. Add negative tests for malformed key material, wrong suite/context, wrong AAD, and modified ciphertext.
6. Record the exact Rust toolchain, crate versions, Cargo.lock, vector commit, vector hash, and per-vector outcome in CI artifacts.

## Current candidate limitation

The isolated smoke crate uses RustCrypto `hpke 0.15.2`, while its published documentation describes PQ support against draft-04. The existence of draft-05 vectors does not establish compatibility. Run the vector harness and report the actual results; do not assume that unchanged-looking identifiers imply wire or derivation compatibility.

The current four smoke tests remain round-trip/AAD tests only. They are not vector tests and do not establish sender authentication, forward secrecy, replay protection, service identity, or production security.

## Acceptance gate

This milestone is complete only when at least one exact supported draft-05 vector is reproduced byte-for-byte from independently pinned inputs, unsupported vectors are explicitly enumerated, negative tests pass, and the resulting lockfile and evidence artifact are reviewable. A complete suite claim requires every applicable vector to be accounted for.
