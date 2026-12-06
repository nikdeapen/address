use crate::Error::{NotEndpoint, NotSocketAddress};
#[cfg(feature = "alloc")]
use crate::{Authority, Endpoint};
use crate::{
    AuthorityRef, EndpointRef, Error, HostRef, SocketAddress, SocketAddressV4, SocketAddressV6,
};

impl<'a> AuthorityRef<'a> {
    //! Conversions

    /// Converts the authority reference to an authority.
    #[cfg(feature = "alloc")]
    pub fn to_authority(self) -> Authority {
        Authority::new(self.host().to_host(), self.port())
    }

    /// Converts the authority reference to an endpoint.
    #[cfg(feature = "alloc")]
    pub fn to_endpoint(self) -> Result<Endpoint, Error> {
        if let HostRef::Domain(domain) = self.host() {
            Ok(Endpoint::new(domain.to_domain(), self.port()))
        } else {
            Err(NotEndpoint)
        }
    }

    /// Converts the authority reference to an endpoint reference.
    pub const fn to_endpoint_ref(self) -> Result<EndpointRef<'a>, Error> {
        if let HostRef::Domain(domain) = self.host() {
            Ok(EndpointRef::new(domain, self.port()))
        } else {
            Err(NotEndpoint)
        }
    }

    /// Converts the authority reference to a socket address.
    pub const fn to_socket(self) -> Result<SocketAddress, Error> {
        if let HostRef::IPAddress(ip) = self.host() {
            Ok(SocketAddress::new(ip, self.port()))
        } else {
            Err(NotSocketAddress)
        }
    }
}

#[cfg(feature = "alloc")]
impl<'a> From<&'a Authority> for AuthorityRef<'a> {
    fn from(authority: &'a Authority) -> Self {
        authority.to_ref()
    }
}

impl<'a> From<EndpointRef<'a>> for AuthorityRef<'a> {
    fn from(endpoint: EndpointRef<'a>) -> Self {
        endpoint.to_authority_ref()
    }
}

impl From<SocketAddress> for AuthorityRef<'_> {
    fn from(socket: SocketAddress) -> Self {
        socket.to_authority_ref()
    }
}

impl From<SocketAddressV4> for AuthorityRef<'_> {
    fn from(socket: SocketAddressV4) -> Self {
        socket.to_authority_ref()
    }
}

impl From<SocketAddressV6> for AuthorityRef<'_> {
    fn from(socket: SocketAddressV6) -> Self {
        socket.to_authority_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::Error::{NotEndpoint, NotSocketAddress};
    #[cfg(feature = "alloc")]
    use crate::{Authority, Domain, Endpoint, Host};
    use crate::{
        AuthorityRef, DomainRef, EndpointRef, Error, HostRef, IPv4Address, IPv6Address,
        SocketAddress, SocketAddressV4, SocketAddressV6,
    };

    #[cfg(feature = "alloc")]
    #[test]
    fn to_authority() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        let result: Authority = authority.to_authority();
        let expected: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_endpoint() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        let result: Result<Endpoint, Error> = authority.to_endpoint();
        let expected: Result<Endpoint, Error> = Ok(Endpoint::new(Domain::localhost(), 80));
        assert_eq!(result, expected);

        let authority: AuthorityRef = AuthorityRef::new(IPv4Address::LOCALHOST.to_host_ref(), 80);
        let result: Result<Endpoint, Error> = authority.to_endpoint();
        let expected: Result<Endpoint, Error> = Err(NotEndpoint);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_endpoint_ref() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        let result: Result<EndpointRef, Error> = authority.to_endpoint_ref();
        let expected: Result<EndpointRef, Error> = Ok(EndpointRef::new(DomainRef::LOCALHOST, 80));
        assert_eq!(result, expected);

        let authority: AuthorityRef = AuthorityRef::new(IPv4Address::LOCALHOST.to_host_ref(), 80);
        let result: Result<EndpointRef, Error> = authority.to_endpoint_ref();
        let expected: Result<EndpointRef, Error> = Err(NotEndpoint);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_socket() {
        let authority: AuthorityRef = AuthorityRef::new(IPv4Address::LOCALHOST.to_host_ref(), 80);
        let result: Result<SocketAddress, Error> = authority.to_socket();
        let expected: Result<SocketAddress, Error> =
            Ok(IPv4Address::LOCALHOST.to_ip().to_socket(80));
        assert_eq!(result, expected);

        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        let result: Result<SocketAddress, Error> = authority.to_socket();
        let expected: Result<SocketAddress, Error> = Err(NotSocketAddress);
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let expected: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);

        let result: AuthorityRef = EndpointRef::new(DomainRef::LOCALHOST, 80).into();
        assert_eq!(result, expected);

        let expected: AuthorityRef = AuthorityRef::new(IPv4Address::LOCALHOST.to_host_ref(), 80);

        let socket: SocketAddress = IPv4Address::LOCALHOST.to_ip().to_socket(80);
        let result: AuthorityRef = socket.into();
        assert_eq!(result, expected);

        let socket: SocketAddressV4 = IPv4Address::LOCALHOST.to_socket(80);
        let result: AuthorityRef = socket.into();
        assert_eq!(result, expected);

        let expected: AuthorityRef = AuthorityRef::new(IPv6Address::LOCALHOST.to_host_ref(), 80);

        let socket: SocketAddressV6 = IPv6Address::LOCALHOST.to_socket(80);
        let result: AuthorityRef = socket.into();
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn from_owned() {
        let owned: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        let result: AuthorityRef = (&owned).into();
        let expected: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        assert_eq!(result, expected);
    }
}
