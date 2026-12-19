//! Checks decided by the server's first answer (research R1a). A hand-built `ClientHello` is
//! sent and only the reply is read: no key exchange message follows, so nothing is decrypted.

mod client_hello;
mod reply;

use std::io::Write;
use std::net::SocketAddr;

use rustls::crypto::aws_lc_rs;
use torvon_endpoint::{Acceptance, FirstReplyProbe, LegacyRequest};

use crate::tcp_connect::connect;

const NOT_SENT: &str = "the offer could not be sent";

/// Probes with a `ClientHello` built here.
#[derive(Debug, Clone, Copy)]
pub struct HandBuiltProbe;

impl FirstReplyProbe for HandBuiltProbe {
    fn first_reply(&self, request: &LegacyRequest<'_>) -> Acceptance {
        let mut random = [0u8; 32];
        let source = aws_lc_rs::default_provider().secure_random;
        if source.fill(&mut random).is_err() {
            return Acceptance::NotMeasured(NOT_SENT);
        }
        let hello = client_hello::build(request.offer, request.target.effective_sni(), &random);
        let address = SocketAddr::new(request.address, request.target.port());
        let Ok(mut stream) = connect(address, request.timeout) else {
            return Acceptance::NotMeasured("the connection could not be made");
        };
        let limited = stream.set_write_timeout(Some(request.timeout));
        if limited.is_err() || stream.write_all(&hello).is_err() {
            return Acceptance::NotMeasured(NOT_SENT);
        }
        reply::read(&mut stream, request.offer, request.timeout)
    }
}
