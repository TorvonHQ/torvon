//! Name resolution through the operating system, within a time limit.

use std::net::{IpAddr, ToSocketAddrs};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use torvon_endpoint::{sorted_addresses, ResolveError, Resolver};

/// The operating system's resolver.
#[derive(Debug, Clone, Copy)]
pub struct SystemResolver {
    /// The longest a name may take to resolve.
    pub timeout: Duration,
}

impl Resolver for SystemResolver {
    fn resolve(&self, host: &str, port: u16) -> Result<Vec<IpAddr>, ResolveError> {
        let (sender, receiver) = mpsc::channel();
        let name = host.to_string();
        // The system call has no time limit of its own: a late answer is left behind.
        thread::spawn(move || {
            let found = (name.as_str(), port)
                .to_socket_addrs()
                .map(|addresses| addresses.map(|a| a.ip()).collect::<Vec<_>>());
            let _ = sender.send(found);
        });
        let found = receiver
            .recv_timeout(self.timeout)
            .map_err(|_| ResolveError::TimedOut)?
            .map_err(|_| ResolveError::NotFound)?;
        if found.is_empty() {
            return Err(ResolveError::NotFound);
        }
        Ok(sorted_addresses(found))
    }
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;

    use torvon_endpoint::Resolver;

    use super::SystemResolver;

    #[test]
    fn an_address_resolves_to_itself() {
        let resolver = SystemResolver {
            timeout: Duration::from_secs(5),
        };
        assert_eq!(
            resolver.resolve("127.0.0.1", 443),
            Ok(vec![IpAddr::V4(Ipv4Addr::LOCALHOST)])
        );
    }
}
