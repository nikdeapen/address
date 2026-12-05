use crate::{SocketAddress, SocketAddressV4, SocketAddressV6};
use core::net::SocketAddr;
use core::option::IntoIter;
use std::net::ToSocketAddrs;

/// The `flow_info` & `scope_id` are zero for an IPv6 socket address.
impl ToSocketAddrs for SocketAddress {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        Ok(Some(self.to_std()).into_iter())
    }
}

impl ToSocketAddrs for SocketAddressV4 {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        self.to_socket().to_socket_addrs()
    }
}

/// The `flow_info` & `scope_id` are zero.
impl ToSocketAddrs for SocketAddressV6 {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        self.to_socket().to_socket_addrs()
    }
}

#[cfg(test)]
mod tests {
    use crate::{IPv4Address, IPv6Address, SocketAddress, SocketAddressV4, SocketAddressV6};
    use std::net::{SocketAddr, ToSocketAddrs};

    #[test]
    fn to_socket_addrs() {
        let v4: SocketAddressV4 = IPv4Address::LOCALHOST.to_socket(80);
        let v6: SocketAddressV6 = IPv6Address::LOCALHOST.to_socket(443);
        let test_cases: &[(SocketAddress, &str)] = &[
            (v4.to_socket(), "127.0.0.1:80"),
            (v6.to_socket(), "[::1]:443"),
        ];

        for (socket, expected) in test_cases {
            let expected: Vec<SocketAddr> = vec![expected.parse().unwrap()];
            let result: Vec<SocketAddr> = socket.to_socket_addrs().unwrap().collect();
            assert_eq!(result, expected, "socket={}", socket);
        }

        let result: Vec<SocketAddr> = v4.to_socket_addrs().unwrap().collect();
        assert_eq!(result, vec![v4.to_socket().to_std()]);

        let result: Vec<SocketAddr> = v6.to_socket_addrs().unwrap().collect();
        assert_eq!(result, vec![v6.to_socket().to_std()]);
    }
}
