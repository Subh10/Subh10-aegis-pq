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
pub const IMPLEMENTATION_STATUS: &str = "scaffold-only; no cryptographic operations available";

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

/// Feature-gated HKDF-SHA-256 derivation backed by AWS-LC.
///
/// Enable with `ml-kem-kdf`. This derives key material only; it does not
/// provide application-data encryption, authentication, or a wire protocol.
#[cfg(feature = "ml-kem-kdf")]
pub mod ml_kem_kdf;

/// Bounded, read-only Cargo workspace member discovery.
pub mod workspace;

/// Conservative Rust source API-reference scanning.
pub mod source;
