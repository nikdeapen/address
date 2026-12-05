use crate::{Authority, AuthorityRef, EndpointRef, HostRef};
use alloc::vec;
use alloc::vec::IntoIter;
use core::net::SocketAddr;
use std::net::ToSocketAddrs;

/// A domain host is resolved by the system resolver, which may block the thread.
///
/// An IP address host is returned without a lookup.
impl ToSocketAddrs for Authority {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        self.to_ref().to_socket_addrs()
    }
}

/// A domain host is resolved by the system resolver, which may block the thread.
///
/// An IP address host is returned without a lookup.
impl<'a> ToSocketAddrs for AuthorityRef<'a> {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        match self.host() {
            HostRef::Domain(domain) => EndpointRef::new(domain, self.port()).to_socket_addrs(),
            HostRef::IPAddress(ip) => Ok(vec![ip.to_socket(self.port()).to_std()].into_iter()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Authority, Domain, IPv4Address, IPv6Address};
    use std::net::{SocketAddr, ToSocketAddrs};

    #[test]
    fn to_socket_addrs_ip() {
        let test_cases: &[(Authority, &str)] = &[
            (
                IPv4Address::LOCALHOST.to_host().into_authority(80),
                "127.0.0.1:80",
            ),
            (
                IPv6Address::LOCALHOST.to_host().into_authority(443),
                "[::1]:443",
            ),
        ];

        for (authority, expected) in test_cases {
            let expected: Vec<SocketAddr> = vec![expected.parse().unwrap()];

            let result: Vec<SocketAddr> = authority.to_socket_addrs().unwrap().collect();
            assert_eq!(result, expected, "authority={}", authority);

            let result: Vec<SocketAddr> = authority.to_ref().to_socket_addrs().unwrap().collect();
            assert_eq!(result, expected, "authority={}", authority);
        }
    }

    #[test]
    fn to_socket_addrs_domain() {
        let authority: Authority = Domain::localhost().into_host().into_authority(80);

        let result: Vec<SocketAddr> = authority.to_socket_addrs().unwrap().collect();
        assert!(!result.is_empty());
        for socket in &result {
            assert!(socket.ip().is_loopback(), "socket={}", socket);
            assert_eq!(socket.port(), 80, "socket={}", socket);
        }

        let result_ref: Vec<SocketAddr> = authority.to_ref().to_socket_addrs().unwrap().collect();
        assert_eq!(result_ref, result);
    }
}
