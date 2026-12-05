use crate::ConversionError::{NotDomain, NotIPAddress};
use crate::{Authority, Domain, DomainRef, Host, HostRef, IPAddress, InvalidConversionError};

impl Host {
    //! Conversions

    /// Converts the host to a host reference.
    pub const fn to_ref(&self) -> HostRef<'_> {
        match self {
            Self::Domain(domain) => HostRef::Domain(domain.to_ref()),
            Self::IPAddress(ip) => HostRef::IPAddress(*ip),
        }
    }

    /// Converts the host to a domain.
    pub fn into_domain(self) -> Result<Domain, InvalidConversionError<Self>> {
        if let Self::Domain(domain) = self {
            Ok(domain)
        } else {
            Err(InvalidConversionError::new(self, NotDomain))
        }
    }

    /// Converts the host to an IP address.
    pub fn into_ip(self) -> Result<IPAddress, InvalidConversionError<Self>> {
        if let Self::IPAddress(ip) = self {
            Ok(ip)
        } else {
            Err(InvalidConversionError::new(self, NotIPAddress))
        }
    }

    /// Converts the host to an authority with the `port`.
    pub const fn into_authority(self, port: u16) -> Authority {
        Authority::new(self, port)
    }
}

impl<'a> From<HostRef<'a>> for Host {
    fn from(host: HostRef<'a>) -> Self {
        host.to_host()
    }
}

impl From<Domain> for Host {
    fn from(domain: Domain) -> Self {
        domain.into_host()
    }
}

impl<'a> From<DomainRef<'a>> for Host {
    fn from(domain: DomainRef<'a>) -> Self {
        domain.to_host()
    }
}

impl<A: Into<IPAddress>> From<A> for Host {
    fn from(ip: A) -> Self {
        ip.into().to_host()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{NotDomain, NotIPAddress};
    use crate::{
        Authority, Domain, DomainRef, Host, HostRef, IPAddress, IPv4Address, InvalidConversionError,
    };

    #[test]
    fn to_ref() {
        let host: Host = Host::Domain(Domain::localhost());
        let result: HostRef = host.to_ref();
        let expected: HostRef = HostRef::Domain(DomainRef::LOCALHOST);
        assert_eq!(result, expected);

        let host: Host = Host::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST));
        let result: HostRef = host.to_ref();
        let expected: HostRef = HostRef::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST));
        assert_eq!(result, expected);
    }

    #[test]
    fn into_domain() {
        let host: Host = Domain::localhost().into_host();
        let result: Result<Domain, InvalidConversionError<Host>> = host.into_domain();
        let expected: Result<Domain, InvalidConversionError<Host>> = Ok(Domain::localhost());
        assert_eq!(result, expected);

        let host: Host = IPv4Address::LOCALHOST.to_host();
        let result: Result<Domain, InvalidConversionError<Host>> = host.into_domain();
        let expected: Result<Domain, InvalidConversionError<Host>> = Err(
            InvalidConversionError::new(IPv4Address::LOCALHOST.to_host(), NotDomain),
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn into_ip() {
        let host: Host = IPv4Address::LOCALHOST.to_host();
        let result: Result<IPAddress, InvalidConversionError<Host>> = host.into_ip();
        let expected: Result<IPAddress, InvalidConversionError<Host>> =
            Ok(IPv4Address::LOCALHOST.to_ip());
        assert_eq!(result, expected);

        let host: Host = Domain::localhost().into_host();
        let result: Result<IPAddress, InvalidConversionError<Host>> = host.into_ip();
        let expected: Result<IPAddress, InvalidConversionError<Host>> = Err(
            InvalidConversionError::new(Domain::localhost().into_host(), NotIPAddress),
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn into_authority() {
        let host: Host = Domain::localhost().into_host();
        let result: Authority = host.into_authority(80);
        let expected: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        assert_eq!(result, expected);

        let host: Host = IPv4Address::LOCALHOST.to_host();
        let result: Authority = host.into_authority(80);
        let expected: Authority =
            Authority::new(Host::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST)), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let expected: Host = Host::Domain(Domain::localhost());

        let result: Host = HostRef::Domain(DomainRef::LOCALHOST).into();
        assert_eq!(result, expected);

        let result: Host = Domain::localhost().into();
        assert_eq!(result, expected);

        let result: Host = DomainRef::LOCALHOST.into();
        assert_eq!(result, expected);

        let expected: Host = Host::IPAddress(IPAddress::V4(IPv4Address::LOCALHOST));
        let result: Host = IPv4Address::LOCALHOST.into();
        assert_eq!(result, expected);
    }
}
