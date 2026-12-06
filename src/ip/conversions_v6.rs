use crate::ConversionError::NotIPv4Address;
#[cfg(feature = "alloc")]
use crate::Host;
use crate::{ConversionError, HostRef, IPAddress, IPv4Address, IPv6Address, SocketAddressV6};

impl IPv6Address {
    //! Conversions

    /// Converts an IPv4-compatible `(::a.b.c.d)` address to an IPv4 address.
    ///
    /// # Notes
    /// - Any address in `::/96` matches the compatible pattern.
    ///     - This includes `::1`, the IPv6 loopback, which converts to `0.0.0.1`.
    /// - An IPv4-mapped address is an error; see [`Self::to_v4_mapped`].
    pub const fn to_v4_compatible(self) -> Result<IPv4Address, ConversionError> {
        match self.address() {
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, a, b, c, d] => Ok(IPv4Address::new([a, b, c, d])),
            _ => Err(NotIPv4Address),
        }
    }

    /// Converts an IPv4-mapped `(::ffff:a.b.c.d)` address to an IPv4 address.
    ///
    /// An IPv4-compatible address is an error; see [`Self::to_v4_compatible`].
    pub const fn to_v4_mapped(self) -> Result<IPv4Address, ConversionError> {
        match self.address() {
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, a, b, c, d] => {
                Ok(IPv4Address::new([a, b, c, d]))
            }
            _ => Err(NotIPv4Address),
        }
    }

    /// Converts an IPv4-mapped `(::ffff:a.b.c.d)` address to its IPv4 address.
    ///
    /// Any other address is returned as an IPv6 address.
    pub const fn to_canonical(self) -> IPAddress {
        match self.to_v4_mapped() {
            Ok(ip) => ip.to_ip(),
            Err(_) => self.to_ip(),
        }
    }

    /// Converts the address to an IP address.
    pub const fn to_ip(self) -> IPAddress {
        IPAddress::V6(self)
    }

    /// Converts the address to a socket address with the `port`.
    pub const fn to_socket(self, port: u16) -> SocketAddressV6 {
        SocketAddressV6::new(self, port)
    }

    /// Converts the address to a host.
    #[cfg(feature = "alloc")]
    pub const fn to_host(self) -> Host {
        Host::IPAddress(self.to_ip())
    }

    /// Converts the address to a host reference.
    pub const fn to_host_ref(self) -> HostRef<'static> {
        HostRef::IPAddress(self.to_ip())
    }
}

impl TryFrom<IPAddress> for IPv6Address {
    type Error = ConversionError;

    fn try_from(ip: IPAddress) -> Result<Self, Self::Error> {
        ip.to_v6()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{NotIPv4Address, NotIPv6Address};
    #[cfg(feature = "alloc")]
    use crate::Host;
    use crate::{ConversionError, HostRef, IPAddress, IPv4Address, IPv6Address, SocketAddressV6};

    #[test]
    fn to_v4_compatible() {
        let test_cases: &[(IPv6Address, Result<IPv4Address, ConversionError>)] = &[
            (
                IPv6Address::from([0, 0, 0, 0, 0, 0, 0x7F00, 1]),
                Ok(IPv4Address::LOCALHOST),
            ),
            (IPv6Address::LOCALHOST, Ok(IPv4Address::from([0, 0, 0, 1]))),
            (IPv6Address::UNSPECIFIED, Ok(IPv4Address::UNSPECIFIED)),
            (
                IPv6Address::from([0, 0, 0, 0, 0, 0xFFFF, 0x7F00, 1]),
                Err(NotIPv4Address),
            ),
            (
                IPv6Address::from([1, 0, 0, 0, 0, 0, 0, 0]),
                Err(NotIPv4Address),
            ),
            (
                IPv6Address::from([0, 0, 0, 0, 0, 1, 0, 0]),
                Err(NotIPv4Address),
            ),
        ];

        for (ip, expected) in test_cases {
            let result: Result<IPv4Address, ConversionError> = ip.to_v4_compatible();
            assert_eq!(result, *expected, "ip={}", ip);
        }
    }

    #[test]
    fn to_v4_mapped() {
        let test_cases: &[(IPv6Address, Result<IPv4Address, ConversionError>)] = &[
            (
                IPv6Address::from([0, 0, 0, 0, 0, 0xFFFF, 0x7F00, 1]),
                Ok(IPv4Address::LOCALHOST),
            ),
            (
                IPv6Address::from([0, 0, 0, 0, 0, 0, 0x7F00, 1]),
                Err(NotIPv4Address),
            ),
            (IPv6Address::LOCALHOST, Err(NotIPv4Address)),
            (IPv6Address::UNSPECIFIED, Err(NotIPv4Address)),
            (
                IPv6Address::from([1, 0, 0, 0, 0, 0xFFFF, 0x7F00, 1]),
                Err(NotIPv4Address),
            ),
        ];

        for (ip, expected) in test_cases {
            let result: Result<IPv4Address, ConversionError> = ip.to_v4_mapped();
            assert_eq!(result, *expected, "ip={}", ip);
        }
    }

    #[test]
    fn v4_round_trip() {
        let ip: IPv4Address = IPv4Address::LOCALHOST;
        assert_eq!(ip.to_v6_compatible().to_v4_compatible(), Ok(ip));
        assert_eq!(ip.to_v6_mapped().to_v4_mapped(), Ok(ip));
        assert_eq!(ip.to_v6_compatible().to_v4_mapped(), Err(NotIPv4Address));
        assert_eq!(ip.to_v6_mapped().to_v4_compatible(), Err(NotIPv4Address));
    }

    #[test]
    fn to_canonical() {
        let mapped: IPv6Address = IPv4Address::LOCALHOST.to_v6_mapped();
        let compatible: IPv6Address = IPv4Address::LOCALHOST.to_v6_compatible();
        let test_cases: &[(IPv6Address, IPAddress)] = &[
            (mapped, IPv4Address::LOCALHOST.to_ip()),
            (compatible, compatible.to_ip()),
            (IPv6Address::LOCALHOST, IPv6Address::LOCALHOST.to_ip()),
            (IPv6Address::UNSPECIFIED, IPv6Address::UNSPECIFIED.to_ip()),
        ];

        for (ip, expected) in test_cases {
            let result: IPAddress = ip.to_canonical();
            assert_eq!(result, *expected, "ip={}", ip);
            assert_eq!(result.to_std(), ip.to_std().to_canonical(), "ip={}", ip);
        }
    }

    #[test]
    fn to_ip() {
        let ip: IPv6Address = IPv6Address::LOCALHOST;
        let result: IPAddress = ip.to_ip();
        let expected: IPAddress = IPAddress::V6(IPv6Address::LOCALHOST);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_socket() {
        let ip: IPv6Address = IPv6Address::LOCALHOST;
        let result: SocketAddressV6 = ip.to_socket(80);
        let expected: SocketAddressV6 = SocketAddressV6::new(IPv6Address::LOCALHOST, 80);
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_host() {
        let ip: IPv6Address = IPv6Address::LOCALHOST;
        let result: Host = ip.to_host();
        let expected: Host = Host::IPAddress(IPAddress::V6(IPv6Address::LOCALHOST));
        assert_eq!(result, expected);
    }

    #[test]
    fn to_host_ref() {
        let ip: IPv6Address = IPv6Address::LOCALHOST;
        let result: HostRef = ip.to_host_ref();
        let expected: HostRef = HostRef::IPAddress(IPAddress::V6(IPv6Address::LOCALHOST));
        assert_eq!(result, expected);
    }

    #[test]
    fn try_from() {
        let ip: IPAddress = IPv6Address::LOCALHOST.to_ip();
        assert_eq!(IPv6Address::try_from(ip), Ok(IPv6Address::LOCALHOST));

        let ip: IPAddress = IPv4Address::LOCALHOST.to_ip();
        assert_eq!(IPv6Address::try_from(ip), Err(NotIPv6Address));
    }
}
