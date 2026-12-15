use super::{after, before};
use rustls::{crypto::{aws_lc_rs}, pki_types::PrivatePkcs8KeyDer, NamedGroup, ServerConfig, ServerConnection, StreamOwned};
use std::{io::Write, net::TcpListener, sync::Arc, thread, time::Duration};

type Connector = fn(std::net::SocketAddr, &str, Vec<u8>) -> Result<NamedGroup, Box<dyn std::error::Error>>;

fn run(connect: Connector, group: NamedGroup, bad: &str) -> (Result<NamedGroup,String>, Result<(),String>) {
    let certified = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    let certificate = certified.cert.der().clone();
    let root = if bad == "trust" {
        rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap().cert.der().to_vec()
    } else {certificate.to_vec()};
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups.retain(|g| g.name() == group);
    assert_eq!(provider.kx_groups.len(),1);
    let config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13]).unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![certificate], PrivatePkcs8KeyDer::from(certified.key_pair.serialize_der()).into()).unwrap();
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    let address=listener.local_addr().unwrap();
    let peer=thread::spawn(move || -> Result<(),String> {
        let (socket,_)=listener.accept().map_err(|e|format!("{e:?}"))?;
        socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        socket.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let connection=ServerConnection::new(Arc::new(config)).unwrap();
        let mut stream=StreamOwned::new(connection,socket);
        while stream.conn.is_handshaking() {
            stream.conn.complete_io(&mut stream.sock).map_err(|e|format!("{e:?}"))?;
        }
        assert_eq!(stream.conn.protocol_version(),Some(rustls::ProtocolVersion::TLSv1_3));
        assert_eq!(stream.conn.negotiated_key_exchange_group().unwrap().name(),group);
        stream.write_all(b"K").map_err(|e|format!("{e:?}"))?;
        stream.flush().map_err(|e|format!("{e:?}"))?;
        Ok(())
    });
    let hostname=if bad=="hostname" {"wrong.invalid"} else {"localhost"};
    let result=connect(address,hostname,root).map_err(|e|format!("{e:?}"));
    (result,peer.join().unwrap())
}

#[test] fn before_classical() {let (c,s)=run(before::connect,NamedGroup::X25519,"");assert_eq!(c.unwrap(),NamedGroup::X25519);s.unwrap();}
#[test] fn before_rejects_hybrid_only() {let(c,s)=run(before::connect,NamedGroup::X25519MLKEM768,"");assert!(c.is_err());assert!(s.unwrap_err().contains("NoKxGroupsInCommon"));}
#[test] fn after_hybrid() {let(c,s)=run(after::connect,NamedGroup::X25519MLKEM768,"");assert_eq!(c.unwrap(),NamedGroup::X25519MLKEM768);s.unwrap();}
#[test] fn explicit_classical_fallback() {let(c,s)=run(after::connect,NamedGroup::X25519,"");assert_eq!(c.unwrap(),NamedGroup::X25519);s.unwrap();}
#[test] fn wrong_trust() {let(c,s)=run(after::connect,NamedGroup::X25519MLKEM768,"trust");let error=c.unwrap_err();assert!(error.contains("BadSignature"),"{error}");assert!(s.is_err());}
#[test] fn wrong_hostname() {let(c,s)=run(after::connect,NamedGroup::X25519MLKEM768,"hostname");let error=c.unwrap_err();assert!(error.contains("NotValidForName"),"{error}");assert!(s.is_err());}
#[test] fn provider_availability_and_preference() {
 let p=aws_lc_rs::default_provider();
 assert!(!p.fips());
 assert!(p.kx_groups.iter().any(|g|g.name()==NamedGroup::X25519MLKEM768));
 if cfg!(feature="pq") {assert_eq!(p.kx_groups[0].name(),NamedGroup::X25519MLKEM768);}
 else {assert_eq!(p.kx_groups[0].name(),NamedGroup::X25519);}
}
#[test] fn empty_provider_rejected() {
 let mut p=aws_lc_rs::default_provider();p.kx_groups.clear();
 assert!(rustls::ClientConfig::builder_with_provider(Arc::new(p)).with_protocol_versions(&[&rustls::version::TLS13]).is_err());
}
// This explicit provider is a classical-only negative control; it is not the recipe.
#[cfg(feature="ring-control")]
#[test] fn ring_cannot_offer_hybrid() {
 fn ring_connect(a:std::net::SocketAddr,h:&str,r:Vec<u8>) -> Result<NamedGroup,Box<dyn std::error::Error>> {
  use std::io::Read;
  let p=rustls::crypto::ring::default_provider();
  assert!(!p.kx_groups.iter().any(|g|g.name()==NamedGroup::X25519MLKEM768));
  let mut roots=rustls::RootCertStore::empty();roots.add(rustls::pki_types::CertificateDer::from(r))?;
  let config=rustls::ClientConfig::builder_with_provider(Arc::new(p)).with_protocol_versions(&[&rustls::version::TLS13])?.with_root_certificates(roots).with_no_client_auth();
  let socket=std::net::TcpStream::connect_timeout(&a,Duration::from_secs(5))?;
  socket.set_read_timeout(Some(Duration::from_secs(5)))?;socket.set_write_timeout(Some(Duration::from_secs(5)))?;
  let c=rustls::ClientConnection::new(Arc::new(config),rustls::pki_types::ServerName::try_from(h.to_owned())?)?;
  let mut s=StreamOwned::new(c,socket);let mut b=[0];s.read_exact(&mut b)?;
  Ok(s.conn.negotiated_key_exchange_group().unwrap().name())
 }
 let(c,s)=run(ring_connect,NamedGroup::X25519MLKEM768,"");assert!(c.is_err());assert!(s.unwrap_err().contains("NoKxGroupsInCommon"));
}

#[test] fn after_nonoverlap() {let(c,s)=run(after::connect,NamedGroup::secp384r1,"");assert!(c.is_err());assert!(s.unwrap_err().contains("NoKxGroupsInCommon"));}
