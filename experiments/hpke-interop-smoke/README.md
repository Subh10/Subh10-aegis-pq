# AEGIS-PQ experimental HPKE interoperability harness

**Experimental research only — not a protocol implementation and not the selected AEGIS-PQ construction.**

This standalone Rust crate is outside the root Cargo workspace. It must remain isolated from the production/default dependency graph, public APIs, and wire behavior. The controlling protocol decision requires forward secrecy and therefore rejects static-recipient HPKE as the final construction. See the [protocol decision record](https://github.com/Subh10/Subh10-aegis-pq/blob/docs/protocol-construction-decision-record/docs/protocol/PROTOCOL_CONSTRUCTION_DECISION_RECORD.md).

## Current pinned candidate and result

The candidate pins RustCrypto `hpke = 0.15.2` and `ml-kem = 0.3.4`. The vector source is pinned to `hpkewg/hpke-pq` commit `6433c8fce0b8b749dfc86c1095081a88698ccfab`; the manifest records the vector file size and Git blob identity. The candidate's committed Cargo.lock and CI `--locked` execution are required for reproducibility.

Latest recorded candidate workflow: [run 48427640877](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/48427640877), candidate commit `1b2d184626a302840896972b19bcf38b8d88dd09`.

- Candidate harness: **23 passed, 0 failed**.
- Candidate deterministic vector comparisons: **11/13 passed**.
- Unsupported candidate vectors: index 0 (ML-KEM-512; no `MlKem512` type in the pinned candidate API) and index 9 (X448; no X448 KEM implementation in the pinned candidate).
- Separate pinned working-group reference verifier: **13/13 passed**. This is a result for the reference implementation only, not the candidate.

The candidate matches the supported vector outputs, including the X25519 private-key serialization after applying RFC 7748 scalar clamping. The exact comparison scope and per-vector classification are in [INTEROP_VECTOR_MANIFEST.md](INTEROP_VECTOR_MANIFEST.md). These results apply only to the pinned vectors and implementation versions.

## What the experiment establishes—and does not

It provides reproducible candidate smoke tests, exact comparisons for 11 supported vectors, negative AAD/info/ciphertext checks, and a separately pinned reference-verifier result.

It does **not** establish:
- full draft-05 conformance or support for all 13 vectors;
- sender/client/service authentication (HPKE Base mode is unauthenticated);
- authenticated service-key distribution or a trusted key directory;
- forward secrecy against later compromise of a static recipient private key;
- response authentication or request/response binding;
- replay protection, durable idempotency, or exactly-once external side effects;
- a stable production wire format, FIPS validation/certification, or independent security approval.

The reference verifier's 13/13 result must never be described as 13/13 candidate support. Do not add an unsupported suite by ad hoc cryptographic patching merely to increase the vector count.

## Reproduce

```sh
HPKE_PQ_VECTOR_PATH=/absolute/path/to/test-vectors.json \
  cargo test --manifest-path experiments/hpke-interop-smoke/Cargo.toml --locked
```

Use the workflow's immutable vector source and verify its recorded size/hash before execution. Inspect the committed lockfile and resolved dependency graph; do not regenerate dependencies during a locked validation run.

## Acceptance gates

1. Current PR-head workflow passes with `--locked`; the committed lockfile and dependency graph are reviewed.
2. The manifest records every vector's candidate support status and the independent reference result separately.
3. Candidate tests fail closed for altered AAD, altered `info`, modified ciphertext, wrong recipient key, and unsupported suite/context.
4. Test methodology and exact vector comparisons receive independent cryptographic review.
5. The experiment remains isolated and is not promoted to a production protocol or wire format.

**Disposition:** keep this PR draft-only and research-only. Its vector results do not override the mandatory forward-secrecy requirement or close the service-key distribution and response-authentication gates.