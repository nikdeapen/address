use crate::{ConversionError, Domain, Endpoint, EndpointRef, ParseError, parse_port_str};
use alloc::format;
use alloc::string::String;

impl Endpoint {
    //! International Domain Names

    /// Parses an [Endpoint] from the Unicode `text`.
    ///
    /// # Notes
    /// - The domain is parsed by the rules of [`Domain::parse_unicode`].
    /// - The port separator & the port must be ASCII.
    ///
    /// # Examples
    /// ```
    /// use address::Endpoint;
    ///
    /// let endpoint: Endpoint = Endpoint::parse_unicode("Bücher.example:443").unwrap();
    /// assert_eq!(endpoint.to_string(), "xn--bcher-kva.example:443");
    /// assert_eq!(endpoint.to_unicode().unwrap(), "bücher.example:443");
    /// ```
    pub fn parse_unicode(text: &str) -> Result<Self, ParseError> {
        let (domain, port): (&str, u16) = parse_port_str(text)?;
        let domain: Domain = Domain::parse_unicode(domain)?;
        Ok(domain.into_endpoint(port))
    }

    /// Converts the endpoint to its Unicode representation.
    ///
    /// The domain is converted by the rules of [`Domain::to_unicode`].
    pub fn to_unicode(&self) -> Result<String, ConversionError> {
        self.to_ref().to_unicode()
    }
}

impl<'a> EndpointRef<'a> {
    //! International Domain Names

    /// Converts the endpoint to its Unicode representation.
    ///
    /// The domain is converted by the rules of [`Domain::to_unicode`].
    pub fn to_unicode(self) -> Result<String, ConversionError> {
        let domain: String = self.domain().to_unicode()?;
        Ok(format!("{}:{}", domain, self.port()))
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotUnicode;
    use crate::ParseError::{InvalidDomain, InvalidPort};
    use crate::{ConversionError, Domain, Endpoint, ParseError};

    fn endpoint(name: &str, port: u16) -> Endpoint {
        Domain::try_from(name).unwrap().into_endpoint(port)
    }

    #[test]
    fn parse_unicode() {
        let test_cases: &[(&str, Result<Endpoint, ParseError>)] = &[
            (
                "Bücher.example:443",
                Ok(endpoint("xn--bcher-kva.example", 443)),
            ),
            (
                "xn--bcher-kva.example:443",
                Ok(endpoint("xn--bcher-kva.example", 443)),
            ),
            ("LocalHost:80", Ok(endpoint("localhost", 80))),
            ("My_Service:8080", Ok(endpoint("my_service", 8080))),
            ("", Err(InvalidPort)),
            ("bücher.example", Err(InvalidPort)),
            ("bücher.example:", Err(InvalidPort)),
            ("bücher.example:４４３", Err(InvalidPort)),
            ("bücher.example：443", Err(InvalidPort)),
            ("bücher.example:99999", Err(InvalidPort)),
            (":80", Err(InvalidDomain)),
            ("xn--a.example:80", Err(InvalidDomain)),
            ("xn--xn--bcher-k7a:80", Err(InvalidDomain)),
            ("127.0.0.1:80", Err(InvalidDomain)),
            ("１２７.０.０.１:80", Err(InvalidDomain)),
            ("[::1]:80", Err(InvalidDomain)),
        ];

        for (input, expected) in test_cases {
            let result: Result<Endpoint, ParseError> = Endpoint::parse_unicode(input);
            assert_eq!(result, *expected, "input={}", input);
        }
    }

    #[test]
    fn to_unicode() {
        let test_cases: &[(Endpoint, Result<&str, ConversionError>)] = &[
            (
                endpoint("xn--bcher-kva.example", 443),
                Ok("bücher.example:443"),
            ),
            (endpoint("localhost", 80), Ok("localhost:80")),
            (endpoint("my_service", 0), Ok("my_service:0")),
            (endpoint("xn--a.example", 80), Err(NotUnicode)),
        ];

        for (endpoint, expected) in test_cases {
            let expected: Result<String, ConversionError> = (*expected).map(String::from);

            let result: Result<String, ConversionError> = endpoint.to_unicode();
            assert_eq!(result, expected, "endpoint={}", endpoint);

            let result: Result<String, ConversionError> = endpoint.to_ref().to_unicode();
            assert_eq!(result, expected, "endpoint={}", endpoint);
        }
    }
}
