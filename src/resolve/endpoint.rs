use crate::{Endpoint, EndpointRef};
use alloc::vec::IntoIter;
use core::net::SocketAddr;
use std::net::ToSocketAddrs;

/// The domain is resolved by the system resolver, which may block the thread.
///
/// # Examples
/// ```no_run
/// use address::Endpoint;
/// use std::net::TcpStream;
///
/// let endpoint: Endpoint = "example.com:443".parse().unwrap();
/// let stream: TcpStream = TcpStream::connect(&endpoint).unwrap();
/// ```
impl ToSocketAddrs for Endpoint {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        self.to_ref().to_socket_addrs()
    }
}

/// The domain is resolved by the system resolver, which may block the thread.
impl<'a> ToSocketAddrs for EndpointRef<'a> {
    type Iter = IntoIter<SocketAddr>;

    fn to_socket_addrs(&self) -> std::io::Result<Self::Iter> {
        (self.domain().name(), self.port()).to_socket_addrs()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Domain, Endpoint};
    use std::net::{SocketAddr, ToSocketAddrs};

    #[test]
    fn to_socket_addrs() {
        let endpoint: Endpoint = Domain::localhost().into_endpoint(80);

        let result: Vec<SocketAddr> = endpoint.to_socket_addrs().unwrap().collect();
        assert!(!result.is_empty());
        for socket in &result {
            assert!(socket.ip().is_loopback(), "socket={}", socket);
            assert_eq!(socket.port(), 80, "socket={}", socket);
        }

        let result_ref: Vec<SocketAddr> = endpoint.to_ref().to_socket_addrs().unwrap().collect();
        assert_eq!(result_ref, result);
    }
}
