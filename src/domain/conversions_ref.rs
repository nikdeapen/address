use crate::{ConversionError, DomainRef, EndpointRef, HostRef};
#[cfg(feature = "alloc")]
use crate::{Domain, Endpoint, Host};

impl<'a> DomainRef<'a> {
    //! Conversions

    /// Converts the domain reference to a domain.
    #[cfg(feature = "alloc")]
    pub fn to_domain(self) -> Domain {
        unsafe { Domain::new_unchecked(self.name()) }
    }

    /// Converts the domain reference to an endpoint with the `port`.
    #[cfg(feature = "alloc")]
    pub fn to_endpoint(self, port: u16) -> Endpoint {
        Endpoint::new(self.to_domain(), port)
    }

    /// Converts the domain reference to an endpoint reference with the `port`.
    pub const fn to_endpoint_ref(self, port: u16) -> EndpointRef<'a> {
        EndpointRef::new(self, port)
    }

    /// Converts the domain reference to a host.
    #[cfg(feature = "alloc")]
    pub fn to_host(self) -> Host {
        Host::Domain(self.to_domain())
    }

    /// Converts the domain reference to a host reference.
    pub const fn to_host_ref(self) -> HostRef<'a> {
        HostRef::Domain(self)
    }
}

#[cfg(feature = "alloc")]
impl<'a> From<&'a Domain> for DomainRef<'a> {
    fn from(domain: &'a Domain) -> Self {
        domain.to_ref()
    }
}

impl<'a> TryFrom<HostRef<'a>> for DomainRef<'a> {
    type Error = ConversionError;

    fn try_from(host: HostRef<'a>) -> Result<Self, Self::Error> {
        host.to_domain_ref()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotDomain;
    #[cfg(feature = "alloc")]
    use crate::{Domain, Endpoint, Host};
    use crate::{DomainRef, EndpointRef, HostRef, IPv4Address};

    #[cfg(feature = "alloc")]
    #[test]
    fn to_domain() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        let result: Domain = domain.to_domain();
        let expected: &str = "localhost";
        assert_eq!(result.name(), expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_endpoint() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        let result: Endpoint = domain.to_endpoint(80);
        let expected: Endpoint = Endpoint::new(Domain::localhost(), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn to_endpoint_ref() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        let result: EndpointRef = domain.to_endpoint_ref(80);
        let expected: EndpointRef = EndpointRef::new(DomainRef::LOCALHOST, 80);
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn to_host() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        let result: Host = domain.to_host();
        let expected: Host = Host::Domain(Domain::localhost());
        assert_eq!(result, expected);
    }

    #[test]
    fn to_host_ref() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        let result: HostRef = domain.to_host_ref();
        let expected: HostRef = HostRef::Domain(DomainRef::LOCALHOST);
        assert_eq!(result, expected);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn from_owned() {
        let owned: Domain = Domain::localhost();
        let result: DomainRef = (&owned).into();
        let expected: DomainRef = DomainRef::LOCALHOST;
        assert_eq!(result, expected);
    }

    #[test]
    fn try_from() {
        let host: HostRef = DomainRef::LOCALHOST.to_host_ref();
        assert_eq!(DomainRef::try_from(host), Ok(DomainRef::LOCALHOST));

        let host: HostRef = IPv4Address::LOCALHOST.to_host_ref();
        assert_eq!(DomainRef::try_from(host), Err(NotDomain));
    }
}
