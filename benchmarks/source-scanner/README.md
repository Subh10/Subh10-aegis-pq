# Source scanner benchmark

This is a reproducible, deliberately narrow benchmark for AEGIS-PQ's lexical
Rust source-reference scanner. It compares the scanner's
`source-api-reference` findings against manually reviewed package labels for
four complete upstream source files pinned to immutable Git commits.

## Prepare the pinned repositories

Clone the repositories into a directory using the exact folder names below,
then check out the listed commits. The runner does not clone or access the
network.

| Local directory | Upstream repository | Pinned commit |
|---|---|---|
| `signatures` | [RustCrypto/signatures](https://github.com/RustCrypto/signatures) | `69d25bc5ba2f1512104e0341e1155801af28d053` |
| `rsa` | [RustCrypto/RSA](https://github.com/RustCrypto/RSA) | `90fb18719b3bf1bcf3ed008e7cdc73d4d68bec5b` |
| `x25519-dalek` | [dalek-cryptography/x25519-dalek](https://github.com/dalek-cryptography/x25519-dalek) | `2ddda07333e5028698d8618428c783264ae38b40` |
| `rustls-provider-rustcrypto-pq` | [ctf16/rustls-provider-rustcrypto-pq](https://github.com/ctf16/rustls-provider-rustcrypto-pq) | `ca7acfa4d980ef70a2f3ed3eac52ae198e656609` |

Example preparation:

```sh
mkdir -p /tmp/aegis-pq-benchmark
git clone https://github.com/RustCrypto/signatures /tmp/aegis-pq-benchmark/signatures
git -C /tmp/aegis-pq-benchmark/signatures checkout 69d25bc5ba2f1512104e0341e1155801af28d053
# Repeat for the other three repositories using the manifest pins.
```

Build the scanner from the AEGIS-PQ workspace:

```sh
cargo build --release -p aegis-pq-core --bin aegis-pq-discover
```

Run the benchmark:

```sh
python3 benchmarks/source-scanner/run.py \
  --discover-bin target/release/aegis-pq-discover \
  --repos-dir /tmp/aegis-pq-benchmark
```

The script verifies every checkout's exact HEAD commit before scanning. It
reports TP, FP, FN, precision and recall for the explicitly audited files.
It exits non-zero if any false positive or false negative is found.

## Ground-truth scope and interpretation

The reviewed labels are in `manifest.json`. Each listed file is treated as a
complete labelled unit: a detected supported package reference in that file
must appear in its expected package set. Findings outside the listed files
are ignored. A package not represented in the scanner's supported registry
cannot be measured by this benchmark.

This dataset contains four files from four repositories. It is a useful
regression and reproducibility check, not a representative sample of Rust
projects. It does not establish ecosystem-wide precision, recall, specificity,
security, runtime use, cryptographic correctness, or quantum safety. True
negatives and specificity are intentionally not reported because no defensible
universe of negative package/file pairs is defined. Review the labels whenever
the pinned source revision or scanner's supported package set changes.
