//! AEGIS-PQ Core: stable, developer-facing foundations.
//!
//! This crate intentionally contains no cryptographic implementation yet.
//! Do not use this scaffold to protect data or authenticate messages.

/// Current scaffold version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Describes the implementation status of the core crate.
pub const IMPLEMENTATION_STATUS: &str = "scaffold-only; no cryptographic operations available";
