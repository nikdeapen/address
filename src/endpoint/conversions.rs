use crate::{
    Authority, AuthorityRef, ConversionError, Domain, Endpoint, EndpointRef, InvalidConversionError,
};

impl Endpoint {
    //! Conversions

    /// Converts the endpoint to an endpoint reference.
    pub const fn to_ref(&self) -> EndpointRef<'_> {
        EndpointRef::new(self.domain(), self.port())
    }

    /// Converts the endpoint to an authority.
    pub fn into_authority(self) -> Authority {
        let (domain, port): (Domain, u16) = self.into();
        Authority::new(domain.into_host(), port)
    }
}

impl<'a> From<EndpointRef<'a>> for Endpoint {
    fn from(endpoint: EndpointRef<'a>) -> Self {
        endpoint.to_endpoint()
    }
}

impl TryFrom<Authority> for Endpoint {
    type Error = InvalidConversionError<Authority>;

    fn try_from(authority: Authority) -> Result<Self, Self::Error> {
        authority.into_endpoint()
    }
}

impl<'a> TryFrom<AuthorityRef<'a>> for Endpoint {
    type Error = ConversionError;

    fn try_from(authority: AuthorityRef<'a>) -> Result<Self, Self::Error> {
        authority.to_endpoint()
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotEndpoint;
    use crate::{
        Authority, AuthorityRef, Domain, DomainRef, Endpoint, EndpointRef, IPv4Address,
        InvalidConversionError,
    };

    #[test]
    fn to_ref() {
        let endpoint: Endpoint = Endpoint::new(Domain::localhost(), 80);
        let result: EndpointRef = endpoint.to_ref();
        let expected: EndpointRef = EndpointRef::new(DomainRef::LOCALHOST, 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn into_authority() {
        let endpoint: Endpoint = Endpoint::new(Domain::localhost(), 80);
        let result: Authority = endpoint.into_authority();
        let expected: Authority = Authority::new(Domain::localhost().into_host(), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn from() {
        let result: Endpoint = EndpointRef::new(DomainRef::LOCALHOST, 80).into();
        let expected: Endpoint = Endpoint::new(Domain::localhost(), 80);
        assert_eq!(result, expected);
    }

    #[test]
    fn try_from() {
        let expected: Endpoint = Endpoint::new(Domain::localhost(), 80);

        let authority: Authority = Domain::localhost().into_host().into_authority(80);
        assert_eq!(Endpoint::try_from(authority), Ok(expected.clone()));

        let authority: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        assert_eq!(
            Endpoint::try_from(authority.clone()),
            Err(InvalidConversionError::new(authority, NotEndpoint))
        );

        let authority: AuthorityRef = DomainRef::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_eq!(Endpoint::try_from(authority), Ok(expected));

        let authority: AuthorityRef = IPv4Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_eq!(Endpoint::try_from(authority), Err(NotEndpoint));
    }
}
