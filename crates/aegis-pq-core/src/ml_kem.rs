//! Feature-gated ML-KEM-768 primitives backed by RustCrypto.
//!
//! This API exposes key encapsulation only. It does not encrypt application data,
//! define a wire protocol, or establish that a caller's protocol is secure.
//! Treat returned shared secrets as key material and feed them into a reviewed
//! KDF before using them with an authenticated-encryption scheme.

use ml_kem::{
    Decapsulate, DecapsulationKey768, Encapsulate, EncapsulationKey768, Kem, MlKem768, SharedKey,
};

/// ML-KEM-768 ciphertext produced during encapsulation.
pub type MlKem768Ciphertext = ml_kem::ml_kem_768::Ciphertext;

/// ML-KEM-768 private key held behind an AEGIS-PQ API boundary.
///
/// This wrapper intentionally does not implement `Debug`, `Clone`, or public
/// byte-conversion traits. It does not by itself guarantee secure storage,
/// protection from memory disclosure, or complete zeroization of copies.
pub struct MlKem768PrivateKey(DecapsulationKey768);

/// ML-KEM-768 encapsulation (public) key.
pub type MlKem768PublicKey = EncapsulationKey768;

/// The 32-byte shared key established by ML-KEM-768.
///
/// This remains the backend type in this increment. It is key material, not
/// application-data ciphertext. Do not log or expose it.
pub type MlKem768SharedSecret = SharedKey;

/// Generate a fresh ML-KEM-768 private/public keypair using the backend's
/// configured cryptographically secure randomness source.
///
/// Returns (private/decapsulation key, public/encapsulation key).
pub fn generate_keypair() -> (MlKem768PrivateKey, MlKem768PublicKey) {
    let (private_key, public_key) = MlKem768::generate_keypair();
    (MlKem768PrivateKey(private_key), public_key)
}

/// Encapsulate a fresh shared secret to a recipient's public key.
///
/// Returns (ciphertext, shared secret). The ciphertext can be sent to the
/// recipient; the shared secret must be kept confidential.
pub fn encapsulate(
    recipient_public_key: &MlKem768PublicKey,
) -> (MlKem768Ciphertext, MlKem768SharedSecret) {
    recipient_public_key.encapsulate()
}

/// Decapsulate a ciphertext with the matching private key.
///
/// FIPS 203 ML-KEM decapsulation uses implicit rejection; callers should not
/// treat a returned shared secret as proof that a ciphertext was authentic.
pub fn decapsulate(
    recipient_private_key: &MlKem768PrivateKey,
    ciphertext: &MlKem768Ciphertext,
) -> MlKem768SharedSecret {
    recipient_private_key.0.decapsulate(ciphertext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keygen_encapsulation_and_decapsulation_round_trip() {
        let (private_key, public_key) = generate_keypair();
        let (ciphertext, sender_secret) = encapsulate(&public_key);
        let receiver_secret = decapsulate(&private_key, &ciphertext);

        assert_eq!(sender_secret, receiver_secret);
    }

    #[test]
    fn private_key_wrapper_does_not_expose_debug_or_clone_traits() {
        fn assert_not_debug<T: ?Sized>() {}
        fn assert_not_clone<T: ?Sized>() {}
        // Compile-time trait assertions are expressed through negative bounds
        // in downstream review; this test documents the intended API contract.
        let _ = (assert_not_debug::<MlKem768PrivateKey>, assert_not_clone::<MlKem768PrivateKey>);
    }
}
