#!/usr/bin/env python3
"""Add strict field assertions to the pinned HPKE-PQ reference verifier."""
from pathlib import Path
import sys

source = Path(sys.argv[1])
text = source.read_text()

needle = """        // Create suite ID
        let suite_id = Instance::<K, H, A>::suite_id();

        // Verify derive_key_pair if ikm_r is provided
"""
replacement = """        // Create suite ID and compare the published suite identifier.
        let suite_id = Instance::<K, H, A>::suite_id();
        if !self.suite_id.is_empty() && self.suite_id != suite_id {
            return Err("Derived suite_id doesn't match suite_id".to_string());
        }

        // Verify derive_key_pair if ikm_r is provided
"""
if text.count(needle) != 1:
    raise SystemExit("Could not uniquely locate suite-id insertion point")
text = text.replace(needle, replacement)

needle = """        // Verify the derived public key matches
        let pk_rm = K::serialize_public_key(&pk_r);
        if pk_rm != self.pk_rm {
            return Err("Derived public key doesn't match pkRm".to_string());
        }

        // Create a receiver context using private key deserialization
"""
replacement = """        // Verify the derived public key matches
        let pk_rm = K::serialize_public_key(&pk_r);
        if pk_rm != self.pk_rm {
            return Err("Derived public key doesn't match pkRm".to_string());
        }

        // Reproduce sender encapsulation from ikmE and compare published outputs.
        let (sender_shared_secret, sender_enc) = K::encap_derand(&pk_r, &self.ikm_e);
        if sender_enc != self.enc {
            return Err("Re-encapsulated ciphertext doesn't match enc".to_string());
        }
        if sender_shared_secret != self.shared_secret {
            return Err("Sender shared secret doesn't match shared_secret".to_string());
        }

        // Independently decapsulate the published encapsulation.
        let receiver_shared_secret = K::decap(&self.enc, &sk_r);
        if receiver_shared_secret != self.shared_secret {
            return Err("Receiver shared secret doesn't match shared_secret".to_string());
        }

        // Create a receiver context using private key deserialization
"""
if text.count(needle) != 1:
    raise SystemExit("Could not uniquely locate recipient-key insertion point")
text = text.replace(needle, replacement)

needle = """        };

        // Verify encryption vectors (skip for export-only mode)
        if A::ID != [0xff, 0xff] {
"""
replacement = """        };

        // Compare all derived key-schedule outputs before using them.
        if ctx.key != self.key {
            return Err("Derived key doesn't match key".to_string());
        }
        if ctx.base_nonce != self.base_nonce {
            return Err("Derived base_nonce doesn't match base_nonce".to_string());
        }
        if ctx.exporter_secret != self.exporter_secret {
            return Err("Derived exporter_secret doesn't match exporter_secret".to_string());
        }

        // Verify encryption vectors (skip for export-only mode)
        if A::ID != [0xff, 0xff] {
"""
if text.count(needle) != 1:
    raise SystemExit("Could not uniquely locate context insertion point")
text = text.replace(needle, replacement)

needle = ".verify::<H>(&suite_id, &self.exporter_secret)"
if text.count(needle) != 1:
    raise SystemExit("Could not uniquely locate exporter verification call")
text = text.replace(needle, ".verify::<H>(&suite_id, &ctx.exporter_secret)")

source.write_text(text)
print("Applied strict vector-field assertions to pinned reference verifier.")
