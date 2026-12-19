//! A probe that completes a handshake offering exactly the groups asked for. The connection is
//! closed after the handshake; the only application data is one `HEAD /`, when asked for.

use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use rustls::client::Resumption;
use rustls::crypto::aws_lc_rs;
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, ProtocolVersion};
use torvon_endpoint::{
    CertificateBytes, ChainValidation, GroupTable, HandshakeProbe, Outcome, ProbeRequest,
    TlsVersion,
};

use crate::handshake::{drive, flush};
use crate::head_probe::response_headers;
use crate::tcp_connect::connect;
use crate::trust_store::TrustAnchors;
use crate::verifier::{AcceptEveryChain, NoteClientAuth};

const UNSUPPORTED: &str = "this build cannot offer the group";

/// Probes by completing handshakes with rustls.
#[derive(Debug, Clone, Copy)]
pub struct RustlsProbe<'a> {
    table: &'a GroupTable,
    anchors: Option<&'a TrustAnchors>,
}

impl<'a> RustlsProbe<'a> {
    /// A probe that knows the groups of `table`. It validates no chain.
    pub fn new(table: &'a GroupTable) -> Self {
        Self {
            table,
            anchors: None,
        }
    }

    /// The same probe, checking each chain against `anchors`.
    #[must_use]
    pub fn checking_against(mut self, anchors: &'a TrustAnchors) -> Self {
        self.anchors = Some(anchors);
        self
    }

    /// The provider's groups for `names`, matched by code point, in the order given.
    fn kx_groups(self, names: &[String]) -> Option<Vec<&'static dyn SupportedKxGroup>> {
        names
            .iter()
            .map(|name| {
                let wire_id = self.table.group(name)?.wire_id;
                aws_lc_rs::ALL_KX_GROUPS
                    .iter()
                    .copied()
                    .find(|group| u16::from(group.name()) == wire_id)
            })
            .collect()
    }

    fn name_of(self, group: &dyn SupportedKxGroup) -> Option<String> {
        let wire_id = u16::from(group.name());
        let found = self.table.groups().iter().find(|g| g.wire_id == wire_id);
        found.map(|g| g.name.clone())
    }

    /// The connection for `request`, and the flag set if the server asks for a certificate.
    fn client(
        self,
        request: &ProbeRequest<'_>,
        name: ServerName<'static>,
    ) -> Option<(ClientConnection, Arc<AtomicBool>)> {
        let provider = CryptoProvider {
            kx_groups: self.kx_groups(&request.groups)?,
            ..aws_lc_rs::default_provider()
        };
        let versions: &[_] = if request.allow_tls12 {
            rustls::ALL_VERSIONS
        } else {
            &[&rustls::version::TLS13]
        };
        let client_auth = Arc::new(NoteClientAuth::default());
        let asked = client_auth.asked();
        let mut config = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_protocol_versions(versions)
            .ok()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptEveryChain))
            .with_client_cert_resolver(client_auth);
        config.resumption = Resumption::disabled();
        let connection = ClientConnection::new(Arc::new(config), name).ok()?;
        Some((connection, asked))
    }

    /// What a connection that got as far as the server's certificate shows.
    fn completed(
        self,
        connection: &ClientConnection,
        name: &ServerName<'_>,
        asked: bool,
    ) -> Option<Outcome> {
        let group = connection.negotiated_key_exchange_group()?;
        let version = match connection.protocol_version()? {
            ProtocolVersion::TLSv1_2 => TlsVersion::Tls12,
            ProtocolVersion::TLSv1_3 => TlsVersion::Tls13,
            _ => return None,
        };
        let sent = connection.peer_certificates()?;
        let validation = self
            .anchors
            .map_or(ChainValidation::NotRun, |a| a.validate(sent, name));
        let chain = sent
            .iter()
            .map(|der| CertificateBytes::new(der.to_vec()))
            .collect();
        Some(Outcome::Completed {
            negotiated_group: self.name_of(group)?,
            version,
            chain,
            validation,
            client_auth_requested: asked,
            response_headers: Vec::new(),
        })
    }
}

/// Adds the answer to one `HEAD /` to a completed handshake.
fn with_headers(
    mut outcome: Outcome,
    connection: &mut ClientConnection,
    stream: &mut TcpStream,
    request: &ProbeRequest<'_>,
) -> Outcome {
    if let Outcome::Completed {
        response_headers: headers,
        ..
    } = &mut outcome
    {
        let host = host_header(request);
        *headers = response_headers(connection, stream, &host, request.timeout);
    }
    outcome
}

/// The `Host` value: the server name, or the address as written, with a port other than 443.
fn host_header(request: &ProbeRequest<'_>) -> String {
    let port = request.target.port();
    match request.target.effective_sni() {
        Some(name) if port == 443 => name.to_string(),
        Some(name) => format!("{name}:{port}"),
        None => request.target.host_port(),
    }
}

/// Without a server name, the address stands in and no name is sent.
fn server_name(request: &ProbeRequest<'_>) -> Option<ServerName<'static>> {
    match request.target.effective_sni() {
        Some(name) => ServerName::try_from(name.to_string()).ok(),
        None => Some(ServerName::IpAddress(request.address.into())),
    }
}

impl HandshakeProbe for RustlsProbe<'_> {
    fn probe(&self, request: &ProbeRequest<'_>) -> Outcome {
        let Some(name) = server_name(request) else {
            return Outcome::NotRun(UNSUPPORTED);
        };
        let Some((mut connection, asked)) = self.client(request, name.clone()) else {
            return Outcome::NotRun(UNSUPPORTED);
        };
        let address = SocketAddr::new(request.address, request.target.port());
        let mut stream = match connect(address, request.timeout) {
            Ok(stream) => stream,
            Err(failure) => return Outcome::Failed(failure),
        };
        let driven = drive(&mut connection, &mut stream, request.timeout);
        let asked = asked.load(Ordering::Relaxed);
        let outcome = match driven {
            Ok(()) => self.completed(&connection, &name, asked).map(|done| {
                if request.head_request {
                    with_headers(done, &mut connection, &mut stream, request)
                } else {
                    done
                }
            }),
            // A server that requires a certificate ends the handshake after it has shown its
            // group and chain: both were measured.
            Err(failed) => Some(
                self.completed(&connection, &name, asked)
                    .filter(|_| asked)
                    .unwrap_or(failed),
            ),
        };
        connection.send_close_notify();
        flush(&mut connection, &mut stream);
        outcome.unwrap_or(Outcome::NotRun(UNSUPPORTED))
    }
}
