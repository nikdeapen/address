use crate::ConversionError::NotUnicode;
use crate::ParseError::InvalidDomain;
use crate::{ConversionError, Domain, DomainRef, ParseError};
use alloc::string::String;

impl Domain {
    //! International Domain Names

    /// Parses a [Domain] from the Unicode `text`.
    ///
    /// # Notes
    /// - Unicode labels become A-labels: `Bücher.example` parses as `xn--bcher-kva.example`.
    /// - The name is normalized to lowercase.
    /// - An `xn--` label must be valid punycode. (`xn--a.example` is invalid)
    ///     - [`Self::parse`] accepts such a name, since it does not decode the label.
    /// - An `xn--` label must not decode to another `xn--` label. (`xn--xn--bcher-k7a` is invalid)
    ///     - See [UTS 46](https://www.unicode.org/reports/tr46/#Validity_Criteria) for the rule.
    ///
    /// # Examples
    /// ```
    /// use address::Domain;
    ///
    /// let domain: Domain = Domain::parse_unicode("Bücher.example").unwrap();
    /// assert_eq!(domain.name(), "xn--bcher-kva.example");
    /// assert_eq!(domain.to_unicode().unwrap(), "bücher.example");
    /// ```
    pub fn parse_unicode(text: &str) -> Result<Self, ParseError> {
        let name: String = idna::domain_to_ascii(text).map_err(|_| InvalidDomain)?;
        let domain: Self = Self::try_from(name)?;
        if domain.to_ref().is_double_encoded() {
            Err(InvalidDomain)
        } else {
            Ok(domain)
        }
    }

    /// Converts the domain name to its Unicode representation.
    ///
    /// # Notes
    /// - An `xn--` label with invalid punycode is an error. (`xn--a.example`)
    ///     - [`Self::parse`] accepts such a name, since it does not decode the label.
    /// - An `xn--` label that decodes to another `xn--` label is an error. (`xn--xn--bcher-k7a`)
    pub fn to_unicode(&self) -> Result<String, ConversionError> {
        self.to_ref().to_unicode()
    }
}

impl<'a> DomainRef<'a> {
    //! International Domain Names

    /// Checks if an `xn--` label decodes to another `xn--` label.
    ///
    /// # Notes
    /// - UTS 46 says that a decoded label must not begin with `xn--`, but `idna` accepts it.
    /// - Punycode keeps the ASCII of a label in front, so only an `xn--xn--` label is decoded.
    fn is_double_encoded(self) -> bool {
        self.labels()
            .filter_map(|label| label.strip_prefix("xn--"))
            .filter(|encoded| encoded.starts_with("xn--"))
            .filter_map(idna::punycode::decode_to_string)
            .any(|decoded| decoded.starts_with("xn--"))
    }

    /// Converts the domain name to its Unicode representation.
    ///
    /// # Notes
    /// - An `xn--` label with invalid punycode is an error. (`xn--a.example`)
    ///     - [`Self::parse`] accepts such a name, since it does not decode the label.
    /// - An `xn--` label that decodes to another `xn--` label is an error. (`xn--xn--bcher-k7a`)
    pub fn to_unicode(self) -> Result<String, ConversionError> {
        let (name, result) = idna::domain_to_unicode(self.name());
        if result.is_err() || self.is_double_encoded() {
            Err(NotUnicode)
        } else {
            Ok(name)
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotUnicode;
    use crate::ParseError::InvalidDomain;
    use crate::{ConversionError, Domain, DomainRef, ParseError};

    #[test]
    fn parse_unicode() {
        let long_label: String = format!("{}.example", "ü".repeat(60));
        let test_cases: &[(&str, Result<Domain, ParseError>)] = &[
            (
                "Bücher.example",
                Ok(Domain::try_from("xn--bcher-kva.example").unwrap()),
            ),
            (
                "xn--bcher-kva.example",
                Ok(Domain::try_from("xn--bcher-kva.example").unwrap()),
            ),
            (
                "ôxn--a.example",
                Ok(Domain::try_from("xn--xn--a-5ta.example").unwrap()),
            ),
            (
                "xn--xn--a-5ta.example",
                Ok(Domain::try_from("xn--xn--a-5ta.example").unwrap()),
            ),
            ("localhost", Ok(Domain::localhost())),
            ("EXAMPLE.com", Ok(Domain::example())),
            ("My_Service", Ok(Domain::try_from("my_service").unwrap())),
            ("", Err(InvalidDomain)),
            ("example.com.", Err(InvalidDomain)),
            ("a..example", Err(InvalidDomain)),
            ("xn--a.example", Err(InvalidDomain)),
            ("xn--xn--bcher-k7a", Err(InvalidDomain)),
            ("XN--XN--BCHER-K7A", Err(InvalidDomain)),
            ("www.xn--xn--bcher-k7a.example", Err(InvalidDomain)),
            ("xn--xn---yqa.example", Err(InvalidDomain)),
            ("１２７.０.０.１", Err(InvalidDomain)),
            ("１２７.０.０.０ｘ１", Err(InvalidDomain)),
            (long_label.as_str(), Err(InvalidDomain)),
        ];

        for (input, expected) in test_cases {
            let result: Result<Domain, ParseError> = Domain::parse_unicode(input);
            assert_eq!(result, *expected, "input={}", input);
        }
    }

    #[test]
    fn to_unicode() {
        let test_cases: &[(Domain, Result<&str, ConversionError>)] = &[
            (
                Domain::try_from("xn--bcher-kva.example").unwrap(),
                Ok("bücher.example"),
            ),
            (
                Domain::try_from("xn--xn--a-5ta.example").unwrap(),
                Ok("ôxn--a.example"),
            ),
            (Domain::example(), Ok("example.com")),
            (Domain::try_from("my_service").unwrap(), Ok("my_service")),
            (Domain::try_from("xn--a.example").unwrap(), Err(NotUnicode)),
            (
                Domain::try_from("xn--xn--bcher-k7a").unwrap(),
                Err(NotUnicode),
            ),
            (
                Domain::try_from("www.xn--xn--bcher-k7a.example").unwrap(),
                Err(NotUnicode),
            ),
            (
                Domain::try_from("xn--xn---yqa.example").unwrap(),
                Err(NotUnicode),
            ),
        ];

        for (domain, expected) in test_cases {
            let result: Result<String, ConversionError> = domain.to_unicode();
            assert_eq!(result, (*expected).map(String::from), "domain={}", domain);
        }
    }

    #[test]
    fn ref_to_unicode() {
        let domain: DomainRef = DomainRef::try_from("xn--bcher-kva.example").unwrap();
        assert_eq!(domain.to_unicode(), Ok("bücher.example".to_string()));

        let domain: DomainRef = DomainRef::try_from("xn--a.example").unwrap();
        assert_eq!(domain.to_unicode(), Err(NotUnicode));

        let domain: DomainRef = DomainRef::try_from("xn--xn--bcher-k7a").unwrap();
        assert_eq!(domain.to_unicode(), Err(NotUnicode));
    }
}
