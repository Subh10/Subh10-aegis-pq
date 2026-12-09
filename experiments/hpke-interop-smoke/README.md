# AEGIS-PQ experimental HPKE smoke harness

<font color="red">Experimental only — not a protocol implementation.</font>

This standalone Rust crate is deliberately outside the root Cargo workspace. It does not alter AEGIS-PQ's production/default dependency graph, public APIs, or wire behavior.

## Scope

The harness pins RustCrypto `hpke = 0.15.2` and enables only the features needed for:

- ML-KEM-768 with HKDF-SHA-256 and AES-128-GCM.
- ML-KEM-768 + P-256 hybrid KEM with HKDF-SHA-256 and AES-128-GCM.
- Sender/receiver base-mode round trips.
- Rejection of altered associated data.

Base mode is intentionally unauthenticated: a successful decrypt does not establish sender identity. These tests do not implement client authentication, recipient-key authentication, response binding, replay prevention, idempotency, forward secrecy, or a service-key directory.

## Important draft-version limitation

The published `hpke 0.15.2` crate documentation says its pure PQ KEM support follows `draft-ietf-hpke-pq-04`. It documents hybrid KEMs against separate hybrid drafts. The current AEGIS-PQ assessment is tracking `draft-ietf-hpke-pq-05`.

Therefore, these smoke tests are only an API/round-trip probe. **They do not establish draft-05 interoperability or conformance.** Do not describe passing them as passing the draft-05 test vectors.

## Run locally

From the repository root:

```sh
cargo test --manifest-path experiments/hpke-interop-smoke/Cargo.toml
```

The first run resolves dependencies and creates a local `Cargo.lock` in this standalone crate. Before accepting any CI result as reproducible, commit the generated lockfile and change CI to use `--locked`. This initial scaffold intentionally does not claim a lockfile-pinned or CI-validated build.

## Next gates

1. Generate and review the standalone Cargo.lock; inspect the complete dependency graph and licenses.
2. Pin the exact `hpkewg/hpke-pq` source commit and draft-05 JSON vector file hash.
3. Add deterministic vector tests only after confirming the library exposes the required deterministic encapsulation path without unsafe or unreviewed APIs.
4. Run the same vectors against the working-group reference implementation and compare outputs.
5. Record vector-by-vector results; partial vector coverage must not be called full conformance.
6. Benchmark only after the vector and cross-implementation checks are reproducible.

No production protocol behavior, stable wire format, FIPS validation, certification, security audit, or production readiness is claimed.
