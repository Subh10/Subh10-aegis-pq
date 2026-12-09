#![no_main]

use aegis_pq_core::ml_kem::{decapsulate, generate_keypair, MlKem768Ciphertext};
use libfuzzer_sys::fuzz_target;

// FIPS 203 ML-KEM-768 encapsulation ciphertext size.
const CIPHERTEXT_LEN: usize = 1088;

fuzz_target!(|data: &[u8]| {
    // The public typed API accepts exactly CIPHERTEXT_LEN bytes. Reject
    // oversized fuzzer inputs instead of silently discarding their suffix.
    if data.len() > CIPHERTEXT_LEN {
        return;
    }

    // Short inputs are zero-padded to construct the exact-size ciphertext.
    // This exercises ciphertext contents and implicit rejection, not a
    // variable-length wire parser or framing layer.
    let mut encoded = [0_u8; CIPHERTEXT_LEN];
    encoded[..data.len()].copy_from_slice(data);
    let ciphertext: MlKem768Ciphertext = encoded
        .as_slice()
        .try_into()
        .expect("the buffer has the ML-KEM-768 ciphertext length");

    let (private_key, _public_key) = generate_keypair();

    // FIPS 203 implicit rejection means arbitrary fixed-length ciphertexts
    // yield a shared secret rather than an authentication-style error.
    // The assertion checks the public API's fixed 32-byte result only.
    let shared_secret = decapsulate(&private_key, &ciphertext);
    shared_secret.with_bytes(|bytes| assert_eq!(bytes.len(), 32));
});
