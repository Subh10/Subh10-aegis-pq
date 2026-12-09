# AEGIS-PQ experimental HPKE vector harness

**Experimental only — not a protocol implementation.**

This standalone Rust crate is outside the root Cargo workspace. It does not alter AEGIS-PQ's production/default dependency graph, public APIs, or wire behavior.

## Current coverage

The harness pins RustCrypto `hpke = 0.15.2` and enables:

- Pure ML-KEM-768 with HKDF-SHA-256 and AES-128-GCM.
- ML-KEM-768 + P-256 hybrid round-trip smoke tests.
- Base-mode sender/receiver round trips and altered-AAD rejection.
- One deterministic vector from the pinned HPKE-PQ vector file (index 1; KEM 0x0041, KDF 0x0001, AEAD 0x0001).

The deterministic vector test compares recipient private/public key derivation, KEM shared secret, encapsulated key, all ten sequence ciphertexts, receiver-opened plaintexts, and all five exporter outputs.

**Observed CI result:** run [48357119456](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48357119456), commit `97b6993940e7f12fa3b4f1b3cfaf6b2480961037`: 5 tests passed, including the single pinned vector test. The vector file's pinned byte length and Git blob identity were also verified. This is one vector out of thirteen, not complete vector-suite conformance.

## Draft-version limitation

RustCrypto `hpke 0.15.2` documentation describes pure PQ KEM support against draft-04. The pinned vector set is from the HPKE-PQ working repository commit recorded in `INTEROP_VECTOR_MANIFEST.md`. A successful single vector is evidence of compatibility for that exact case only; it does not establish complete draft-05 conformance or interoperability across the other suites.

Base mode is intentionally unauthenticated: successful decryption does not establish sender identity. These tests do not implement client authentication, recipient-key authentication, response binding, replay prevention, idempotency, forward secrecy, or a service-key directory.

## Reproduce locally

Fetch and verify the pinned vector file as the workflow does, then run:

```sh
HPKE_PQ_VECTOR_PATH=/absolute/path/to/test-vectors.json \
  cargo test --manifest-path experiments/hpke-interop-smoke/Cargo.toml --locked
```

CI currently generates and uploads the experiment lockfile and dependency graph. The lockfile is not yet committed; dependency resolution is therefore captured as an artifact, not fixed in the repository.

## Next gates

1. Commit and review the generated lockfile; switch CI to `--locked` without regenerating.
2. Reproduce every applicable vector or explicitly account for each unsupported suite.
3. Add malformed-key, wrong-suite/context, modified-ciphertext, and negative-input tests.
4. Cross-check against the separately pinned working-group reference implementation and report its dependency versions.
5. Have an independent cryptographic reviewer inspect the vector methodology and implementation.

No production protocol behavior, stable wire format, FIPS validation, certification, independent security audit, or production readiness is claimed.
