use crate::ConversionError::{NotIPv4Address, NotIPv6Address};
use crate::{ConversionError, HostRef, IPAddress, IPv4Address, IPv6Address, SocketAddress};
#[cfg(feature = "alloc")]
use crate::{Host, InvalidConversionError};

impl IPAddress {
    //! Conversions

    /// Converts the address to an IPv4 address.
    pub const fn to_v4(self) -> Result<IPv4Address, ConversionError> {
        if let Self::V4(ip) = self {
            Ok(ip)
        } else {
            Err(NotIPv4Address)
        }
    }

    /// Converts the address to an IPv6 address.
    pub const fn to_v6(self) -> Result<IPv6Address, ConversionError> {
        if let Self::V6(ip) = self {
            Ok(ip)
        } else {
            Err(NotIPv6Address)
        }
    }

    /// Converts an IPv4-mapped `(::ffff:a.b.c.d)` IPv6 address to its IPv4 address.
    ///
    /// Any other address is returned unchanged.
    ///
    /// # Examples
    /// ```
    /// use address::IPAddress;
    ///
    /// let ip: IPAddress = "::ffff:127.0.0.1".parse().unwrap();
    /// assert!(!ip.is_loopback());
    /// assert!(ip.to_canonical().is_loopback());
    /// ```
    pub const fn to_canonical(self) -> Self {
        match self {
            Self::V4(_) => self,
            Self::V6(ip) => ip.to_canonical(),
        }
    }

    /// Converts the address to a socket address with the `port`.
    pub const fn to_socket(self, port: u16) -> SocketAddress {
        SocketAddress::new(self, port)
    }

    /// Converts the address to a host.
    #[cfg(feature = "alloc")]
    pub const fn to_host(self) -> Host {
        Host::IPAddress(self)
    }

    /// Converts the address to a host reference.
    pub const fn to_host_ref(self) -> HostRef<'static> {
        HostRef::IPAddress(self)
    }
}

impl From<IPv4Address> for IPAddress {
    fn from(ip: IPv4Address) -> Self {
        ip.to_ip()
    }
}

impl From<IPv6Address> for IPAddress {
    fn from(ip: IPv6Address) -> Self {
        ip.to_ip()
    }
}

#[cfg(feature = "alloc")]
impl TryFrom<Host> for IPAddress {
    type Error = InvalidConversionError<Host>;

    fn try_from(host: Host) -> Result<Self, Self::Error> {
        host.into_ip()
    }
}

impl<'a> TryFrom<HostRef<'a>> for IPAddress {
    type Error = ConversionError;

    fn try_from(host: HostRef<'a>) -> Result<Self, Self::Error> {
        host.to_ip()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{NotIPAddress, NotIPv4Address, NotIPv6Address};
    use crate::{
        ConversionError, DomainRef, HostRef, IPAddress, IPv4Address, IPv6Address, SocketAddress,
    };
    #[cfg(feature = "alloc")]
    use crate::{Domain, Host, InvalidConversionError};

    #[test]
    fn to_v4() {
        let ip: IPAddress = IPv4Address::LOCALHOST.to_ip();
        let result: Result<IPv4Address, ConversionError> = ip.to_v4();
        let expected: Result<IPv4Address, ConversionError> = Ok(IPv4Address::LOCALHOST);
        assert_eq!(result, expected);

        let ip: IPAddress = IPv6Address::LOCALHOST.to_ip();
        let result: Result<IPv4Address, ConversionError> = ip.to_v4();
        let expected: Result<IPv4Address, ConversionError> = Err(NotIPv4Address);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_v6() {
        let ip: IPAddress = IPv4Address::LOCALHOST.to_ip();
        let result: Result<IPv6Address, ConversionError> = ip.to_v6();
        let expected: Result<IPv6Address, ConversionError> = Err(NotIPv6Address);
        assert_eq!(result, expected);

        let ip: IPAddress = IPv6Address::LOCALHOST.to_ip();
        let result: Result<IPv6Address, ConversionError> = ip.to_v6();
        let expected: Result<IPv6Address, ConversionError> = Ok(IPv6Address::LOCALHOST);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_canonical() {
        let mapped: IPv6Address = IPv4Address::LOCALHOST.to_v6_mapped();
        let compatible: IPv6Address = IPv4Address::LOCALHOST.to_v6_compatible();
        let test_cases: &[(IPAddress, IPAddress)] = &[
            (
                IPv4Address::LOCALHOST.to_ip(),
                IPv4Address::LOCALHOST.to_ip(),
            ),
            (
                IPv6Address::LOCALHOST.to_ip(),
                IPv6Address::LOCALHOST.to_ip(),
            ),
            (mapped.to_ip(), IPv4Address::LOCALHOST.to_ip()),
            (compatible.to_ip(), compatible.to_ip()),
        ];

        for (ip, expected) in test_cases {
            let result: IPAddress = ip.to_canonical();
            assert_eq!(result, *expected, "ip={}", ip);
            assert_eq!(result.to_std(), ip.to_std().to_canonical(), "ip={}", ip);
        }
    }

    #[test]
    fn to_socket() {
        let ip: IPAddress = IPv4Address::LOCALHOST.to_ip();
        let result: SocketAddress = ip.to_socket(80);
        let expected: SocketAddress = SocketAddress::new(IPAddress::V4(IPv4Address::LOCALHOST), 80);
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_host() {
        let ip: IPAddress = IPAddress::V4(IPv4Address::LOCALHOST);
        let result: Host = ip.to_host();
        let expected: Host = Host::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST));
        assert_eq!(result, expected);
    }

    #[test]
    fn to_host_ref() {
        let ip: IPAddress = IPAddress::V4(IPv4Address::LOCALHOST);
        let result: HostRef = ip.to_host_ref();
        let expected: HostRef = HostRef::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST));
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let result: IPAddress = IPv4Address::LOCALHOST.into();
        let expected: IPAddress = IPAddress::V4(IPv4Address::LOCALHOST);
        assert_eq!(result, expected);

        let result: IPAddress = IPv6Address::LOCALHOST.into();
        let expected: IPAddress = IPAddress::V6(IPv6Address::LOCALHOST);
        assert_eq!(result, expected);
    }

    #[test]
    fn try_from() {
        let host: HostRef = IPv4Address::LOCALHOST.to_host_ref();
        let expected: IPAddress = IPv4Address::LOCALHOST.to_ip();
        assert_eq!(IPAddress::try_from(host), Ok(expected));

        let host: HostRef = DomainRef::LOCALHOST.to_host_ref();
        assert_eq!(IPAddress::try_from(host), Err(NotIPAddress));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn try_from_owned() {
        let host: Host = IPv4Address::LOCALHOST.to_host();
        let expected: IPAddress = IPv4Address::LOCALHOST.to_ip();
        assert_eq!(IPAddress::try_from(host), Ok(expected));

        let host: Host = Domain::localhost().into_host();
        assert_eq!(
            IPAddress::try_from(host.clone()),
            Err(InvalidConversionError::new(host, NotIPAddress))
        );
    }
}
