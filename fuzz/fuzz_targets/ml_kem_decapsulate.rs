#![no_main]

use aegis_pq_core::ml_kem::{decapsulate, generate_keypair, MlKem768Ciphertext};
use libfuzzer_sys::fuzz_target;

// FIPS 203 ML-KEM-768 encapsulation ciphertext size.
const CIPHERTEXT_LEN: usize = 1088;
const MAX_INPUT: usize = 4096;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT {
        return;
    }

    // Construct an exact-size typed ciphertext for the public decapsulation
    // API. Short inputs are zero-padded; long inputs are bounded above.
    // This exercises ciphertext contents and implicit rejection, not a
    // variable-length wire parser or framing layer.
    let mut encoded = [0_u8; CIPHERTEXT_LEN];
    let copied = data.len().min(CIPHERTEXT_LEN);
    encoded[..copied].copy_from_slice(&data[..copied]);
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
