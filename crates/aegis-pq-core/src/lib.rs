//! AEGIS-PQ Core: stable, developer-facing foundations.
//!
//! Cryptographic functionality is currently limited to the explicitly gated ML-KEM evaluation module.
//! The evaluation module is not a production-ready API. Do not use this scaffold to protect data or authenticate messages.

/// Evidence-oriented inventory model shared by discovery tools.
pub mod inventory;

/// Read-only Cargo manifest and lockfile parsing.
pub mod cargo;

/// Explicit, provenance-backed Cargo package classification rules.
pub mod classification_registry;

/// Current scaffold version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Describes the implementation status of the core crate.
pub const IMPLEMENTATION_STATUS: &str =
    "inventory-first; opt-in ML-KEM integration under evaluation";

/// Feature-gated ML-KEM-768 API backed by RustCrypto.
///
/// Enable with the `ml-kem-api` Cargo feature. This remains under evaluation
/// and must not be treated as a production-approved cryptographic service.
#[cfg(feature = "ml-kem-api")]
pub mod ml_kem;

/// Isolated ML-KEM-768 evaluation support.
///
/// Enable with the `ml-kem-eval` Cargo feature. This module is a controlled
/// integration spike, not a stable or production-approved cryptographic API.
#[cfg(feature = "ml-kem-eval")]
pub mod ml_kem_eval;

/// Bounded, read-only Cargo workspace member discovery.
pub mod workspace;

/// Conservative Rust source API-reference scanning.
pub mod source;

/// Feature-gated HKDF-SHA-256 derivation from ML-KEM shared secrets.
///
/// Enable with the ml-kem-kdf Cargo feature. This derives key material only;
/// it does not provide application-data encryption or protocol authentication.
#[cfg(feature = "ml-kem-kdf")]
pub mod ml_kem_kdf;

/// Minimal feature-gated AES-256-GCM-SIV backend compatibility probe.
///
/// This private module exists only to verify the pinned dependency graph and
/// zeroization feature unification before the public AEAD API is designed.
#[cfg(feature = "ml-kem-aead")]
mod aead_backend_probe;
