//! Checks decided by the server's first answer (research R1a). A hand-built `ClientHello` is
//! sent and only the reply is read: no key exchange message follows, so nothing is decrypted.

mod client_hello;
mod reply;

use std::io::Write;
use std::net::SocketAddr;

use rustls::crypto::aws_lc_rs;
use torvon_endpoint::{Acceptance, Ended, FirstReplyProbe, LegacyReply, LegacyRequest};

use crate::tcp_connect::connect;

const NOT_SENT: &str = "the offer could not be sent";

/// Probes with a `ClientHello` built here.
#[derive(Debug, Clone, Copy)]
pub struct HandBuiltProbe;

impl FirstReplyProbe for HandBuiltProbe {
    fn first_reply(&self, request: &LegacyRequest<'_>) -> LegacyReply {
        let mut random = [0u8; 32];
        let source = aws_lc_rs::default_provider().secure_random;
        if source.fill(&mut random).is_err() {
            return Acceptance::NotMeasured(NOT_SENT).into();
        }
        let hello = client_hello::build(request.offer, request.target.effective_sni(), &random);
        let address = SocketAddr::new(request.address, request.target.port());
        let mut stream = match connect(address, request.timeout) {
            Ok(stream) => stream,
            Err(failure) => {
                return LegacyReply {
                    answer: Acceptance::NotMeasured("the connection could not be made"),
                    ended: Some(Ended::NotConnected(failure)),
                }
            }
        };
        let limited = stream.set_write_timeout(Some(request.timeout));
        if limited.is_err() || stream.write_all(&hello).is_err() {
            return Acceptance::NotMeasured(NOT_SENT).into();
        }
        reply::read(&mut stream, request.offer, request.timeout)
    }
}
