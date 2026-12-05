use crate::ParseError::InvalidHost;
use crate::{ConversionError, Domain, Host, HostRef, IPAddress, ParseError};
use alloc::string::{String, ToString};

impl Host {
    //! International Domain Names

    /// Parses a [Host] from the Unicode `text`.
    ///
    /// # Notes
    /// - IP addresses must be ASCII & unbracketed: `::1`, not `[::1]`.
    /// - A domain is parsed by the rules of [`Domain::parse_unicode`].
    ///     - Unicode digits are not read as an IP address. (`１２７.０.０.１` is invalid)
    ///
    /// # Examples
    /// ```
    /// use address::Host;
    ///
    /// let host: Host = Host::parse_unicode("Bücher.example").unwrap();
    /// assert_eq!(host.to_string(), "xn--bcher-kva.example");
    /// assert_eq!(host.to_unicode().unwrap(), "bücher.example");
    /// ```
    pub fn parse_unicode(text: &str) -> Result<Self, ParseError> {
        if let Ok(ip) = IPAddress::parse(text.as_bytes()) {
            Ok(ip.to_host())
        } else if let Ok(domain) = Domain::parse_unicode(text) {
            Ok(domain.into_host())
        } else {
            Err(InvalidHost)
        }
    }

    /// Converts the host to its Unicode representation.
    ///
    /// # Notes
    /// - A domain is converted by the rules of [`Domain::to_unicode`].
    /// - An IP address is not changed.
    pub fn to_unicode(&self) -> Result<String, ConversionError> {
        self.to_ref().to_unicode()
    }
}

impl<'a> HostRef<'a> {
    //! International Domain Names

    /// Converts the host to its Unicode representation.
    ///
    /// # Notes
    /// - A domain is converted by the rules of [`Domain::to_unicode`].
    /// - An IP address is not changed.
    pub fn to_unicode(self) -> Result<String, ConversionError> {
        match self {
            Self::Domain(domain) => domain.to_unicode(),
            Self::IPAddress(ip) => Ok(ip.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotUnicode;
    use crate::ParseError::InvalidHost;
    use crate::{ConversionError, Domain, Host, IPv4Address, IPv6Address, ParseError};

    fn domain(name: &str) -> Host {
        Domain::try_from(name).unwrap().into_host()
    }

    #[test]
    fn parse_unicode() {
        let test_cases: &[(&str, Result<Host, ParseError>)] = &[
            ("Bücher.example", Ok(domain("xn--bcher-kva.example"))),
            ("xn--bcher-kva.example", Ok(domain("xn--bcher-kva.example"))),
            ("LocalHost", Ok(domain("localhost"))),
            ("127.0.0.1", Ok(IPv4Address::LOCALHOST.to_host())),
            ("::1", Ok(IPv6Address::LOCALHOST.to_host())),
            ("", Err(InvalidHost)),
            ("[::1]", Err(InvalidHost)),
            ("fe80::1%1", Err(InvalidHost)),
            ("bücher.example:443", Err(InvalidHost)),
            ("xn--a.example", Err(InvalidHost)),
            ("xn--xn--bcher-k7a", Err(InvalidHost)),
            ("１２７.０.０.１", Err(InvalidHost)),
            ("127.0.0.１", Err(InvalidHost)),
        ];

        for (input, expected) in test_cases {
            let result: Result<Host, ParseError> = Host::parse_unicode(input);
            assert_eq!(result, *expected, "input={}", input);
        }
    }

    #[test]
    fn to_unicode() {
        let test_cases: &[(Host, Result<&str, ConversionError>)] = &[
            (domain("xn--bcher-kva.example"), Ok("bücher.example")),
            (domain("localhost"), Ok("localhost")),
            (IPv4Address::LOCALHOST.to_host(), Ok("127.0.0.1")),
            (IPv6Address::LOCALHOST.to_host(), Ok("::1")),
            (domain("xn--a.example"), Err(NotUnicode)),
        ];

        for (host, expected) in test_cases {
            let expected: Result<String, ConversionError> = (*expected).map(String::from);

            let result: Result<String, ConversionError> = host.to_unicode();
            assert_eq!(result, expected, "host={}", host);

            let result: Result<String, ConversionError> = host.to_ref().to_unicode();
            assert_eq!(result, expected, "host={}", host);
        }
    }
}
