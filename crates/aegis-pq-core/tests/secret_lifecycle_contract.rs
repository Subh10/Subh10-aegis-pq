#![cfg(feature = "ml-kem-aead")]

use aegis_pq_core::{
    ml_kem::{encapsulate, generate_keypair},
    ml_kem_aead::{MlKemAeadPlaintext, open, seal},
    ml_kem_kdf::{MlKem768DerivedKey, derive_key},
};
use zeroize::ZeroizeOnDrop;

// Compile-time contract: these wrappers must retain their ZeroizeOnDrop
// implementation. This is a type-level regression check, not proof that every
// compiler temporary, register, backend copy, or caller-created copy is erased.
fn assert_zeroize_on_drop<T: ZeroizeOnDrop>() {}

#[test]
fn shared_secret_derived_key_and_plaintext_are_zeroize_on_drop() {
    assert_zeroize_on_drop::<aegis_pq_core::ml_kem::MlKem768SharedSecret>();
    assert_zeroize_on_drop::<MlKem768DerivedKey>();
    assert_zeroize_on_drop::<MlKemAeadPlaintext>();
}

#[test]
fn secret_and_plaintext_bytes_are_available_through_scoped_borrows() {
    let (_private_key, public_key) = generate_keypair();
    let (_kem_ciphertext, shared_secret) = encapsulate(&public_key);
    let derived_key = derive_key(&shared_secret, b"lifecycle-test-salt", b"lifecycle-test/v1")
        .expect("valid KDF inputs");

    // The closure observes bytes without exposing a public byte-extraction API.
    assert!(shared_secret.with_bytes(|bytes| !bytes.is_empty()));
    assert!(derived_key.with_bytes(|bytes| bytes.len() == 32));

    let sealed = seal(&derived_key, b"lifecycle-test/metadata", b"short-lived plaintext")
        .expect("seal");
    let plaintext = open(&derived_key, b"lifecycle-test/metadata", &sealed).expect("open");
    assert!(plaintext.with_bytes(|bytes| bytes == b"short-lived plaintext"));
}

// Deliberately no ZeroizeOnDrop assertion is made for MlKem768PrivateKey here:
// its wrapper delegates storage and destruction behavior to the pinned
// RustCrypto DecapsulationKey768 type. That backend contract needs a separate
// source-level review before AEGIS-PQ makes a stronger claim.
