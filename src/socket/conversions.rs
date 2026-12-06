use crate::ConversionError::{NotSocketAddressV4, NotSocketAddressV6};
#[cfg(feature = "alloc")]
use crate::{Authority, InvalidConversionError};
use crate::{
    AuthorityRef, ConversionError, IPAddress, SocketAddress, SocketAddressV4, SocketAddressV6,
};

impl SocketAddress {
    //! Conversions

    /// Converts the socket address to an IPv4 socket address.
    pub const fn to_v4(self) -> Result<SocketAddressV4, ConversionError> {
        if let IPAddress::V4(ip) = self.ip() {
            Ok(SocketAddressV4::new(ip, self.port()))
        } else {
            Err(NotSocketAddressV4)
        }
    }

    /// Converts the socket address to an IPv6 socket address.
    pub const fn to_v6(self) -> Result<SocketAddressV6, ConversionError> {
        if let IPAddress::V6(ip) = self.ip() {
            Ok(SocketAddressV6::new(ip, self.port()))
        } else {
            Err(NotSocketAddressV6)
        }
    }

    /// Converts the socket address to an authority.
    #[cfg(feature = "alloc")]
    pub const fn to_authority(self) -> Authority {
        Authority::new(self.ip().to_host(), self.port())
    }

    /// Converts the socket address to an authority reference.
    pub const fn to_authority_ref(self) -> AuthorityRef<'static> {
        AuthorityRef::new(self.ip().to_host_ref(), self.port())
    }
}

impl From<SocketAddressV4> for SocketAddress {
    fn from(socket: SocketAddressV4) -> Self {
        socket.to_socket()
    }
}

impl From<SocketAddressV6> for SocketAddress {
    fn from(socket: SocketAddressV6) -> Self {
        socket.to_socket()
    }
}

#[cfg(feature = "alloc")]
impl TryFrom<Authority> for SocketAddress {
    type Error = InvalidConversionError<Authority>;

    fn try_from(authority: Authority) -> Result<Self, Self::Error> {
        authority.into_socket()
    }
}

impl<'a> TryFrom<AuthorityRef<'a>> for SocketAddress {
    type Error = ConversionError;

    fn try_from(authority: AuthorityRef<'a>) -> Result<Self, Self::Error> {
        authority.to_socket()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{NotSocketAddress, NotSocketAddressV4, NotSocketAddressV6};
    #[cfg(feature = "alloc")]
    use crate::{Authority, Domain, Host, InvalidConversionError};
    use crate::{
        AuthorityRef, ConversionError, DomainRef, HostRef, IPAddress, IPv4Address, IPv6Address,
        SocketAddress, SocketAddressV4, SocketAddressV6,
    };

    #[test]
    fn to_v4() {
        let socket: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);
        let result: Result<SocketAddressV4, ConversionError> = socket.to_v4();
        let expected: Result<SocketAddressV4, ConversionError> =
            Ok(SocketAddressV4::new(IPv4Address::LOCALHOST, 80));
        assert_eq!(result, expected);

        let socket: SocketAddress = IPv6Address::LOCALHOST.to_ip().to_socket(80);
        let result: Result<SocketAddressV4, ConversionError> = socket.to_v4();
        let expected: Result<SocketAddressV4, ConversionError> = Err(NotSocketAddressV4);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_v6() {
        let socket: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);
        let result: Result<SocketAddressV6, ConversionError> = socket.to_v6();
        let expected: Result<SocketAddressV6, ConversionError> = Err(NotSocketAddressV6);
        assert_eq!(result, expected);

        let socket: SocketAddress = IPv6Address::LOCALHOST.to_ip().to_socket(80);
        let result: Result<SocketAddressV6, ConversionError> = socket.to_v6();
        let expected: Result<SocketAddressV6, ConversionError> =
            Ok(SocketAddressV6::new(IPv6Address::LOCALHOST, 80));
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_authority() {
        let socket: SocketAddress = SocketAddress::new(IPAddress::V4(IPv4Address::LOCALHOST), 80);
        let result: Authority = socket.to_authority();
        let expected: Authority =
            Authority::new(Host::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST)), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_authority_ref() {
        let socket: SocketAddress = SocketAddress::new(IPAddress::V4(IPv4Address::LOCALHOST), 80);
        let result: AuthorityRef = socket.to_authority_ref();
        let expected: AuthorityRef = AuthorityRef::new(
            HostRef::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST)),
            80,
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let result: SocketAddress = IPv4Address::LOCALHOST.to_socket(80).into();
        let expected: SocketAddress = SocketAddress::new(IPAddress::V4(IPv4Address::LOCALHOST), 80);
        assert_eq!(result, expected);

        let result: SocketAddress = IPv6Address::LOCALHOST.to_socket(80).into();
        let expected: SocketAddress = SocketAddress::new(IPAddress::V6(IPv6Address::LOCALHOST), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn try_from() {
        let expected: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);

        let authority: AuthorityRef = IPv4Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_eq!(SocketAddress::try_from(authority), Ok(expected));

        let authority: AuthorityRef = DomainRef::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_eq!(SocketAddress::try_from(authority), Err(NotSocketAddress));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn try_from_owned() {
        let expected: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);

        let authority: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        assert_eq!(SocketAddress::try_from(authority), Ok(expected));

        let authority: Authority = Domain::localhost().into_host().into_authority(80);
        assert_eq!(
            SocketAddress::try_from(authority.clone()),
            Err(InvalidConversionError::new(authority, NotSocketAddress))
        );
    }
}
