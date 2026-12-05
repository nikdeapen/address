use crate::{
    Authority, AuthorityRef, ConversionError, Domain, EndpointRef, HostForm, HostRef, ParseError,
    parse_port_str,
};
use alloc::string::{String, ToString};

impl Authority {
    //! International Domain Names

    /// Parses an [Authority] from the Unicode `text`.
    ///
    /// # Notes
    /// - An IP address host must be ASCII, & an IPv6 host must be bracketed: `[::1]:80`.
    /// - A domain host is parsed by the rules of [`Domain::parse_unicode`].
    ///     - Unicode digits are not read as an IP address. (`１２７.０.０.１:80` is invalid)
    /// - The port separator & the port must be ASCII.
    ///
    /// # Examples
    /// ```
    /// use address::Authority;
    ///
    /// let authority: Authority = Authority::parse_unicode("Bücher.example:443").unwrap();
    /// assert_eq!(authority.to_string(), "xn--bcher-kva.example:443");
    /// assert_eq!(authority.to_unicode().unwrap(), "bücher.example:443");
    /// ```
    pub fn parse_unicode(text: &str) -> Result<Self, ParseError> {
        let (host, port): (&str, u16) = parse_port_str(text)?;
        match HostForm::classify(host.as_bytes())? {
            HostForm::IP(ip) => Ok(ip.to_host().into_authority(port)),
            HostForm::Domain => {
                let domain: Domain = Domain::parse_unicode(host)
                    .map_err(|_| HostForm::domain_error(host.as_bytes()))?;
                Ok(domain.into_host().into_authority(port))
            }
        }
    }

    /// Converts the authority to its Unicode representation.
    ///
    /// # Notes
    /// - A domain host is converted by the rules of [`Domain::to_unicode`].
    /// - An IP address host is not changed.
    pub fn to_unicode(&self) -> Result<String, ConversionError> {
        self.to_ref().to_unicode()
    }
}

impl<'a> AuthorityRef<'a> {
    //! International Domain Names

    /// Converts the authority to its Unicode representation.
    ///
    /// # Notes
    /// - A domain host is converted by the rules of [`Domain::to_unicode`].
    /// - An IP address host is not changed.
    pub fn to_unicode(self) -> Result<String, ConversionError> {
        match self.host() {
            HostRef::Domain(domain) => EndpointRef::new(domain, self.port()).to_unicode(),
            HostRef::IPAddress(_) => Ok(self.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotUnicode;
    use crate::ParseError::{InvalidAuthority, InvalidHost, InvalidIPv6Address, InvalidPort};
    use crate::{Authority, ConversionError, Domain, IPv4Address, IPv6Address, ParseError};

    fn domain(name: &str, port: u16) -> Authority {
        Domain::try_from(name)
            .unwrap()
            .into_host()
            .into_authority(port)
    }

    #[test]
    fn parse_unicode() {
        let v4: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        let v6: Authority = IPv6Address::LOCALHOST.to_host().into_authority(80);
        let test_cases: &[(&str, Result<Authority, ParseError>)] = &[
            (
                "Bücher.example:443",
                Ok(domain("xn--bcher-kva.example", 443)),
            ),
            (
                "xn--bcher-kva.example:443",
                Ok(domain("xn--bcher-kva.example", 443)),
            ),
            ("LocalHost:80", Ok(domain("localhost", 80))),
            ("127.0.0.1:80", Ok(v4)),
            ("[::1]:80", Ok(v6)),
            ("", Err(InvalidPort)),
            ("bücher.example", Err(InvalidPort)),
            ("bücher.example:４４３", Err(InvalidPort)),
            ("bücher.example：443", Err(InvalidPort)),
            (":80", Err(InvalidHost)),
            ("xn--a.example:80", Err(InvalidHost)),
            ("xn--xn--bcher-k7a:80", Err(InvalidHost)),
            ("１２７.０.０.１:80", Err(InvalidHost)),
            ("::1:80", Err(InvalidAuthority)),
            ("bü:cher.example:80", Err(InvalidAuthority)),
            ("[::1%1]:80", Err(InvalidIPv6Address)),
            ("[bücher.example]:80", Err(InvalidIPv6Address)),
        ];

        for (input, expected) in test_cases {
            let result: Result<Authority, ParseError> = Authority::parse_unicode(input);
            assert_eq!(result, *expected, "input={}", input);
        }
    }

    #[test]
    fn to_unicode() {
        let v4: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        let v6: Authority = IPv6Address::LOCALHOST.to_host().into_authority(80);
        let test_cases: &[(Authority, Result<&str, ConversionError>)] = &[
            (
                domain("xn--bcher-kva.example", 443),
                Ok("bücher.example:443"),
            ),
            (domain("localhost", 80), Ok("localhost:80")),
            (v4, Ok("127.0.0.1:80")),
            (v6, Ok("[::1]:80")),
            (domain("xn--a.example", 80), Err(NotUnicode)),
        ];

        for (authority, expected) in test_cases {
            let expected: Result<String, ConversionError> = (*expected).map(String::from);

            let result: Result<String, ConversionError> = authority.to_unicode();
            assert_eq!(result, expected, "authority={}", authority);

            let result: Result<String, ConversionError> = authority.to_ref().to_unicode();
            assert_eq!(result, expected, "authority={}", authority);
        }
    }
}
