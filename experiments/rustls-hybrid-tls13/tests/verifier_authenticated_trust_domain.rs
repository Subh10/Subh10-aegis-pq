//! Experimental server-owned TLS verifier-profile binding.
//!
//! The acceptor constructs the ServerConfig and the opaque connection wrapper
//! together. Callers cannot attach or substitute profile metadata after the
//! handshake. This is a harness boundary, not production PKI or middleware.

use std::sync::Arc;

use rustls::{
    NamedGroup, ProtocolVersion, RootCertStore, ServerConfig, ServerConnection,
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer},
    server::WebPkiClientVerifier,
};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifierProfile {
    id: String,
    version: u64,
    tenant_id: String,
    environment: String,
    trust_anchor_sha256: [u8; 32],
}

impl VerifierProfile {
    pub fn id(&self) -> &str { &self.id }
    pub fn version(&self) -> u64 { self.version }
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

/// Owns the exact single-root verifier configuration associated with a profile.
pub struct WorkloadTlsAcceptor {
    config: Arc<ServerConfig>,
    profile: VerifierProfile,
}

impl WorkloadTlsAcceptor {
    fn new(
        profile_id: String,
        profile_version: u64,
        tenant_id: String,
        environment: String,
        trust_anchor: CertificateDer<'static>,
        server_chain: Vec<CertificateDer<'static>>,
        server_key: PrivateKeyDer<'static>,
        provider: Arc<CryptoProvider>,
    ) -> Result<Self, AcceptorError> {
        if profile_id.trim().is_empty()
            || profile_version == 0
            || tenant_id.trim().is_empty()
            || environment.trim().is_empty()
            || server_chain.is_empty()
        {
            return Err(AcceptorError::InvalidProfile);
        }

        let trust_anchor_sha256: [u8; 32] = Sha256::digest(trust_anchor.as_ref()).into();
        let mut roots = RootCertStore::empty();
        roots.add(trust_anchor).map_err(|_| AcceptorError::InvalidTrustAnchor)?;

        let verifier = WebPkiClientVerifier::builder_with_provider(
            Arc::new(roots),
            provider.clone(),
        )
        .build()
        .map_err(|_| AcceptorError::InvalidTrustAnchor)?;

        let config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(AcceptorError::InvalidServerConfig)?
            .with_client_cert_verifier(verifier)
            .with_single_cert(server_chain, server_key)
            .map_err(AcceptorError::InvalidServerConfig)?;

        Ok(Self {
            config: Arc::new(config),
            profile: VerifierProfile {
                id: profile_id,
                version: profile_version,
                tenant_id,
                environment,
                trust_anchor_sha256,
            },
        })
    }

    /// The returned connection is inseparably associated with this acceptor's
    /// verifier profile; there is no API to supply a profile at connection time.
    pub fn accept(&self) -> Result<AuthenticatedWorkloadConnection, AcceptorError> {
        let connection = ServerConnection::new(Arc::clone(&self.config))
            .map_err(AcceptorError::InvalidConnection)?;
        Ok(AuthenticatedWorkloadConnection {
            connection,
            profile: self.profile.clone(),
        })
    }
}

/// Opaque connection evidence. Its fields and constructor remain private.
pub struct AuthenticatedWorkloadConnection {
    connection: ServerConnection,
    profile: VerifierProfile,
}

impl AuthenticatedWorkloadConnection {
    pub fn is_handshaking(&self) -> bool { self.connection.is_handshaking() }

    pub fn complete_io<S: std::io::Read + std::io::Write>(
        &mut self,
        stream: &mut S,
    ) -> std::io::Result<(usize, usize)> {
        self.connection.complete_io(stream)
    }

    pub fn profile(&self) -> &VerifierProfile { &self.profile }

    /// Available only after a completed mandatory-mTLS handshake with the
    /// required TLS profile. The profile metadata came from the owning acceptor.
    pub fn validate_hybrid_mtls(&self) -> Result<(), ConnectionReject> {
        if self.connection.is_handshaking() {
            return Err(ConnectionReject::HandshakeIncomplete);
        }
        if self.connection.protocol_version() != Some(ProtocolVersion::TLSv1_3)
            || self.connection.negotiated_key_exchange_group().map(|g| g.name())
                != Some(NamedGroup::X25519MLKEM768)
        {
            return Err(ConnectionReject::WrongTlsProfile);
        }
        if self.connection.peer_certificates().is_none_or(|chain| chain.is_empty()) {
            return Err(ConnectionReject::MissingPeerCertificate);
        }
        Ok(())
    }

    pub fn peer_chain_len(&self) -> Result<usize, ConnectionReject> {
        self.validate_hybrid_mtls()?;
        Ok(self.connection.peer_certificates().expect("validated peer chain").len())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionReject {
    HandshakeIncomplete,
    WrongTlsProfile,
    MissingPeerCertificate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        net::{TcpListener, TcpStream},
        sync::Arc,
        thread,
    };
    use rcgen::{
        BasicConstraints, CertificateParams, IsCa, KeyPair, SanType,
    };
    use rustls::{
        ClientConfig, ClientConnection,
        pki_types::{PrivatePkcs8KeyDer, ServerName},
    };

    fn hybrid_provider() -> Arc<CryptoProvider> {
        let mut provider = rustls::crypto::aws_lc_rs::default_provider();
        provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768];
        Arc::new(provider)
    }

    struct ClientChain {
        root: CertificateDer<'static>,
        leaf: CertificateDer<'static>,
        intermediate: CertificateDer<'static>,
        leaf_key: PrivateKeyDer<'static>,
    }

    fn make_client_chain() -> ClientChain {
        let root_key = KeyPair::generate().expect("root key");
        let mut root_params = CertificateParams::default();
        root_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let root = root_params.self_signed(&root_key).expect("root cert");

        let intermediate_key = KeyPair::generate().expect("intermediate key");
        let mut intermediate_params = CertificateParams::default();
        intermediate_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let intermediate = intermediate_params
            .signed_by(&intermediate_key, &root, &root_key)
            .expect("intermediate cert");

        let leaf_key = KeyPair::generate().expect("leaf key");
        let mut leaf_params = CertificateParams::default();
        leaf_params.subject_alt_names = vec![
            SanType::DnsName("worker.prod.workloads.example".try_into().expect("DNS SAN")),
        ];
        let leaf = leaf_params
            .signed_by(&leaf_key, &intermediate, &intermediate_key)
            .expect("leaf cert");

        ClientChain {
            root: root.der().clone(),
            leaf: leaf.der().clone(),
            intermediate: intermediate.der().clone(),
            leaf_key: PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(leaf_key.serialize_der())),
        }
    }

    fn server_identity() -> (CertificateDer<'static>, PrivateKeyDer<'static>) {
        let identity = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()])
            .expect("server identity");
        (
            identity.cert.der().clone(),
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(identity.key_pair.serialize_der())),
        )
    }

    fn run_handshake(
        acceptor: WorkloadTlsAcceptor,
        server_cert: CertificateDer<'static>,
        chain: ClientChain,
    ) -> Result<(VerifierProfile, usize), String> {
        // The acceptor uses its own independently configured single root.
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let server = thread::spawn(move || -> Result<(VerifierProfile, usize), String> {
            let (mut stream, _) = listener.accept().map_err(|e| e.to_string())?;
            let mut conn = acceptor.accept().map_err(|e| format!("{e:?}"))?;
            while conn.is_handshaking() {
                conn.complete_io(&mut stream).map_err(|e| e.to_string())?;
            }
            conn.validate_hybrid_mtls().map_err(|e| format!("{e:?}"))?;
            let len = conn.peer_chain_len().map_err(|e| format!("{e:?}"))?;
            Ok((conn.profile().clone(), len))
        });

        // Server cert is self-signed for this local harness.
        let mut server_roots = RootCertStore::empty();
        server_roots.add(server_cert.clone()).expect("server root");
        let provider = hybrid_provider();
        let client_config = Arc::new(
            ClientConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS13])
                .expect("TLS 1.3")
                .with_root_certificates(server_roots)
                .with_client_auth_cert(
                    vec![chain.leaf, chain.intermediate],
                    chain.leaf_key,
                )
                .expect("client chain"),
        );
        let mut stream = TcpStream::connect(address).expect("connect");
        let server_name = ServerName::try_from("localhost".to_owned()).expect("server name");
        let mut client = ClientConnection::new(client_config, server_name).expect("client");
        let client_result = (|| -> Result<(), String> {
            while client.is_handshaking() {
                client.complete_io(&mut stream).map_err(|e| e.to_string())?;
            }
            Ok(())
        })();
        drop(client);
        drop(stream);
        let server_result = server.join().expect("server thread");
        match (client_result, server_result) {
            (Ok(()), Ok(value)) => Ok(value),
            (Err(error), _) => Err(error),
            (_, Err(error)) => Err(error),
        }
    }

    fn acceptor(root: CertificateDer<'static>, tenant: &str) -> (WorkloadTlsAcceptor, CertificateDer<'static>) {
        let (server_cert, server_key) = server_identity();
        let mut provider = rustls::crypto::aws_lc_rs::default_provider();
        provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768];
        WorkloadTlsAcceptor::new(
            "profile-prod-root-a".to_owned(),
            1,
            tenant.to_owned(),
            "prod".to_owned(),
            root,
            vec![server_cert],
            server_key,
            Arc::new(provider),
        )
        .expect("acceptor");
        (acceptor, server_cert)
    }

    #[test]
    fn binds_configured_root_when_client_omits_root_certificate() {
        let chain = make_client_chain();
        let expected_root = Sha256::digest(chain.root.as_ref()).into();
        let (acceptor, server_cert) = acceptor(chain.root.clone(), "tenant-a");
        let result = run_handshake(acceptor, server_cert, chain)
            .expect("root-omission chain must validate");
        assert_eq!(result.0.id(), "profile-prod-root-a");
        assert_eq!(result.0.version(), 1);
        assert_eq!(result.0.tenant_id(), "tenant-a");
        assert_eq!(result.0.environment(), "prod");
        assert_eq!(result.0.trust_anchor_sha256(), &expected_root);
        assert_eq!(result.1, 2, "client sends leaf + intermediate, not root");
    }

    #[test]
    fn rejects_chain_when_acceptor_uses_wrong_trust_root() {
        let chain = make_client_chain();
        let unrelated = make_client_chain();
        assert!(
            run_handshake(
                acceptor(unrelated.root, "tenant-a").0,
                acceptor(make_client_chain().root, "tenant-a").1,
                chain,
            ).is_err(),
            "untrusted chain must fail closed"
        );
    }
}
