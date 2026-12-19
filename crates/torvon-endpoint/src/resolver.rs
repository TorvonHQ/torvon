//! Turning a host name into the one address that is probed (FR-004, research R6).

use std::net::IpAddr;

/// Why a name could not be resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveError {
    /// The name does not exist or has no address.
    NotFound,
    /// The resolver did not answer in time.
    TimedOut,
}

/// Resolves a host name. `torvon-net` implements it with a time limit.
pub trait Resolver: Sync {
    /// Every address of `host`, in any order.
    fn resolve(&self, host: &str, port: u16) -> Result<Vec<IpAddr>, ResolveError>;
}

/// The addresses sorted so the same set always gives the same first one: IPv4 before IPv6, then
/// by value. The resolver's own order, which can change between runs, is never used.
pub fn sorted_addresses(mut addresses: Vec<IpAddr>) -> Vec<IpAddr> {
    addresses.sort_by_key(|address| (address.is_ipv6(), *address));
    addresses.dedup();
    addresses
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::sorted_addresses;

    fn ip(text: &str) -> IpAddr {
        text.parse().expect("an address")
    }

    #[test]
    fn ipv4_comes_before_ipv6_then_by_value() {
        let sorted = sorted_addresses(vec![
            ip("2001:db8::2"),
            ip("192.0.2.9"),
            ip("2001:db8::1"),
            ip("192.0.2.1"),
        ]);
        assert_eq!(
            sorted,
            [
                ip("192.0.2.1"),
                ip("192.0.2.9"),
                ip("2001:db8::1"),
                ip("2001:db8::2")
            ]
        );
    }

    #[test]
    fn the_order_the_resolver_returned_does_not_matter() {
        let one = sorted_addresses(vec![ip("192.0.2.2"), ip("192.0.2.1")]);
        let two = sorted_addresses(vec![ip("192.0.2.1"), ip("192.0.2.2")]);
        assert_eq!(one, two);
    }

    #[test]
    fn a_repeated_address_is_listed_once() {
        assert_eq!(
            sorted_addresses(vec![ip("192.0.2.1"), ip("192.0.2.1")]).len(),
            1
        );
    }
}
