//! Private, test-only probe for the pinned AES-256-GCM-SIV backend.
//!
//! This is not the AEGIS-PQ AEAD API. It verifies dependency compatibility,
//! basic RFC 8452 backend operation, and AES key-schedule zeroization traits.

#[cfg(test)]
mod tests {
    use aes_gcm_siv::{
        aead::{Aead, Generate, KeyInit},
        Aes256GcmSiv, Nonce,
    };
    use zeroize::ZeroizeOnDrop;

    #[test]
    fn pinned_backend_seals_and_opens() {
        let key_bytes = [0x42_u8; 32];
        let cipher = Aes256GcmSiv::new_from_slice(&key_bytes).expect("AES-256-GCM-SIV key length");
        let nonce = Nonce::generate();
        let plaintext = b"AEGIS-PQ backend probe";
        let aad = b"AEGIS-PQ/backend-probe/v1";

        let ciphertext = cipher
            .encrypt(
                &nonce,
                aes_gcm_siv::aead::Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .expect("seal");
        let opened = cipher
            .decrypt(
                &nonce,
                aes_gcm_siv::aead::Payload {
                    msg: &ciphertext,
                    aad,
                },
            )
            .expect("open");

        assert_eq!(opened, plaintext);
    }

    #[test]
    fn authentication_failure_does_not_return_plaintext() {
        let key_bytes = [0x24_u8; 32];
        let cipher =
            Aes256GcmSiv::new_from_slice(&key_bytes).expect("AES-256-GCM-SIV key length");
        let nonce = Nonce::generate();
        let mut ciphertext = cipher
            .encrypt(&nonce, b"authenticated message".as_ref())
            .expect("seal");
        ciphertext[0] ^= 0x01;

        assert!(cipher.decrypt(&nonce, ciphertext.as_ref()).is_err());
    }

    #[test]
    fn pinned_aes_backend_exposes_zeroize_on_drop() {
        fn assert_zeroize_on_drop<T: ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<aes::Aes256>();
    }
}
