#![no_main]

use aegis_pq_core::{
    ml_kem::{encapsulate, generate_keypair},
    ml_kem_aead::{MlKemAeadCiphertext, open},
    ml_kem_kdf::derive_key,
};
use libfuzzer_sys::fuzz_target;

const MAX_INPUT: usize = 1_048_576;
const NONCE_LEN: usize = 12;
const AAD_LENGTH_FIELD_LEN: usize = 2;
const MAX_AAD: usize = 4096;

fuzz_target!(|data: &[u8]| {
    // Input layout: nonce (12 bytes) || requested AAD length (u16 LE) ||
    // AAD || ciphertext. The requested AAD length is clamped to MAX_AAD.
    if data.len() > MAX_INPUT || data.len() < NONCE_LEN + AAD_LENGTH_FIELD_LEN {
        return;
    }

    // Generate a valid, independent key for each input. Fuzzed bytes control
    // only the public transport data and associated data passed to open().
    let (_private_key, public_key) = generate_keypair();
    let (_kem_ciphertext, shared_secret) = encapsulate(&public_key);
    let key = derive_key(&shared_secret, b"fuzz-salt", b"aegis-pq/fuzz/aead-open/v1")
        .expect("fixed bounded HKDF inputs");

    let requested_aad_len = u16::from_le_bytes([
        data[NONCE_LEN],
        data[NONCE_LEN + 1],
    ]) as usize;
    let aad_len = requested_aad_len.min(MAX_AAD);
    let payload_start = NONCE_LEN + AAD_LENGTH_FIELD_LEN;
    let split = payload_start.saturating_add(aad_len).min(data.len());
    let aad = &data[payload_start..split];
    let ciphertext_bytes = &data[split..];

    let mut nonce = [0_u8; NONCE_LEN];
    nonce.copy_from_slice(&data[..NONCE_LEN]);
    let ciphertext = MlKemAeadCiphertext::from_parts(nonce, ciphertext_bytes.to_vec());

    // Both authenticated success and ordinary rejection are valid outcomes.
    // The target asserts that arbitrary bounded input never panics.
    let _ = open(&key, aad, &ciphertext);
});
