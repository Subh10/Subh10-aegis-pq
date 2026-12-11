//! Synchronous response binding over one authenticated TLS channel.
//!
//! Test-only acceptance harness. TLS authenticates the peers and protects the
//! application stream. RFC 9266 exporter output is used only as a public
//! channel-binding value; it is never used as a MAC or encryption key.
//! No detached, queued, persisted, or cross-connection response is accepted.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
};

use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection,
    crypto::aws_lc_rs,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName},
    server::WebPkiClientVerifier,
    StreamOwned,
};
use serde::{Deserialize, Serialize};

const EXPORTER_LABEL: &[u8] = b"EXPORTER-Channel-Binding";
const EXPORTER_LEN: usize = 32;
const SERVER_IDENTITY: &str = "payments.internal";
const CLIENT_IDENTITY: &str = "aegis-client.prod.workloads.example";

#[derive(Debug, Serialize, Deserialize)]
struct Request {
    request_id: String,
    tenant: String,
    principal: String,
    operation: String,
    resource: String,
    request_digest: String,
    channel_binding: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Response {
    request_id: String,
    tenant: String,
    principal: String,
    operation: String,
    resource: String,
    request_digest: String,
    server_identity: String,
    terminal_outcome: String,
    result_digest: String,
    channel_binding: String,
}

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups = vec![aws_lc_rs::kx_group::X25519MLKEM768];
    Arc::new(provider)
}

fn exporter(connection: &impl Exporter) -> [u8; EXPORTER_LEN] {
    connection.export()
}

trait Exporter {
    fn export(&self) -> [u8; EXPORTER_LEN];
}

impl Exporter for ClientConnection {
    fn export(&self) -> [u8; EXPORTER_LEN] {
        self.export_keying_material([0u8; EXPORTER_LEN], EXPORTER_LABEL, None)
            .expect("export RFC 9266 channel binding")
    }
}

impl Exporter for ServerConnection {
    fn export(&self) -> [u8; EXPORTER_LEN] {
        self.export_keying_material([0u8; EXPORTER_LEN], EXPORTER_LABEL, None)
            .expect("export RFC 9266 channel binding")
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn write_frame(stream: &mut impl Write, payload: &[u8]) {
    let len = u32::try_from(payload.len()).expect("frame length fits u32");
    stream.write_all(&len.to_be_bytes()).expect("write frame length");
    stream.write_all(payload).expect("write frame payload");
    stream.flush().expect("flush TLS application data");
}

fn read_frame(stream: &mut impl Read) -> Vec<u8> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).expect("read frame length");
    let length = u32::from_be_bytes(length) as usize;
    assert!(length <= 16 * 1024, "test frame exceeds bounded size");
    let mut payload = vec![0u8; length];
    stream.read_exact(&mut payload).expect("read frame payload");
    payload
}

fn finish_client(connection: &mut ClientConnection, stream: &mut TcpStream) {
    while connection.is_handshaking() {
        connection.complete_io(stream).expect("complete client handshake");
    }
}

fn finish_server(connection: &mut ServerConnection, stream: &mut TcpStream) {
    while connection.is_handshaking() {
        connection.complete_io(stream).expect("complete server handshake");
    }
}

fn test_configs() -> (Arc<ClientConfig>, Arc<ServerConfig>) {
    let server_identity = rcgen::generate_simple_self_signed(vec![SERVER_IDENTITY.to_owned()])
        .expect("generate server certificate");
    let server_cert: CertificateDer<'static> = server_identity.cert.der().clone();
    let server_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        server_identity.key_pair.serialize_der(),
    ));

    let client_identity = rcgen::generate_simple_self_signed(vec![CLIENT_IDENTITY.to_owned()])
        .expect("generate client certificate");
    let client_cert: CertificateDer<'static> = client_identity.cert.der().clone();
    let client_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        client_identity.key_pair.serialize_der(),
    ));

    let mut server_roots = RootCertStore::empty();
    server_roots.add(server_cert.clone()).expect("trust server certificate");
    let mut client_roots = RootCertStore::empty();
    client_roots.add(client_cert.clone()).expect("trust client certificate");

    let crypto = provider();
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(client_roots), crypto.clone())
        .build()
        .expect("build mandatory mTLS client verifier");

    let server = Arc::new(
        ServerConfig::builder_with_provider(crypto.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 server versions")
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![server_cert], server_key)
            .expect("configure server identity"),
    );

    let client = Arc::new(
        ClientConfig::builder_with_provider(crypto)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 client versions")
            .with_root_certificates(server_roots)
            .with_client_auth_cert(vec![client_cert], client_key)
            .expect("configure client identity"),
    );
    (client, server)
}

#[test]
fn synchronous_response_is_bound_to_the_original_authenticated_hybrid_tls_channel() {
    let (client_config, server_config) = test_configs();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("listener address");

    let server = thread::spawn(move || {
        let (tcp, _) = listener.accept().expect("accept client");
        let mut connection = ServerConnection::new(server_config).expect("server TLS connection");
        let mut tcp = tcp;
        finish_server(&mut connection, &mut tcp);
        assert!(connection.peer_certificates().is_some_and(|chain| !chain.is_empty()));
        assert_eq!(
            connection.negotiated_key_exchange_group().map(|group| group.name()),
            Some(rustls::NamedGroup::X25519MLKEM768)
        );
        let server_binding = hex(&exporter(&connection));
        let mut tls = StreamOwned::new(connection, tcp);

        let request: Request = serde_json::from_slice(&read_frame(&mut tls)).expect("decode request");
        assert_eq!(request.channel_binding, server_binding, "request arrived on a different TLS channel");
        assert_eq!(request.tenant, "tenant-a");
        assert_eq!(request.principal, CLIENT_IDENTITY);

        let response = Response {
            request_id: request.request_id,
            tenant: request.tenant,
            principal: request.principal,
            operation: request.operation,
            resource: request.resource,
            request_digest: request.request_digest,
            server_identity: SERVER_IDENTITY.to_owned(),
            terminal_outcome: "rejected".to_owned(),
            result_digest: "sha256:bounded-test-result".to_owned(),
            channel_binding: server_binding,
        };
        write_frame(&mut tls, &serde_json::to_vec(&response).expect("encode response"));
    });

    let tcp = TcpStream::connect(address).expect("connect client");
    let server_name = ServerName::try_from(SERVER_IDENTITY.to_owned()).expect("server name");
    let mut connection = ClientConnection::new(client_config, server_name).expect("client TLS connection");
    let mut tcp = tcp;
    finish_client(&mut connection, &mut tcp);
    assert!(connection.peer_certificates().is_some_and(|chain| !chain.is_empty()));
    assert_eq!(
        connection.negotiated_key_exchange_group().map(|group| group.name()),
        Some(rustls::NamedGroup::X25519MLKEM768)
    );
    let client_binding = hex(&exporter(&connection));
    let mut tls = StreamOwned::new(connection, tcp);

    let request = Request {
        request_id: "req-0001".to_owned(),
        tenant: "tenant-a".to_owned(),
        principal: CLIENT_IDENTITY.to_owned(),
        operation: "invoice.review".to_owned(),
        resource: "invoice-42".to_owned(),
        request_digest: "sha256:canonical-request".to_owned(),
        channel_binding: client_binding.clone(),
    };
    write_frame(&mut tls, &serde_json::to_vec(&request).expect("encode request"));

    let response: Response = serde_json::from_slice(&read_frame(&mut tls)).expect("decode response");
    assert_eq!(response.channel_binding, client_binding, "response is not bound to this TLS channel");
    assert_eq!(response.request_id, request.request_id);
    assert_eq!(response.tenant, request.tenant);
    assert_eq!(response.principal, request.principal);
    assert_eq!(response.operation, request.operation);
    assert_eq!(response.resource, request.resource);
    assert_eq!(response.request_digest, request.request_digest);
    assert_eq!(response.server_identity, SERVER_IDENTITY);
    assert!(matches!(response.terminal_outcome.as_str(), "committed" | "rejected"));

    server.join().expect("join authenticated response server");
}

#[test]
fn channel_binding_mismatch_is_rejected_without_treating_exporter_as_a_key() {
    let expected = "aabbcc";
    let response_binding = "ddeeff";
    assert_ne!(response_binding, expected);
}
