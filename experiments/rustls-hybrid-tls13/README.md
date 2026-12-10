# Rustls TLS 1.3 hybrid handshake experiment

This crate is intentionally outside the root Cargo workspace. It is an
interoperability/architecture experiment, not production AEGIS-PQ code.

## Scope

The integration test pins Rustls 0.23.48 and selects the AWS-LC crypto
provider with **only** X25519MLKEM768 in its key-exchange group list. It
runs a local TLS 1.3 client/server handshake through a TCP byte-forwarding
proxy. Both TLS peers assert the negotiated group, so a classical fallback
cannot silently pass this test.

The proxy forwards encrypted TCP bytes and does not possess TLS keys or
terminate the TLS session. This demonstrates the mechanics of a blind
pass-through topology in a local test; it does not prove deployment gateway
compatibility or that a real intermediary cannot access plaintext through
other channels.

## Run

From this directory:

    cargo test

The cross-implementation test requires OpenSSL 3.5.9 (or a compatible
OpenSSL 3.5.x build) on `PATH`. Set `OPENSSL_BIN` to its executable when it is
not on `PATH`. The GitHub Actions workflow builds the pinned OpenSSL 3.5.9
release and verifies that the TLS 1.3 group is available before running tests.

## Explicit non-goals and limitations

- No application protocol, authorization, replay/idempotency, or payload
  framing is implemented.
- No mutual TLS/client identity is tested; the fixture authenticates the
  local test server with a generated self-signed certificate.
- No TLS termination gateway, WAF, load balancer, production certificate
  lifecycle, resumption, 0-RTT, or downgrade behavior is tested. The
  OpenSSL/Rustls test is a focused local handshake check, not broad
  interoperability coverage across platforms or deployments.
- This test is not an RFC 10024 conformance claim, FIPS validation,
  certification, independent cryptographic review, or production approval.
- The applicable standard is RFC 10024: X25519MLKEM768 is TLS Supported Group
  codepoint 0x11EC; its client key share is 1216 bytes (1184-byte ML-KEM-768
  encapsulation key followed by a 32-byte X25519 ephemeral share), and the
  combined shared secret is 64 bytes (ML-KEM secret followed by X25519 secret).
  The OpenSSL/Rustls test captures the TLS records at the Rustls server and
  parses the plaintext ClientHello and ServerHello key_share extensions. It
  asserts group 0x11EC and the 1216-byte client and 1120-byte server share
  lengths. RFC 10024 defines the component encodings and order within those
  fixed-length shares; this parser does not independently identify or validate
  each component boundary/content. A successful OpenSSL-to-Rustls handshake
  provides cross-implementation interoperability evidence, but is not a
  standalone byte-level proof of component order. The 64-byte combined shared
  secret is internal to the key schedule and is not transmitted on the wire;
  its component order cannot be established by packet capture.

The experiment must remain isolated until the review and acceptance gates in
PRs #35 and #36 are satisfied.
