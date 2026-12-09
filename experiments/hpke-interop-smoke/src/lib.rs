//! Experimental HPKE library smoke tests.
//!
//! These tests exercise crate-level sender/receiver round trips only. They are
//! NOT draft-05 conformance tests, published-vector tests, authentication tests,
//! forward-secrecy tests, or approval of a wire protocol.

use hpke::{
    aead::AesGcm128,
    kdf::HkdfSha256,
    kem::{Kem as KemTrait, MlKem768, MlKem768P256},
    setup_receiver, setup_sender, OpModeR, OpModeS,
};

const INFO: &[u8] = b"AEGIS-PQ experimental HPKE smoke test; not a wire protocol";
const AAD: &[u8] = b"test-only authenticated metadata";
const PLAINTEXT: &[u8] = b"payload visible only to the HPKE recipient";

fn base_mode_round_trip<K: KemTrait>() {
    // Base mode deliberately provides no sender identity authentication.
    let (recipient_sk, recipient_pk) = K::gen_keypair();

    let (encapped_key, mut sender) =
        setup_sender::<AesGcm128, HkdfSha256, K>(&OpModeS::Base, &recipient_pk, INFO)
            .expect("sender setup should accept generated recipient key");

    let ciphertext = sender
        .seal(PLAINTEXT, AAD)
        .expect("sender should encrypt test payload");

    let mut receiver =
        setup_receiver::<AesGcm128, HkdfSha256, K>(
            &OpModeR::Base,
            &recipient_sk,
            &encapped_key,
            INFO,
        )
        .expect("receiver setup should accept sender encapsulation");

    let plaintext = receiver
        .open(&ciphertext, AAD)
        .expect("receiver should authenticate and decrypt test payload");

    assert_eq!(plaintext.as_slice(), PLAINTEXT);
}

fn altered_aad_must_fail<K: KemTrait>() {
    let (recipient_sk, recipient_pk) = K::gen_keypair();

    let (encapped_key, mut sender) =
        setup_sender::<AesGcm128, HkdfSha256, K>(&OpModeS::Base, &recipient_pk, INFO)
            .expect("sender setup should succeed");

    let ciphertext = sender
        .seal(PLAINTEXT, AAD)
        .expect("sender should encrypt test payload");

    let mut receiver =
        setup_receiver::<AesGcm128, HkdfSha256, K>(
            &OpModeR::Base,
            &recipient_sk,
            &encapped_key,
            INFO,
        )
        .expect("receiver setup should succeed");

    assert!(
        receiver.open(&ciphertext, b"altered metadata").is_err(),
        "altered AAD must not authenticate"
    );
}

#[test]
fn ml_kem_768_base_mode_round_trip() {
    base_mode_round_trip::<MlKem768>();
}

#[test]
fn ml_kem_768_base_mode_rejects_altered_aad() {
    altered_aad_must_fail::<MlKem768>();
}

#[test]
fn ml_kem_768_p256_hybrid_base_mode_round_trip() {
    base_mode_round_trip::<MlKem768P256>();
}

#[test]
fn ml_kem_768_p256_hybrid_base_mode_rejects_altered_aad() {
    altered_aad_must_fail::<MlKem768P256>();
}
