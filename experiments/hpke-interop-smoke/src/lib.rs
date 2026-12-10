#![cfg(test)]

//! Experimental HPKE library smoke and pinned-vector tests.
//!
//! The vector test is a narrow candidate compatibility probe, not proof of
//! complete draft conformance, protocol security, or production readiness.

use hpke::{
    aead::{AesGcm128, AesGcm256, ChaCha20Poly1305},
    kdf::{HkdfSha256, HkdfSha384, KdfShake128, KdfShake256, KdfTurboShake128, KdfTurboShake256},
    kem::{Kem as KemTrait, MlKem768, MlKem768P256, MlKem1024, MlKem1024P384, XWing},
    setup_receiver, setup_sender, setup_sender_with_rng, Deserializable, OpModeR, OpModeS,
    Serializable,
};
use rand_core::{TryCryptoRng, TryRng};
use serde::Deserialize;
use std::convert::Infallible;

const INFO: &[u8] = b"AEGIS-PQ experimental HPKE smoke test; not a wire protocol";
const AAD: &[u8] = b"test-only authenticated metadata";
const PLAINTEXT: &[u8] = b"payload visible only to the HPKE recipient";

fn base_mode_round_trip<K: KemTrait>() {
    let (recipient_sk, recipient_pk) = K::gen_keypair();
    let (encapped_key, mut sender) =
        setup_sender::<AesGcm128, HkdfSha256, K>(&OpModeS::Base, &recipient_pk, INFO)
            .expect("sender setup should accept generated recipient key");
    let ciphertext = sender.seal(PLAINTEXT, AAD).expect("sender should encrypt");
    let mut wrong_info_receiver = setup_receiver::<AesGcm128, HkdfSha256, K>(
        &OpModeR::Base, &recipient_sk, &encapped_key, b"wrong HPKE info",
    ).expect("receiver setup with alternate info should parse");
    assert!(wrong_info_receiver.open(&ciphertext, AAD).is_err());
    let mut tamper_receiver = setup_receiver::<AesGcm128, HkdfSha256, K>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("receiver setup for tamper test");
    let mut altered_ciphertext = ciphertext.clone();
    altered_ciphertext[0] ^= 1;
    assert!(tamper_receiver.open(&altered_ciphertext, AAD).is_err());
    let mut receiver = setup_receiver::<AesGcm128, HkdfSha256, K>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("receiver setup should accept sender encapsulation");
    let plaintext = receiver.open(&ciphertext, AAD).expect("receiver should decrypt");
    assert_eq!(plaintext.as_slice(), PLAINTEXT);
}

fn altered_aad_must_fail<K: KemTrait>() {
    let (recipient_sk, recipient_pk) = K::gen_keypair();
    let (encapped_key, mut sender) =
        setup_sender::<AesGcm128, HkdfSha256, K>(&OpModeS::Base, &recipient_pk, INFO)
            .expect("sender setup should succeed");
    let ciphertext = sender.seal(PLAINTEXT, AAD).expect("sender should encrypt");
    let mut receiver = setup_receiver::<AesGcm128, HkdfSha256, K>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("receiver setup should succeed");
    assert!(receiver.open(&ciphertext, b"altered metadata").is_err());
}

#[test]
fn ml_kem_768_base_mode_round_trip() { base_mode_round_trip::<MlKem768>(); }

#[test]
fn ml_kem_768_base_mode_rejects_altered_aad() { altered_aad_must_fail::<MlKem768>(); }

#[test]
fn ml_kem_768_p256_hybrid_base_mode_round_trip() { base_mode_round_trip::<MlKem768P256>(); }

#[test]
fn ml_kem_768_p256_hybrid_base_mode_rejects_altered_aad() {
    altered_aad_must_fail::<MlKem768P256>();
}


#[test]
fn x_wing_hkdf_sha256_chacha20poly1305_base_mode_round_trip() {
    let (recipient_sk, recipient_pk) = XWing::gen_keypair();
    let (encapped_key, mut sender) =
        setup_sender::<ChaCha20Poly1305, HkdfSha256, XWing>(
            &OpModeS::Base, &recipient_pk, INFO,
        ).expect("X-Wing sender setup should succeed");
    let ciphertext = sender.seal(PLAINTEXT, AAD).expect("X-Wing seal");
    let mut wrong_info_receiver = setup_receiver::<ChaCha20Poly1305, HkdfSha256, XWing>(
        &OpModeR::Base, &recipient_sk, &encapped_key, b"wrong HPKE info",
    ).expect("X-Wing receiver setup with alternate info");
    assert!(wrong_info_receiver.open(&ciphertext, AAD).is_err());
    let mut tamper_receiver = setup_receiver::<ChaCha20Poly1305, HkdfSha256, XWing>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("X-Wing tamper receiver setup");
    let mut altered_ciphertext = ciphertext.clone();
    altered_ciphertext[0] ^= 1;
    assert!(tamper_receiver.open(&altered_ciphertext, AAD).is_err());
    let mut receiver = setup_receiver::<ChaCha20Poly1305, HkdfSha256, XWing>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("X-Wing receiver setup should succeed");
    let plaintext = receiver.open(&ciphertext, AAD).expect("X-Wing open");
    assert_eq!(plaintext.as_slice(), PLAINTEXT);
    assert!(receiver.open(&ciphertext, b"altered AAD").is_err());
}

#[test]
fn mlkem1024_p384_hkdf_sha384_aes256gcm_base_mode_round_trip() {
    let (recipient_sk, recipient_pk) = MlKem1024P384::gen_keypair();
    let (encapped_key, mut sender) =
        setup_sender::<AesGcm256, HkdfSha384, MlKem1024P384>(
            &OpModeS::Base, &recipient_pk, INFO,
        ).expect("ML-KEM-1024/P-384 sender setup should succeed");
    let ciphertext = sender.seal(PLAINTEXT, AAD).expect("hybrid seal");
    let mut wrong_info_receiver = setup_receiver::<AesGcm256, HkdfSha384, MlKem1024P384>(
        &OpModeR::Base, &recipient_sk, &encapped_key, b"wrong HPKE info",
    ).expect("ML-KEM-1024/P-384 alternate-info setup");
    assert!(wrong_info_receiver.open(&ciphertext, AAD).is_err());
    let mut tamper_receiver = setup_receiver::<AesGcm256, HkdfSha384, MlKem1024P384>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("ML-KEM-1024/P-384 tamper receiver setup");
    let mut altered_ciphertext = ciphertext.clone();
    altered_ciphertext[0] ^= 1;
    assert!(tamper_receiver.open(&altered_ciphertext, AAD).is_err());
    let mut receiver = setup_receiver::<AesGcm256, HkdfSha384, MlKem1024P384>(
        &OpModeR::Base, &recipient_sk, &encapped_key, INFO,
    ).expect("ML-KEM-1024/P-384 receiver setup should succeed");
    let plaintext = receiver.open(&ciphertext, AAD).expect("hybrid open");
    assert_eq!(plaintext.as_slice(), PLAINTEXT);
    assert!(receiver.open(&ciphertext, b"altered AAD").is_err());
}

#[derive(Deserialize)]
struct Vector {
    mode: u8,
    kem_id: u16,
    kdf_id: u16,
    aead_id: u16,
    info: String,
    #[serde(rename = "ikmE")]
    ikm_e: String,
    #[serde(rename = "ikmR")]
    ikm_r: String,
    #[serde(rename = "skRm")]
    sk_rm: String,
    #[serde(rename = "pkRm")]
    pk_rm: String,
    enc: String,
    shared_secret: String,
    encryptions: Vec<Encryption>,
    exports: Vec<Export>,
}

#[derive(Deserialize)]
struct Encryption {
    aad: String,
    ct: String,
    nonce: String,
    pt: String,
}

#[derive(Deserialize)]
struct Export {
    exporter_context: String,
    #[serde(rename = "L")]
    length: usize,
    exported_value: String,
}

fn decode_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0, "hex string must have even length");
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).expect("valid hex"))
        .collect()
}

/// Deterministic test-only RNG matching the reference harness convention:
/// each request consumes exactly the next bytes from the vector's ikmE.
struct FixedRng<'a> {
    remaining: &'a [u8],
}

impl TryRng for FixedRng<'_> {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        rand_core::utils::next_word_via_fill(self)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        rand_core::utils::next_word_via_fill(self)
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
        assert!(dest.len() <= self.remaining.len(), "vector RNG exhausted");
        let (taken, rest) = self.remaining.split_at(dest.len());
        dest.copy_from_slice(taken);
        self.remaining = rest;
        Ok(())
    }
}

impl TryCryptoRng for FixedRng<'_> {}

#[test]
fn pinned_draft05_mlkem768_hkdf_sha256_aes128gcm_vector() {
    // Vector index 1: mode=Base, KEM=0x0041, KDF=0x0001, AEAD=0x0001.
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vector file");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(1).expect("vector index 1 exists");

    assert_eq!((vector.mode, vector.kem_id, vector.kdf_id, vector.aead_id), (0, 0x0041, 1, 1));

    let ikm_r = decode_hex(&vector.ikm_r);
    let expected_sk = decode_hex(&vector.sk_rm);
    let expected_pk = decode_hex(&vector.pk_rm);
    let (recipient_sk, recipient_pk) = MlKem768::derive_keypair(&ikm_r);
    assert_eq!(recipient_sk.to_bytes().as_slice(), expected_sk.as_slice(), "recipient private-key derivation");
    assert_eq!(recipient_pk.to_bytes().as_slice(), expected_pk.as_slice(), "recipient public-key derivation");

    let ikm_e = decode_hex(&vector.ikm_e);
    let expected_shared_secret = decode_hex(&vector.shared_secret);
    let mut kem_rng = FixedRng { remaining: &ikm_e };
    let (shared_secret, encapped) =
        MlKem768::encap_with_rng(&recipient_pk, None, &mut kem_rng)
            .expect("deterministic ML-KEM encapsulation");
    assert_eq!(shared_secret.0.as_slice(), expected_shared_secret);
    assert_eq!(encapped.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(kem_rng.remaining.is_empty(), "KEM must consume the complete ikmE input");

    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<AesGcm128, HkdfSha256, MlKem768>(
            &OpModeS::Base, &recipient_pk, &info, &mut sender_rng,
        ).expect("deterministic HPKE sender setup");
    assert_eq!(sender_enc.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(sender_rng.remaining.is_empty(), "sender setup must consume the complete ikmE input");

    let encapped_for_receiver =
        <MlKem768 as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode vector encapsulation");
    let mut receiver =
        setup_receiver::<AesGcm128, HkdfSha256, MlKem768>(
            &OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info,
        ).expect("HPKE receiver setup");

    for (index, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("HPKE seal");
        assert_eq!(ciphertext, expected_ciphertext, "ciphertext mismatch at sequence {index}");

        let opened = receiver.open(&expected_ciphertext, &aad).expect("HPKE open");
        assert_eq!(opened, plaintext, "plaintext mismatch at sequence {index}");

        // The vector nonce is the sequence-derived nonce. Ciphertext equality
        // above validates the same nonce/key/AAD combination end-to-end.
        assert_eq!(decode_hex(&encryption.nonce).len(), 12);
    }

    for export in &vector.exports {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("HPKE exporter");
        assert_eq!(output, decode_hex(&export.exported_value));
    }
}


#[test]
fn pinned_mlkem1024_hkdf_sha384_aes256gcm_vector() {
    // Vector index 2: mode=Base, KEM=0x0042, KDF=0x0002, AEAD=0x0002.
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vector file");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(2).expect("vector index 2 exists");

    assert_eq!((vector.mode, vector.kem_id, vector.kdf_id, vector.aead_id), (0, 0x0042, 2, 2));

    let ikm_r = decode_hex(&vector.ikm_r);
    let expected_sk = decode_hex(&vector.sk_rm);
    let expected_pk = decode_hex(&vector.pk_rm);
    let (recipient_sk, recipient_pk) = MlKem1024::derive_keypair(&ikm_r);
    assert_eq!(recipient_sk.to_bytes().as_slice(), expected_sk.as_slice());
    assert_eq!(recipient_pk.to_bytes().as_slice(), expected_pk.as_slice());

    let ikm_e = decode_hex(&vector.ikm_e);
    let expected_shared_secret = decode_hex(&vector.shared_secret);
    let mut kem_rng = FixedRng { remaining: &ikm_e };
    let (shared_secret, encapped) =
        MlKem1024::encap_with_rng(&recipient_pk, None, &mut kem_rng)
            .expect("deterministic ML-KEM-1024 encapsulation");
    assert_eq!(shared_secret.0.as_slice(), expected_shared_secret.as_slice());
    assert_eq!(encapped.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(kem_rng.remaining.is_empty(), "KEM must consume the complete ikmE input");

    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<AesGcm256, HkdfSha384, MlKem1024>(
            &OpModeS::Base, &recipient_pk, &info, &mut sender_rng,
        ).expect("deterministic HPKE sender setup");
    assert_eq!(sender_enc.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(sender_rng.remaining.is_empty(), "sender setup must consume the complete ikmE input");

    let encapped_for_receiver =
        <MlKem1024 as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode vector encapsulation");
    let mut receiver =
        setup_receiver::<AesGcm256, HkdfSha384, MlKem1024>(
            &OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info,
        ).expect("HPKE receiver setup");

    for (index, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("HPKE seal");
        assert_eq!(ciphertext, expected_ciphertext, "ciphertext mismatch at sequence {index}");
        let opened = receiver.open(&expected_ciphertext, &aad).expect("HPKE open");
        assert_eq!(opened, plaintext, "plaintext mismatch at sequence {index}");
        assert_eq!(decode_hex(&encryption.nonce).len(), 12);
    }

    for export in &vector.exports {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("HPKE exporter");
        assert_eq!(output, decode_hex(&export.exported_value));
    }
}


#[test]
fn pinned_mlkem768_p256_hkdf_sha256_aes128gcm_vector() {
    // Vector index 3: mode=Base, KEM=0x0050, KDF=0x0001, AEAD=0x0001.
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vector file");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(3).expect("vector index 3 exists");

    assert_eq!((vector.mode, vector.kem_id, vector.kdf_id, vector.aead_id), (0, 0x0050, 1, 1));

    let ikm_r = decode_hex(&vector.ikm_r);
    let expected_sk = decode_hex(&vector.sk_rm);
    let expected_pk = decode_hex(&vector.pk_rm);
    let (recipient_sk, recipient_pk) = MlKem768P256::derive_keypair(&ikm_r);
    assert_eq!(recipient_sk.to_bytes().as_slice(), expected_sk.as_slice());
    assert_eq!(recipient_pk.to_bytes().as_slice(), expected_pk.as_slice());

    let ikm_e = decode_hex(&vector.ikm_e);
    let expected_shared_secret = decode_hex(&vector.shared_secret);
    let mut kem_rng = FixedRng { remaining: &ikm_e };
    let (shared_secret, encapped) =
        MlKem768P256::encap_with_rng(&recipient_pk, None, &mut kem_rng)
            .expect("deterministic ML-KEM-768/P-256 encapsulation");
    assert_eq!(shared_secret.0.as_slice(), expected_shared_secret.as_slice());
    // The candidate consumes the first 64 bytes; the pinned vector supplies 160. Keep this difference explicit while requiring the cryptographic outputs to match.
    assert_eq!(kem_rng.remaining.len(), 96);
    assert_eq!(encapped.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());

    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<AesGcm128, HkdfSha256, MlKem768P256>(
            &OpModeS::Base, &recipient_pk, &info, &mut sender_rng,
        ).expect("deterministic HPKE sender setup");
    assert_eq!(sender_enc.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert_eq!(sender_rng.remaining.len(), 96);

    let encapped_for_receiver =
        <MlKem768P256 as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode vector encapsulation");
    let mut receiver =
        setup_receiver::<AesGcm128, HkdfSha256, MlKem768P256>(
            &OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info,
        ).expect("HPKE receiver setup");

    for (index, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("HPKE seal");
        assert_eq!(ciphertext, expected_ciphertext, "ciphertext mismatch at sequence {index}");
        let opened = receiver.open(&expected_ciphertext, &aad).expect("HPKE open");
        assert_eq!(opened, plaintext, "plaintext mismatch at sequence {index}");
        assert_eq!(decode_hex(&encryption.nonce).len(), 12);
    }

    for export in &vector.exports {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("HPKE exporter");
        assert_eq!(output, decode_hex(&export.exported_value));
    }
}


#[test]
fn pinned_xwing_hkdf_sha256_chacha20poly1305_vector() {
    // Vector index 4: mode=Base, KEM=0x647a, KDF=0x0001, AEAD=0x0003.
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vectors");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(4).expect("vector index 4 exists");

    assert_eq!((vector.mode, vector.kem_id, vector.kdf_id, vector.aead_id), (0, 0x647a, 1, 3));

    let ikm_r = decode_hex(&vector.ikm_r);
    let expected_sk = decode_hex(&vector.sk_rm);
    let expected_pk = decode_hex(&vector.pk_rm);
    let (recipient_sk, recipient_pk) = XWing::derive_keypair(&ikm_r);
    assert_eq!(recipient_sk.to_bytes().as_slice(), expected_sk.as_slice(), "X-Wing recipient private-key derivation");
    assert_eq!(recipient_pk.to_bytes().as_slice(), expected_pk.as_slice(), "X-Wing recipient public-key derivation");

    let ikm_e = decode_hex(&vector.ikm_e);
    let expected_shared_secret = decode_hex(&vector.shared_secret);
    let mut kem_rng = FixedRng { remaining: &ikm_e };
    let (shared_secret, encapped) =
        XWing::encap_with_rng(&recipient_pk, None, &mut kem_rng)
            .expect("deterministic X-Wing encapsulation");
    assert_eq!(shared_secret.0.as_slice(), expected_shared_secret.as_slice());
    assert_eq!(encapped.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(kem_rng.remaining.is_empty(), "X-Wing KEM must consume complete ikmE");

    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<ChaCha20Poly1305, HkdfSha256, XWing>(
            &OpModeS::Base, &recipient_pk, &info, &mut sender_rng,
        ).expect("deterministic X-Wing HPKE sender setup");
    assert_eq!(sender_enc.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(sender_rng.remaining.is_empty(), "X-Wing HPKE setup must consume complete ikmE");

    let encapped_for_receiver =
        <XWing as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode X-Wing encapsulation");
    let mut receiver =
        setup_receiver::<ChaCha20Poly1305, HkdfSha256, XWing>(
            &OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info,
        ).expect("X-Wing HPKE receiver setup");

    for (index, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("X-Wing HPKE seal");
        assert_eq!(ciphertext, expected_ciphertext, "X-Wing ciphertext mismatch at sequence {index}");
        let opened = receiver.open(&expected_ciphertext, &aad).expect("X-Wing HPKE open");
        assert_eq!(opened, plaintext, "X-Wing plaintext mismatch at sequence {index}");
        assert_eq!(decode_hex(&encryption.nonce).len(), 12);
    }

    for export in &vector.exports {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("X-Wing HPKE exporter");
        assert_eq!(output, decode_hex(&export.exported_value));
    }
}


#[test]
fn pinned_mlkem1024_p384_hkdf_sha384_aes256gcm_vector() {
    // Vector index 5: mode=Base, KEM=0x0051, KDF=0x0002, AEAD=0x0002.
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vectors");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(5).expect("vector index 5 exists");

    assert_eq!((vector.mode, vector.kem_id, vector.kdf_id, vector.aead_id), (0, 0x0051, 2, 2));

    let ikm_r = decode_hex(&vector.ikm_r);
    let expected_sk = decode_hex(&vector.sk_rm);
    let expected_pk = decode_hex(&vector.pk_rm);
    let (recipient_sk, recipient_pk) = MlKem1024P384::derive_keypair(&ikm_r);
    assert_eq!(recipient_sk.to_bytes().as_slice(), expected_sk.as_slice(), "ML-KEM-1024/P-384 recipient private key");
    assert_eq!(recipient_pk.to_bytes().as_slice(), expected_pk.as_slice(), "ML-KEM-1024/P-384 recipient public key");

    let ikm_e = decode_hex(&vector.ikm_e);
    let expected_shared_secret = decode_hex(&vector.shared_secret);
    let mut kem_rng = FixedRng { remaining: &ikm_e };
    let (shared_secret, encapped) =
        MlKem1024P384::encap_with_rng(&recipient_pk, None, &mut kem_rng)
            .expect("deterministic ML-KEM-1024/P-384 encapsulation");
    assert_eq!(shared_secret.0.as_slice(), expected_shared_secret.as_slice());
    assert_eq!(encapped.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(kem_rng.remaining.is_empty(), "ML-KEM-1024/P-384 KEM must consume complete ikmE");

    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<AesGcm256, HkdfSha384, MlKem1024P384>(
            &OpModeS::Base, &recipient_pk, &info, &mut sender_rng,
        ).expect("deterministic ML-KEM-1024/P-384 HPKE sender setup");
    assert_eq!(sender_enc.to_bytes().as_slice(), decode_hex(&vector.enc).as_slice());
    assert!(sender_rng.remaining.is_empty(), "HPKE sender setup must consume complete ikmE");

    let encapped_for_receiver =
        <MlKem1024P384 as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode ML-KEM-1024/P-384 encapsulation");
    let mut receiver =
        setup_receiver::<AesGcm256, HkdfSha384, MlKem1024P384>(
            &OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info,
        ).expect("ML-KEM-1024/P-384 HPKE receiver setup");

    for (index, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("HPKE seal");
        assert_eq!(ciphertext, expected_ciphertext, "ciphertext mismatch at sequence {index}");
        let opened = receiver.open(&expected_ciphertext, &aad).expect("HPKE open");
        assert_eq!(opened, plaintext, "plaintext mismatch at sequence {index}");
        assert_eq!(decode_hex(&encryption.nonce).len(), 12);
    }

    for export in &vector.exports {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("HPKE exporter");
        assert_eq!(output, decode_hex(&export.exported_value));
    }
}



/// Compile- and runtime-check the crate's single-stage KDF API with the
/// KEM/AEAD combinations needed by the remaining applicable pinned vectors.
/// These are API smoke tests, not deterministic vector-conformance tests.
fn shake_kdf_api_round_trip<K, D, A>()
where
    K: KemTrait,
    D: hpke::kdf::Kdf,
    A: hpke::aead::Aead,
{
    let (recipient_sk, recipient_pk) = K::gen_keypair();
    let (enc, mut sender) = setup_sender::<A, D, K>(
        &OpModeS::Base,
        &recipient_pk,
        b"AEGIS-PQ HPKE single-stage KDF API smoke test",
    ).expect("sender setup with single-stage KDF");
    let aad = b"API smoke AAD";
    let plaintext = b"API smoke plaintext";
    let ciphertext = sender.seal(plaintext, aad).expect("single-stage KDF seal");
    let mut receiver = setup_receiver::<A, D, K>(
        &OpModeR::Base,
        &recipient_sk,
        &enc,
        b"AEGIS-PQ HPKE single-stage KDF API smoke test",
    ).expect("receiver setup with single-stage KDF");
    let opened = receiver.open(&ciphertext, aad).expect("single-stage KDF open");
    assert_eq!(opened.as_slice(), plaintext);
}

#[test]
fn shake128_api_with_p256_aes128() {
    shake_kdf_api_round_trip::<
        hpke::kem::DhP256HkdfSha256,
        hpke::kdf::KdfShake128,
        AesGcm128,
    >();
}

#[test]
fn shake256_api_with_p384_aes256() {
    shake_kdf_api_round_trip::<
        hpke::kem::DhP384HkdfSha384,
        hpke::kdf::KdfShake256,
        AesGcm256,
    >();
}

#[test]
fn turboshake128_api_with_x25519_chacha() {
    shake_kdf_api_round_trip::<
        hpke::kem::X25519HkdfSha256,
        hpke::kdf::KdfTurboShake128,
        ChaCha20Poly1305,
    >();
}

#[test]
fn shake128_api_with_mlkem768_p256_aes256() {
    shake_kdf_api_round_trip::<
        MlKem768P256,
        hpke::kdf::KdfShake128,
        AesGcm256,
    >();
}

#[test]
fn shake256_api_with_xwing_chacha() {
    shake_kdf_api_round_trip::<
        XWing,
        hpke::kdf::KdfShake256,
        ChaCha20Poly1305,
    >();
}

#[test]
fn turboshake256_api_with_mlkem1024_aes128() {
    shake_kdf_api_round_trip::<
        MlKem1024,
        hpke::kdf::KdfTurboShake256,
        AesGcm128,
    >();
}


/// Compare a candidate suite against one complete pinned draft-05 vector.
/// This validates deterministic KEM setup, HPKE ciphertexts, receiver opens,
/// and exporter outputs; it is not a general-purpose protocol test.
fn compare_pinned_vector<K, D, A>(index: usize, expected_ids: (u16, u16, u16))
where
    K: KemTrait,
    D: hpke::kdf::Kdf,
    A: hpke::aead::Aead,
{
    let path = std::env::var("HPKE_PQ_VECTOR_PATH")
        .expect("CI must set HPKE_PQ_VECTOR_PATH to the pinned vector file");
    let bytes = std::fs::read(path).expect("read pinned vector file");
    let vectors: Vec<Vector> = serde_json::from_slice(&bytes).expect("parse pinned vectors");
    let vector = vectors.get(index).expect("requested vector index exists");

    assert_eq!(
        (vector.kem_id, vector.kdf_id, vector.aead_id),
        expected_ids,
        "suite identifiers at vector index {index}"
    );

    let ikm_r = decode_hex(&vector.ikm_r);
    let (recipient_sk, recipient_pk) = K::derive_keypair(&ikm_r);
    let mut expected_recipient_sk = decode_hex(&vector.sk_rm);
    // X25519 stores the RFC 7748 clamped scalar, while the vector's skRm
    // field is the original ikmR input. Compare the candidate's serialized
    // scalar to the explicitly clamped input; public-key and HPKE outputs
    // below remain byte-for-byte vector comparisons.
    if expected_ids.0 == 0x0020 {
        expected_recipient_sk[0] &= 248;
        expected_recipient_sk[31] &= 127;
        expected_recipient_sk[31] |= 64;
    }
    assert_eq!(
        recipient_sk.to_bytes().as_slice(),
        expected_recipient_sk.as_slice(),
        "recipient private-key derivation at vector index {index}"
    );
    assert_eq!(
        recipient_pk.to_bytes().as_slice(),
        decode_hex(&vector.pk_rm).as_slice(),
        "recipient public-key derivation at vector index {index}"
    );

    let ikm_e = decode_hex(&vector.ikm_e);
    let info = decode_hex(&vector.info);
    let mut sender_rng = FixedRng { remaining: &ikm_e };
    let (sender_enc, mut sender) =
        setup_sender_with_rng::<A, D, K>(&OpModeS::Base, &recipient_pk, &info, &mut sender_rng)
            .expect("deterministic HPKE sender setup");
    assert_eq!(
        sender_enc.to_bytes().as_slice(),
        decode_hex(&vector.enc).as_slice(),
        "encapsulation at vector index {index}"
    );

    let encapped_for_receiver =
        <K as KemTrait>::EncappedKey::from_bytes(&decode_hex(&vector.enc))
            .expect("decode vector encapsulation");
    let mut receiver =
        setup_receiver::<A, D, K>(&OpModeR::Base, &recipient_sk, &encapped_for_receiver, &info)
            .expect("HPKE receiver setup");

    for (sequence, encryption) in vector.encryptions.iter().enumerate() {
        let aad = decode_hex(&encryption.aad);
        let plaintext = decode_hex(&encryption.pt);
        let expected_ciphertext = decode_hex(&encryption.ct);
        let ciphertext = sender.seal(&plaintext, &aad).expect("HPKE seal");
        assert_eq!(
            ciphertext, expected_ciphertext,
            "ciphertext mismatch at vector index {index}, sequence {sequence}"
        );
        let opened = receiver
            .open(&expected_ciphertext, &aad)
            .expect("HPKE open");
        assert_eq!(
            opened, plaintext,
            "plaintext mismatch at vector index {index}, sequence {sequence}"
        );
        assert_eq!(
            decode_hex(&encryption.nonce).len(),
            12,
            "nonce length at vector index {index}, sequence {sequence}"
        );
    }

    for (export_index, export) in vector.exports.iter().enumerate() {
        let context = decode_hex(&export.exporter_context);
        let mut output = vec![0u8; export.length];
        sender.export(&context, &mut output).expect("HPKE exporter");
        assert_eq!(
            output,
            decode_hex(&export.exported_value),
            "exporter mismatch at vector index {index}, export {export_index}"
        );
    }
}

#[test]
fn pinned_p256_shake128_aes128gcm_vector() {
    compare_pinned_vector::<
        hpke::kem::DhP256HkdfSha256,
        KdfShake128,
        AesGcm128,
    >(6, (0x0010, 0x0010, 0x0001));
}

#[test]
fn pinned_p384_shake256_aes256gcm_vector() {
    compare_pinned_vector::<
        hpke::kem::DhP384HkdfSha384,
        KdfShake256,
        AesGcm256,
    >(7, (0x0011, 0x0011, 0x0002));
}

#[test]
fn pinned_x25519_turboshake128_chacha_vector() {
    compare_pinned_vector::<
        hpke::kem::X25519HkdfSha256,
        KdfTurboShake128,
        ChaCha20Poly1305,
    >(8, (0x0020, 0x0012, 0x0003));
}

#[test]
fn pinned_mlkem768_p256_shake128_aes256gcm_vector() {
    compare_pinned_vector::<MlKem768P256, KdfShake128, AesGcm256>(
        10,
        (0x0050, 0x0010, 0x0002),
    );
}

#[test]
fn pinned_xwing_shake256_chacha_vector() {
    compare_pinned_vector::<XWing, KdfShake256, ChaCha20Poly1305>(
        11,
        (0x647a, 0x0011, 0x0003),
    );
}

#[test]
fn pinned_mlkem1024_turboshake256_aes128gcm_vector() {
    compare_pinned_vector::<MlKem1024, KdfTurboShake256, AesGcm128>(
        12,
        (0x0042, 0x0013, 0x0001),
    );
}
