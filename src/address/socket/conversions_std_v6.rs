use crate::SocketAddressV6;
use core::net::SocketAddrV6;

impl SocketAddressV6 {
    //! Standard Library Conversions

    /// Converts the IPv6 socket address to a standard library socket address.
    ///
    /// The `flow_info` & `scope_id` are zero.
    #[must_use]
    pub const fn to_std(self) -> SocketAddrV6 {
        self.to_std_with(0, 0)
    }

    /// Converts the IPv6 socket address to a standard library socket address.
    #[must_use]
    pub const fn to_std_with(self, flow_info: u32, scope_id: u32) -> SocketAddrV6 {
        SocketAddrV6::new(self.ip().to_std(), self.port(), flow_info, scope_id)
    }
}

/// The `flow_info` & `scope_id` are discarded.
impl From<SocketAddrV6> for SocketAddressV6 {
    fn from(socket: SocketAddrV6) -> Self {
        Self::new((*socket.ip()).into(), socket.port())
    }
}

impl From<SocketAddressV6> for SocketAddrV6 {
    fn from(socket: SocketAddressV6) -> Self {
        socket.to_std()
    }
}

#[cfg(test)]
mod tests {
    use crate::{IPv6Address, SocketAddressV6};
    use std::net::{Ipv6Addr, SocketAddrV6};

    #[test]
    fn to_std() {
        let socket: SocketAddressV6 = SocketAddressV6::new(IPv6Address::LOCALHOST, 80);
        let expected: SocketAddrV6 = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 80, 0, 0);

        let result: SocketAddrV6 = socket.to_std();
        assert_eq!(result, expected);

        let result: SocketAddrV6 = socket.into();
        assert_eq!(result, expected);
    }

    #[test]
    fn to_std_with() {
        let socket: SocketAddressV6 = SocketAddressV6::new(IPv6Address::LOCALHOST, 80);
        let result: SocketAddrV6 = socket.to_std_with(123, 456);
        let expected: SocketAddrV6 = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 80, 123, 456);
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let expected: SocketAddressV6 = SocketAddressV6::new(IPv6Address::LOCALHOST, 80);

        let result: SocketAddressV6 = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 80, 0, 0).into();
        assert_eq!(result, expected);

        let result: SocketAddressV6 = SocketAddrV6::new(Ipv6Addr::LOCALHOST, 80, 123, 456).into();
        assert_eq!(result, expected);
    }
}
