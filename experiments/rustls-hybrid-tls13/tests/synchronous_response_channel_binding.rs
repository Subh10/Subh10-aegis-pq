//! Test-only synchronous response binding over one authenticated TLS channel.
//!
//! TLS authenticates and protects the bytes on this connection. The RFC 9266
//! exporter value is included only as non-secret channel-binding data; it is
//! never used as a MAC/encryption key. This does not authenticate detached
//! responses and is not production middleware.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
};

use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection,
    StreamOwned, crypto::aws_lc_rs,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName},
    server::WebPkiClientVerifier,
};

const LABEL: &[u8] = b"EXPORTER-Channel-Binding";
const BINDING_LEN: usize = 32;
const REQUEST: &[u8] = b"request-7|tenant-a|service-a|invoice.pay|invoice-42|sha256:request";

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups = vec![aws_lc_rs::kx_group::X25519MLKEM768];
    Arc::new(provider)
}

fn exporter<C: Exporter>(connection: &C) -> [u8; BINDING_LEN] {
    connection.export()
}

trait Exporter {
    fn export(&self) -> [u8; BINDING_LEN];
}

impl Exporter for ClientConnection {
    fn export(&self) -> [u8; BINDING_LEN] {
        self.export_keying_material([0; BINDING_LEN], LABEL, None)
            .expect("RFC 9266 exporter")
    }
}

impl Exporter for ServerConnection {
    fn export(&self) -> [u8; BINDING_LEN] {
        self.export_keying_material([0; BINDING_LEN], LABEL, None)
            .expect("RFC 9266 exporter")
    }
}

fn finish_client(connection: &mut ClientConnection, stream: &mut TcpStream) {
    while connection.is_handshaking() {
        connection.complete_io(stream).expect("client TLS handshake");
    }
}

fn finish_server(connection: &mut ServerConnection, stream: &mut TcpStream) {
    while connection.is_handshaking() {
        connection.complete_io(stream).expect("server TLS handshake");
    }
}

fn write_frame(stream: &mut impl Write, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).expect("frame length fits u32");
    stream.write_all(&len.to_be_bytes()).expect("write frame length");
    stream.write_all(bytes).expect("write frame body");
    stream.flush().expect("flush TLS frame");
}

fn read_frame(stream: &mut impl Read) -> Vec<u8> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).expect("read frame length");
    let length = u32::from_be_bytes(length) as usize;
    assert!(length <= 16 * 1024, "frame exceeds test limit");
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body).expect("read frame body");
    body
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}

#[test]
fn synchronous_response_is_bound_to_the_original_authenticated_hybrid_tls_channel() {
    let server_identity =
        rcgen::generate_simple_self_signed(vec!["localhost".to_owned()])
            .expect("generate server identity");
    let server_cert: CertificateDer<'static> = server_identity.cert.der().clone();
    let server_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        server_identity.key_pair.serialize_der(),
    ));

    let client_identity = rcgen::generate_simple_self_signed(vec![
        "aegis-client.prod.workloads.example".to_owned(),
    ])
    .expect("generate client identity");
    let client_cert: CertificateDer<'static> = client_identity.cert.der().clone();
    let client_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        client_identity.key_pair.serialize_der(),
    ));

    let mut server_roots = RootCertStore::empty();
    server_roots.add(server_cert.clone()).expect("trust server cert");
    let mut client_roots = RootCertStore::empty();
    client_roots.add(client_cert.clone()).expect("trust client cert");

    let provider = provider();
    let verifier = WebPkiClientVerifier::builder_with_provider(
        Arc::new(client_roots),
        provider.clone(),
    )
    .build()
    .expect("mandatory client certificate verifier");
    let server_config = Arc::new(
        ServerConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3")
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![server_cert], server_key)
            .expect("server certificate"),
    );

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind server");
    let address = listener.local_addr().expect("server address");
    let server = thread::spawn(move || {
        let (mut tcp, _) = listener.accept().expect("accept client");
        let mut connection =
            ServerConnection::new(server_config).expect("create server TLS connection");
        finish_server(&mut connection, &mut tcp);
        assert!(connection.peer_certificates().is_some_and(|chain| !chain.is_empty()));
        assert_eq!(
            connection.negotiated_key_exchange_group().map(|group| group.name()),
            Some(rustls::NamedGroup::X25519MLKEM768)
        );
        let channel_binding = exporter(&connection);
        let mut tls = StreamOwned::new(connection, tcp);
        assert_eq!(read_frame(&mut tls), REQUEST);

        let response = format!(
            "request_id=request-7|tenant=tenant-a|principal=service-a|operation=invoice.pay|resource=invoice-42|request_digest=sha256:request|server_identity=localhost|status=committed|result_digest=sha256:result|channel_binding={}",
            hex(&channel_binding)
        );
        write_frame(&mut tls, response.as_bytes());
        // The response is sent only over this authenticated TLS connection.
    });

    let mut tcp = TcpStream::connect(address).expect("connect client");
    let server_name = ServerName::try_from("localhost".to_owned()).expect("server name");
    let client_config = Arc::new(
        ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3")
            .with_root_certificates(server_roots)
            .with_client_auth_cert(vec![client_cert], client_key)
            .expect("client certificate"),
    );
    let mut connection =
        ClientConnection::new(client_config, server_name).expect("create client TLS connection");
    finish_client(&mut connection, &mut tcp);
    assert!(connection.peer_certificates().is_some_and(|chain| !chain.is_empty()));
    assert_eq!(
        connection.negotiated_key_exchange_group().map(|group| group.name()),
        Some(rustls::NamedGroup::X25519MLKEM768)
    );
    let channel_binding = exporter(&connection);
    let mut tls = StreamOwned::new(connection, tcp);
    write_frame(&mut tls, REQUEST);

    let received = read_frame(&mut tls);
    let expected = format!(
        "request_id=request-7|tenant=tenant-a|principal=service-a|operation=invoice.pay|resource=invoice-42|request_digest=sha256:request|server_identity=localhost|status=committed|result_digest=sha256:result|channel_binding={}",
        hex(&channel_binding)
    );
    assert_eq!(received, expected.as_bytes());
    assert!(!received.is_empty(), "terminal response must be present");
    server.join().expect("join TLS response server");
}
