//! torvon-net: the only crate that opens a network connection. It implements the traits of
//! `torvon-endpoint` and connects only to the address it is given.

mod handshake;
mod pool;
mod resolve;
mod rustls_probe;
mod tcp_connect;
#[cfg(feature = "test-server")]
pub mod test_server;
mod trust_store;
mod verifier;

pub use pool::in_parallel;
pub use resolve::SystemResolver;
pub use rustls_probe::RustlsProbe;
pub use trust_store::TrustAnchors;
