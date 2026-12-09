# Integrate API fuzzing

This directory contains bounded libFuzzer targets for the current opt-in
ML-KEM-768 → HKDF-SHA-256 → AES-256-GCM-SIV primitive API.

## Targets

- `aead_open`: generates a fresh real ML-KEM keypair and derived key for each
  input, then supplies fuzz-controlled nonce, associated data, and ciphertext
  bytes to the public `open` API. It accepts ordinary authentication failures
  and checks for crashes or panics on bounded inputs.
- `hkdf_inputs`: generates a real ML-KEM shared secret and exercises public
  HKDF derivation with fuzz-controlled salt and context, including empty and
  over-limit cases. It asserts the documented input-bound behavior.

Both targets cap input size. The fuzz harnesses use real cryptographic APIs,
not mocks; key generation is intentionally part of each iteration and makes
these smoke campaigns slower than pure parser fuzzing.

## Local use

Install a nightly Rust toolchain and cargo-fuzz, then run:

```sh
cd fuzz
cargo fuzz build
cargo fuzz run aead_open -- -max_total_time=60 -max_len=4096
cargo fuzz run hkdf_inputs -- -max_total_time=60 -max_len=4096
```

The pull-request workflow builds both targets and runs short 256-input smoke
campaigns. A passing smoke campaign is only evidence that those bounded
executions completed; it is not exhaustive fuzzing, a proof of memory safety,
a cryptographic audit, or protocol validation.

## Scope and limitations

These targets exercise API input handling only. They do not fuzz ML-KEM
decapsulation's encoded ciphertext parser, network framing, serialization,
peer authentication, replay handling, key-directory trust, compiler behavior,
or native backend internals. They do not establish side-channel resistance,
FIPS validation, production readiness, or complete secret erasure.

Keep the API experimental and opt-in. Protocol implementation remains gated
on independent cryptographic and protocol review.
