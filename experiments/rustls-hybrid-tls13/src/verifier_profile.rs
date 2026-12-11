//! Server-owned verifier profile and opaque authenticated workload connection.
//!
//! The acceptor builds the exact Rustls verifier configuration and captures the
//! configured trust anchor in the returned connection wrapper. This module is
//! experimental reference code; production PKI and deployment integration remain
//! separate acceptance gates.

use std::sync::Arc;

use rustls::{
    NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, ServerConnection,
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer},
    server::WebPkiClientVerifier,
};
use sha2::{Digest, Sha256};

use crate::workload_identity_repository::{IdentityError, WorkloadPeerEvidence, peer_evidence};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifierProfile {
    id: String,
    version: i64,
    tenant_id: String,
    environment: String,
    trust_anchor_sha256: [u8; 32],
}

impl VerifierProfile {
    pub fn id(&self) -> &str { &self.id }
    pub fn version(&self) -> i64 { self.version }
    pub fn tenant_id(&self) -> &str { &self.tenant_id }
    pub fn environment(&self) -> &str { &self.environment }
    pub fn trust_anchor_sha256(&self) -> &[u8; 32] { &self.trust_anchor_sha256 }
}

#[derive(Debug)]
pub enum AcceptorError {
    InvalidProfile,
    InvalidTrustAnchor,
    InvalidServerConfig(rustls::Error),
    InvalidConnection(rustls::Error),
}

pub struct WorkloadTlsAcceptor {
    config: Arc<ServerConfig>,
    profile: VerifierProfile,
}

impl WorkloadTlsAcceptor {
    /// Build the mandatory-mTLS verifier and TLS server configuration together.
    /// Profile metadata is captured at trusted server startup, never per request.
    pub fn new(
        profile_id: String,
        profile_version: i64,
        tenant_id: String,
        environment: String,
        trust_anchor: CertificateDer<'static>,
        server_chain: Vec<CertificateDer<'static>>,
        server_key: PrivateKeyDer<'static>,
        provider: Arc<CryptoProvider>,
    ) -> Result<Self, AcceptorError> {
        if profile_id.trim().is_empty() || profile_version <= 0
            || tenant_id.trim().is_empty() || environment.trim().is_empty()
            || server_chain.is_empty()
        {
            return Err(AcceptorError::InvalidProfile);
        }
        let trust_anchor_sha256: [u8; 32] = Sha256::digest(trust_anchor.as_ref()).into();
        let mut roots = RootCertStore::empty();
        roots.add(trust_anchor).map_err(|_| AcceptorError::InvalidTrustAnchor)?;
        let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
            .build().map_err(|_| AcceptorError::InvalidTrustAnchor)?;
        let config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(AcceptorError::InvalidServerConfig)?
            .with_client_cert_verifier(verifier)
            .with_single_cert(server_chain, server_key)
            .map_err(AcceptorError::InvalidServerConfig)?;
        Ok(Self {
            config: Arc::new(config),
            profile: VerifierProfile {
                id: profile_id, version: profile_version, tenant_id, environment,
                trust_anchor_sha256,
            },
        })
    }

    pub fn accept(&self) -> Result<AuthenticatedWorkloadConnection, AcceptorError> {
        let connection = ServerConnection::new(Arc::clone(&self.config))
            .map_err(AcceptorError::InvalidConnection)?;
        Ok(AuthenticatedWorkloadConnection { connection, profile: self.profile.clone() })
    }
}

/// Fields and constructor are private: only the configured acceptor can create
/// authenticated connection evidence or bind it to a verifier profile.
pub struct AuthenticatedWorkloadConnection {
    connection: ServerConnection,
    profile: VerifierProfile,
}

impl AuthenticatedWorkloadConnection {
    pub fn profile(&self) -> &VerifierProfile { &self.profile }
    pub fn is_handshaking(&self) -> bool { self.connection.is_handshaking() }

    pub fn complete_io<S: std::io::Read + std::io::Write>(
        &mut self, stream: &mut S,
    ) -> std::io::Result<(usize, usize)> {
        self.connection.complete_io(stream)
    }

    pub(crate) fn validated_evidence(&self) -> Result<WorkloadPeerEvidence, IdentityError> {
        if self.connection.is_handshaking() {
            return Err(IdentityError::IncompleteHandshake);
        }
        if self.connection.protocol_version() != Some(ProtocolVersion::TLSv1_3)
            || self.connection.negotiated_key_exchange_group().map(|g| g.name())
                != Some(NamedGroup::X25519MLKEM768)
        {
            return Err(IdentityError::WrongTlsProfile);
        }
        peer_evidence(&self.connection)
    }
}
