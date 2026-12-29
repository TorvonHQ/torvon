//! A TLS server on `127.0.0.1` for tests, built only with the `test-server` feature. Its
//! certificate is made in memory on each run. It logs the groups each `ClientHello` offered.
#![allow(clippy::expect_used)] // test support fails loudly when setup fails
#![allow(missing_docs, clippy::missing_panics_doc)] // test support

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use rustls::crypto::aws_lc_rs::{self, kx_group};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::server::{ClientHello, ResolvesServerCert, WebPkiClientVerifier};
use rustls::sign::CertifiedKey;
use rustls::{
    RootCertStore, ServerConfig, ServerConnection, SignatureScheme, SupportedProtocolVersion,
};

use crate::test_chain::{self, Shape};

/// The provider's groups, so a test can pick them without depending on rustls.
pub use rustls::crypto::aws_lc_rs::kx_group as groups;

/// Only TLS 1.2.
pub static TLS12_ONLY: &[&SupportedProtocolVersion] = &[&rustls::version::TLS12];

/// The certificates the server presents. All are made in memory on each run.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// One self-signed certificate.
    SelfSigned,
    /// A leaf and the authority that signed it, both sent.
    SignedByTestCa,
    /// An ML-DSA-44 leaf when the client offers its scheme, an ECDSA leaf otherwise.
    MlDsaWhenOffered,
    /// A P-256 leaf and intermediate under a P-384 root; `public` puts a reserved policy
    /// identifier on the leaf.
    P256Issuer { public: bool },
    /// A P-384 leaf and intermediate under a P-256 root.
    P256Root { public: bool },
    /// The chain of `P256Issuer`, not public, with a leaf that is no longer valid.
    ExpiredLeaf,
}

/// Whether the server asks for a client certificate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClientAuth {
    None,
    Optional,
    Required,
}

pub struct Options {
    pub groups: Vec<&'static dyn SupportedKxGroup>,
    pub versions: &'static [&'static SupportedProtocolVersion],
    pub client_auth: ClientAuth,
    /// Drop, unread, any `ClientHello` longer than one packet.
    pub drop_large_hello: bool,
    pub identity: Identity,
    /// Written back once a request ends in a blank line.
    pub http_response: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            groups: vec![kx_group::X25519],
            versions: rustls::ALL_VERSIONS,
            client_auth: ClientAuth::None,
            drop_large_hello: false,
            identity: Identity::SelfSigned,
            http_response: None,
        }
    }
}

pub struct Server {
    pub port: u16,
    /// The code points of the groups each `ClientHello` offered, in the order received.
    pub offered: Arc<Mutex<Vec<Vec<u16>>>>,
    /// The test authority in PEM, when the identity has one.
    pub ca_pem: Option<String>,
    /// The certificates it can present, as bytes, so a test can look for them in outputs.
    pub certificates: Vec<Vec<u8>>,
    /// Application data received after handshakes, in bytes.
    pub application_bytes: Arc<AtomicUsize>,
    /// The application data itself.
    pub request: Arc<Mutex<Vec<u8>>>,
}

fn self_signed() -> (CertificateDer<'static>, PrivatePkcs8KeyDer<'static>) {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("a cert");
    (
        made.cert.der().clone(),
        PrivatePkcs8KeyDer::from(made.signing_key.serialize_der()),
    )
}

type Signer = rcgen::Issuer<'static, rcgen::KeyPair>;

/// A test authority: what signs, and its certificate.
fn authority(algorithm: &'static rcgen::SignatureAlgorithm) -> (Signer, rcgen::Certificate) {
    let key = rcgen::KeyPair::generate_for(algorithm).expect("a key");
    let mut params = rcgen::CertificateParams::new(Vec::new()).expect("params");
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    // Each authority has its own name, so one is never taken for another.
    let unique = format!("test CA \u{1b}[31m {:?}", key.public_key_raw().get(..8));
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, unique);
    let certificate = params.self_signed(&key).expect("a CA");
    (rcgen::Issuer::new(params, key), certificate)
}

/// A leaf for `localhost` signed by `signer`, followed by the authority.
fn chain_under(
    signer: &Signer,
    ca: &rcgen::Certificate,
    algorithm: &'static rcgen::SignatureAlgorithm,
) -> Arc<CertifiedKey> {
    let key = rcgen::KeyPair::generate_for(algorithm).expect("a key");
    let params = rcgen::CertificateParams::new(vec!["localhost".to_string()]).expect("params");
    let leaf = params.signed_by(&key, signer).expect("a leaf");
    let private = PrivatePkcs8KeyDer::from(key.serialize_der()).into();
    let signing = aws_lc_rs::sign::any_supported_type(&private).expect("a signing key");
    Arc::new(CertifiedKey::new(
        vec![leaf.der().clone(), ca.der().clone()],
        signing,
    ))
}

#[derive(Debug)]
struct Presents {
    post_quantum: Option<Arc<CertifiedKey>>,
    classical: Arc<CertifiedKey>,
}

impl Presents {
    fn certificates(&self) -> Vec<Vec<u8>> {
        self.post_quantum
            .iter()
            .chain([&self.classical])
            .flat_map(|key| key.cert.iter().map(|der| der.to_vec()))
            .collect()
    }
}

impl ResolvesServerCert for Presents {
    fn resolve(&self, hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let offered = hello
            .signature_schemes()
            .contains(&SignatureScheme::ML_DSA_44);
        let chosen = self.post_quantum.as_ref().filter(|_| offered);
        Some(Arc::clone(chosen.unwrap_or(&self.classical)))
    }
}

/// What the server presents, and the authority to trust for it.
fn presented(identity: Identity) -> (Arc<Presents>, Option<String>) {
    let shaped = match identity {
        Identity::P256Issuer { public } => Some((Shape::A, public, false)),
        Identity::P256Root { public } => Some((Shape::B, public, false)),
        Identity::ExpiredLeaf => Some((Shape::A, false, true)),
        _ => None,
    };
    if let Some((shape, public, expired)) = shaped {
        let (classical, root) = test_chain::chain(shape, public, expired);
        let presents = Presents {
            post_quantum: None,
            classical,
        };
        return (Arc::new(presents), Some(root));
    }
    let ecdsa = &rcgen::PKCS_ECDSA_P256_SHA256;
    let (signer, ca) = authority(ecdsa);
    let classical = chain_under(&signer, &ca, ecdsa);
    let post_quantum = (identity == Identity::MlDsaWhenOffered)
        .then(|| chain_under(&signer, &ca, &rcgen::PKCS_ML_DSA_44));
    if identity == Identity::SelfSigned {
        let (cert, key) = self_signed();
        let signing = aws_lc_rs::sign::any_supported_type(&key.into()).expect("a signing key");
        let classical = Arc::new(CertifiedKey::new(vec![cert], signing));
        let presents = Presents {
            post_quantum: None,
            classical,
        };
        return (Arc::new(presents), None);
    }
    let presents = Presents {
        post_quantum,
        classical,
    };
    (Arc::new(presents), Some(ca.pem()))
}

fn config(options: &Options, resolver: Arc<dyn ResolvesServerCert>) -> Arc<ServerConfig> {
    let provider = Arc::new(CryptoProvider {
        kx_groups: options.groups.clone(),
        ..aws_lc_rs::default_provider()
    });
    let builder = ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_protocol_versions(options.versions)
        .expect("versions");
    let builder = if options.client_auth == ClientAuth::None {
        builder.with_no_client_auth()
    } else {
        let mut roots = RootCertStore::empty();
        roots.add(self_signed().0).expect("a root");
        let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider);
        let verifier = if options.client_auth == ClientAuth::Optional {
            verifier.allow_unauthenticated()
        } else {
            verifier
        };
        builder.with_client_cert_verifier(verifier.build().expect("a verifier"))
    };
    Arc::new(builder.with_cert_resolver(resolver))
}

/// Starts a server that serves connections until the test process ends.
#[allow(clippy::needless_pass_by_value)] // each call site builds its options in place
pub fn start(options: Options) -> Server {
    let (presents, ca_pem) = presented(options.identity);
    let certificates = presents.certificates();
    let config = config(&options, presents);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
    let port = listener.local_addr().expect("address").port();
    let offered = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&offered);
    let drop_large = options.drop_large_hello;
    let application_bytes = Arc::new(AtomicUsize::new(0));
    let received = Arc::clone(&application_bytes);
    let response = options.http_response;
    let request = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&request);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if let Some((mut connection, mut stream)) = serve(stream, &config, &log, drop_large) {
                let data = exchange(&mut connection, &mut stream, response.as_deref());
                received.fetch_add(data.len(), Ordering::SeqCst);
                seen.lock().expect("lock").extend(data);
            }
        }
    });
    Server {
        port,
        offered,
        ca_pem,
        certificates,
        application_bytes,
        request,
    }
}

fn serve(
    mut stream: TcpStream,
    config: &Arc<ServerConfig>,
    log: &Mutex<Vec<Vec<u16>>>,
    drop_large: bool,
) -> Option<(ServerConnection, TcpStream)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut header = [0u8; 5];
    if stream.read_exact(&mut header).is_err() {
        return None;
    }
    let length = usize::from(u16::from_be_bytes([header[3], header[4]]));
    if drop_large && length > 1000 {
        // Closing with unread bytes waiting resets the connection.
        thread::sleep(Duration::from_millis(100));
        return None;
    }
    let mut record = header.to_vec();
    record.resize(5 + length, 0);
    if stream.read_exact(&mut record[5..]).is_err() {
        return None;
    }
    log.lock().expect("lock").push(offered_groups(&record));
    let Ok(mut connection) = ServerConnection::new(Arc::clone(config)) else {
        return None;
    };
    let mut rest = record.as_slice();
    while !rest.is_empty() {
        if connection.read_tls(&mut rest).is_err() {
            return None;
        }
        if connection.process_new_packets().is_err() {
            let _ = connection.write_tls(&mut stream);
            return None;
        }
    }
    let _ = connection.complete_io(&mut stream);
    let _ = stream.flush();
    Some((connection, stream))
}

/// What the client sends after the handshake, until it closes; answers once with `response`.
fn exchange(
    connection: &mut ServerConnection,
    stream: &mut TcpStream,
    mut response: Option<&str>,
) -> Vec<u8> {
    let mut data = Vec::new();
    let mut buffer = [0u8; 1024];
    loop {
        while let Ok(read @ 1..) = connection.reader().read(&mut buffer) {
            data.extend_from_slice(&buffer[..read]);
        }
        if data.windows(4).any(|w| w == b"\r\n\r\n") {
            if let Some(text) = response.take() {
                let _ = connection.writer().write_all(text.as_bytes());
                connection.send_close_notify();
                while connection.wants_write() && connection.write_tls(stream).is_ok() {}
            }
        }
        match connection.read_tls(stream) {
            Ok(1..) if connection.process_new_packets().is_ok() => {}
            _ => return data,
        }
    }
}

fn be16(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]))
}

/// The `supported_groups` extension of a `ClientHello` record, without GREASE handling.
fn offered_groups(record: &[u8]) -> Vec<u16> {
    // Record header, handshake header, version and random.
    let mut at = 5 + 4 + 2 + 32;
    at += 1 + usize::from(record[at]);
    at += 2 + be16(record, at);
    at += 1 + usize::from(record[at]);
    at += 2;
    while at + 4 <= record.len() {
        let (kind, length) = (be16(record, at), be16(record, at + 2));
        if kind == 10 {
            let list = &record[at + 6..at + 4 + length];
            let (pairs, _) = list.as_chunks::<2>();
            return pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
        }
        at += 4 + length;
    }
    Vec::new()
}
