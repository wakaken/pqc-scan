use std::{error::Error, io::Read, net::{SocketAddr, TcpStream}, sync::Arc, time::Duration};
use rustls::{ClientConnection, NamedGroup, RootCertStore, StreamOwned};
use rustls::pki_types::{CertificateDer, ServerName};

// The root certificate must arrive through an authenticated provisioning channel.
// X25519 fallback is explicitly allowed; success alone is not hybrid proof.
pub fn connect(address: SocketAddr, hostname: &str, root: Vec<u8>) -> Result<NamedGroup, Box<dyn Error>> {
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from(root))?;
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    provider.kx_groups = std::vec![
        rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768,
        rustls::crypto::aws_lc_rs::kx_group::X25519,
    ];
    provider.cipher_suites = std::vec![
        rustls::crypto::aws_lc_rs::cipher_suite::TLS13_AES_128_GCM_SHA256,
        rustls::crypto::aws_lc_rs::cipher_suite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256,
    ];
    let config = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let socket = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
    socket.set_write_timeout(Some(Duration::from_secs(5)))?;
    let connection = ClientConnection::new(Arc::new(config), ServerName::try_from(hostname.to_owned())?)?;
    let mut stream = StreamOwned::new(connection, socket);
    let mut reply = [0u8; 1];
    stream.read_exact(&mut reply)?;
    if reply != [b'K'] { return Err("unexpected peer response".into()); }
    if stream.conn.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3) {
        return Err("TLS 1.3 required".into());
    }
    Ok(stream.conn.negotiated_key_exchange_group().ok_or("missing negotiated group")?.name())
}
