use crate::ConversionError::{NotEndpoint, NotSocketAddress};
use crate::{
    Authority, AuthorityRef, Endpoint, EndpointRef, Host, InvalidConversionError, SocketAddress,
    SocketAddressV4, SocketAddressV6,
};

impl Authority {
    //! Conversions

    /// Converts the authority to an authority reference.
    pub const fn to_ref(&self) -> AuthorityRef<'_> {
        AuthorityRef::new(self.host(), self.port())
    }

    /// Converts the authority to an endpoint.
    pub fn into_endpoint(self) -> Result<Endpoint, InvalidConversionError<Self>> {
        let (host, port): (Host, u16) = self.into();
        match host.into_domain() {
            Ok(domain) => Ok(Endpoint::new(domain, port)),
            Err(error) => {
                let authority: Self = Self::new(error.into_value(), port);
                Err(InvalidConversionError::new(authority, NotEndpoint))
            }
        }
    }

    /// Converts the authority to a socket address.
    pub fn into_socket(self) -> Result<SocketAddress, InvalidConversionError<Self>> {
        let (host, port): (Host, u16) = self.into();
        match host.into_ip() {
            Ok(ip) => Ok(SocketAddress::new(ip, port)),
            Err(error) => {
                let authority: Self = Self::new(error.into_value(), port);
                Err(InvalidConversionError::new(authority, NotSocketAddress))
            }
        }
    }
}

impl<'a> From<AuthorityRef<'a>> for Authority {
    fn from(authority: AuthorityRef<'a>) -> Self {
        authority.to_authority()
    }
}

impl From<Endpoint> for Authority {
    fn from(endpoint: Endpoint) -> Self {
        endpoint.into_authority()
    }
}

impl<'a> From<EndpointRef<'a>> for Authority {
    fn from(endpoint: EndpointRef<'a>) -> Self {
        endpoint.to_authority()
    }
}

impl From<SocketAddress> for Authority {
    fn from(socket: SocketAddress) -> Self {
        socket.to_authority()
    }
}

impl From<SocketAddressV4> for Authority {
    fn from(socket: SocketAddressV4) -> Self {
        socket.to_authority()
    }
}

impl From<SocketAddressV6> for Authority {
    fn from(socket: SocketAddressV6) -> Self {
        socket.to_authority()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{NotEndpoint, NotSocketAddress};
    use crate::{
        Authority, AuthorityRef, Domain, DomainRef, Endpoint, EndpointRef, Host, HostRef,
        IPv4Address, IPv6Address, InvalidConversionError, SocketAddress, SocketAddressV4,
        SocketAddressV6,
    };

    #[test]
    fn to_ref() {
        let authority: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        let result: AuthorityRef = authority.to_ref();
        let expected: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn into_endpoint() {
        let authority: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        let result: Result<Endpoint, InvalidConversionError<Authority>> = authority.into_endpoint();
        let expected: Result<Endpoint, InvalidConversionError<Authority>> =
            Ok(Endpoint::new(Domain::localhost(), 80));
        assert_eq!(result, expected);

        let authority: Authority = Authority::new(IPv4Address::LOCALHOST.to_host(), 80);
        let result: Result<Endpoint, InvalidConversionError<Authority>> = authority.into_endpoint();
        let expected: Result<Endpoint, InvalidConversionError<Authority>> =
            Err(InvalidConversionError::new(
                Authority::new(IPv4Address::LOCALHOST.to_host(), 80),
                NotEndpoint,
            ));
        assert_eq!(result, expected);
    }

    #[test]
    fn into_socket() {
        let authority: Authority = Authority::new(IPv4Address::LOCALHOST.to_host(), 80);
        let result: Result<SocketAddress, InvalidConversionError<Authority>> =
            authority.into_socket();
        let expected: Result<SocketAddress, InvalidConversionError<Authority>> =
            Ok(IPv4Address::LOCALHOST.to_ip().to_socket(80));
        assert_eq!(result, expected);

        let authority: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        let result: Result<SocketAddress, InvalidConversionError<Authority>> =
            authority.into_socket();
        let expected: Result<SocketAddress, InvalidConversionError<Authority>> =
            Err(InvalidConversionError::new(
                Authority::new(Host::Domain(Domain::localhost()), 80),
                NotSocketAddress,
            ));
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let expected: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);

        let result: Authority = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80).into();
        assert_eq!(result, expected);

        let result: Authority = Endpoint::new(Domain::localhost(), 80).into();
        assert_eq!(result, expected);

        let result: Authority = EndpointRef::new(DomainRef::LOCALHOST, 80).into();
        assert_eq!(result, expected);

        let expected: Authority = Authority::new(IPv4Address::LOCALHOST.to_host(), 80);

        let socket: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);
        let result: Authority = socket.into();
        assert_eq!(result, expected);

        let socket: SocketAddressV4 = IPv4Address::LOCALHOST.to_socket(80);
        let result: Authority = socket.into();
        assert_eq!(result, expected);

        let expected: Authority = Authority::new(IPv6Address::LOCALHOST.to_host(), 80);

        let socket: SocketAddressV6 = IPv6Address::LOCALHOST.to_socket(80);
        let result: Authority = socket.into();
        assert_eq!(result, expected);
    }
}
