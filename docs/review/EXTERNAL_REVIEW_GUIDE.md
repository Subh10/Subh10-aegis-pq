# AEGIS-PQ Discover — external technical review guide

## Purpose

This guide is for an independent Rust, cryptography, or application-security engineer reviewing the current AEGIS-PQ Discover source-reference scanner. The goal is to identify correctness gaps, unsafe assumptions, and missing adversarial tests—not to endorse the product or certify cryptographic security.

## Review scope

Please inspect these components:

- `crates/aegis-pq-core/src/source.rs` — lexical source-reference detection and comment/string masking
- `crates/aegis-pq-core/src/bin/aegis-pq-discover.rs` — recursive, bounded source-tree scan and CLI behavior
- `crates/aegis-pq-core/src/classification_registry.rs` — package classification and provenance
- `crates/aegis-pq-core/src/inventory.rs` — evidence model and report schema
- `benchmarks/source-scanner/manifest.json` and `benchmarks/source-scanner/run.py` — pinned source corpus, labels, and metric calculation

The CLI is intended to produce evidence about recognized Cargo package declarations/lockfile entries and selected lexical Rust crate-path references. It does not prove that a dependency is used at runtime, that a particular cryptographic operation is executed, or that a project is secure or quantum-safe.

## Current benchmark evidence

The committed manifest contains 60 complete source files across 15 upstream repositories, each pinned to an immutable commit. The latest measured run is:

- 47 true positives
- 0 false positives
- 0 false negatives
- Precision and recall: 1.00 within this manually labelled corpus
- Specificity: not measured; no true-negative universe is defined

Reproduction and full per-file output:

- [60-file benchmark workflow run](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/47540127279)
- [Machine-readable result summary](../benchmarks/source-scanner/results/2026-12-05-60-file-summary.json)
- [Full benchmark artifact](https://github.com/Subh10/Subh10-aegis-pq/actions/runs/47540127279/artifacts/15941207196)
- [Pinned corpus manifest](../benchmarks/source-scanner/manifest.json)

These are regression measurements on a deliberately selected sample, not estimates of ecosystem-wide accuracy. Labels were manually reviewed for this project and have not been independently audited.

## Known limitations to examine

1. **Lexical rather than syntactic analysis.** The scanner masks comments and string literals, then searches identifiers followed by `::`. It does not use the Rust parser, resolve names, or understand scopes.
2. **Nested path heuristic.** A regression test now checks that paths such as `wrapper::ml_kem::LocalModuleType`, `outer :: inner :: rsa :: LocalKey`, and `module::curve25519_dalek::Scalar` are not reported as crate-root references. This is a lexical heuristic, not Rust name resolution. Please review its edge cases, especially false negatives and unusual path syntax.
3. **No alias or import resolution.** Cargo dependency renames, `use` aliases, re-exports, macros, generated code, and indirect references are not semantically resolved by this source scanner.
4. **No execution evidence.** A source path is evidence of a textual reference, not proof of a call, reachable code, runtime use, or cryptographic operation.
5. **Adversarial lexical fixtures.** Unit tests cover nested modules, absolute crate paths, comments and nested comments, normal/raw strings, byte/raw-byte strings, lifetimes, escaped character literals, raw identifiers, macro token streams, CRLF, and Unicode line references. These fixtures are regression tests, not proof of complete Rust lexical correctness.
6. **Bounded scan.** The CLI limits files, filesystem entries, per-file bytes, and aggregate source bytes; it skips symlinks and common build/cache directories. Please assess boundary conditions and error handling.
7. **Narrow classification registry.** Only explicitly supported package names are classified. Unknown packages remain unclassified; absence of a finding must not be interpreted as absence of cryptography.

## Questions for the reviewer

- Can crafted Rust source cause systematic false positives or false negatives in comment, nested-comment, normal-string, byte-string, raw-string, raw-byte-string, character-literal, lifetime, macro, absolute-path, and nested-module contexts?
- Are line references stable and correct for Unicode and CRLF input?
- Are there path traversal, symlink, resource-exhaustion, or malformed-UTF-8 concerns in the CLI's traversal and input handling?
- Does the scanner make any inference that is stronger than the evidence supports?
- Are the benchmark labels correct at every pinned commit? Are the selected examples sufficiently diverse, and what important cases are missing?
- Which tests should be added before describing the source scanner as suitable for broader production use?

## Reproduction

From the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p aegis-pq-core --bin aegis-pq-discover
```

For the upstream corpus, follow the exact clone and checkout pins in `.github/workflows/source-scanner-benchmark.yml`, then run:

```sh
python3 benchmarks/source-scanner/run.py \
  --discover-bin target/release/aegis-pq-discover \
  --repos-dir benchmark-repos
```

The runner verifies each repository's `HEAD` against the immutable SHA in `manifest.json` before scanning.

## Requested review output

Please provide:

- Findings with severity and affected file/line
- A concise explanation of impact and a reproducible example or test
- Recommended remediation, including any compatibility trade-offs
- An explicit statement of what you did and did not review

A review of this guide or benchmark alone is not an independent security audit, cryptographic validation, FIPS validation, or certification.
