# AEGIS-PQ experimental HPKE vector harness

**Experimental only — not a protocol implementation.**

This standalone Rust crate is outside the root Cargo workspace. It does not alter AEGIS-PQ's production/default dependency graph, public APIs, or wire behavior.

## Current coverage

The harness pins RustCrypto `hpke = 0.15.2` and matches `ml-kem = 0.3.4`. It includes:

- Pure ML-KEM-768 / HKDF-SHA-256 / AES-128-GCM (vector index 1).
- Pure ML-KEM-1024 / HKDF-SHA-384 / AES-256-GCM (vector index 2).
- ML-KEM-768 + P-256 / HKDF-SHA-256 / AES-128-GCM (vector index 3).
- Base-mode round trips; altered-AAD, altered-`info`, and modified-ciphertext rejection checks.
- Additional candidate smoke tests for X-Wing / HKDF-SHA-256 / ChaCha20-Poly1305 and ML-KEM-1024 + P-384 / HKDF-SHA-384 / AES-256-GCM. These are round-trip smoke tests, not yet deterministic vector matches.

Each of the three deterministic vector tests compares recipient key derivation, KEM shared secret, encapsulated key, ten ciphertexts, ten receiver-opened plaintexts, and five exporter outputs. The vector nonce field's 12-byte length is checked; nonce bytes, HPKE key, base nonce, and exporter secret are not independently compared.

**Observed CI result:** run [48361582632](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48361582632), commit `4eb0af0ef1d1c0c740e4ac2f557bf0dcaa605eed`: 9 tests passed, 0 failed. The test-only build cleanup is included in this passing run. The pinned vector file's byte length and Git blob identity were verified before tests.

This is **3 of 13 vectors**, not complete vector-suite conformance. For the hybrid vector, the candidate consumes the first 64 bytes of the vector's 160-byte `ikmE` input; exact encapsulated-key, shared-secret, ciphertext, and exporter comparisons pass. The remaining 96 bytes are not consumed by this candidate's RNG path.

## Draft-version limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ support against draft-04 and its hybrid implementation is based on separate hybrid drafts. Passing these three exact vectors is evidence for those cases only; it does not establish complete draft-05 conformance or general interoperability across all registered suites.

Base mode is intentionally unauthenticated: successful decryption does not establish sender identity. These tests do not implement client/service authentication, response binding, replay prevention, idempotency, forward secrecy, or a service-key directory.

## Reproduce locally

Fetch and verify the pinned vector file as the workflow does, then run:

```sh
HPKE_PQ_VECTOR_PATH=/absolute/path/to/test-vectors.json \
  cargo test --manifest-path experiments/hpke-interop-smoke/Cargo.toml --locked
```

CI currently generates and uploads the experiment lockfile and dependency graph. The lockfile is not yet committed; dependency resolution is captured as an artifact, not fixed in the repository. Latest artifact: `16314155193` (SHA-256 `915e614884616b4c2d2e62c4f5de9ba219de18348d3b8d0ca34d5d0d64ea74c2`).

## Next gates

1. Commit and review the generated lockfile; switch CI to `--locked` without regenerating.
2. Account for all 13 vectors: reproduce supported cases and enumerate unsupported suites.
3. Add malformed-key, wrong-suite/context, modified-ciphertext, and negative-input tests.
4. Cross-check against the separately pinned working-group reference implementation.
5. Have an independent cryptographic reviewer inspect the vector methodology and implementation.

No production protocol behavior, stable wire format, FIPS validation, certification, independent security audit, or production readiness is claimed.
