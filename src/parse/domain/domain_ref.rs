use crate::ParseError::InvalidDomain;
use crate::{DomainRef, ParseError, impl_parse_ref};

impl<'a> DomainRef<'a> {
    //! Parse

    /// Parses a [DomainRef] from the `text`.
    ///
    /// # Notes
    /// - Dot-separated ASCII labels. (see [`Self::is_valid_name`])
    /// - The name must already be lowercase; use [Domain](crate::Domain) for normalization.
    pub fn parse(text: &'a [u8]) -> Result<Self, ParseError> {
        if Self::is_valid_name(text) {
            let name: &str = unsafe { core::str::from_utf8_unchecked(text) };
            Ok(unsafe { Self::new_unchecked(name) })
        } else {
            Err(InvalidDomain)
        }
    }
}

impl_parse_ref!(DomainRef);

#[cfg(test)]
mod tests {
    use crate::ParseError::InvalidDomain;
    use crate::{DomainRef, ParseError};

    type TestCase<'a> = (&'a [u8], Result<DomainRef<'a>, ParseError>);

    fn domain(name: &'static str) -> DomainRef<'static> {
        DomainRef::try_from(name).unwrap()
    }

    #[test]
    fn parse() {
        let test_cases: &[TestCase] = &[
            (b"", Err(InvalidDomain)),
            (b"localhost", Ok(DomainRef::LOCALHOST)),
            (b"example.com", Ok(DomainRef::EXAMPLE)),
            (b"LocalHost", Err(InvalidDomain)),
            (b"www.example.com", Ok(domain("www.example.com"))),
            (b"a-b.c--d.example", Ok(domain("a-b.c--d.example"))),
            (b"123.example", Ok(domain("123.example"))),
            (b"local_host", Ok(domain("local_host"))),
            (
                b"_sip._tcp.example.com",
                Ok(domain("_sip._tcp.example.com")),
            ),
            (b"Local_Host", Err(InvalidDomain)),
            (b"local!host", Err(InvalidDomain)),
            (b"127.0.0.1", Err(InvalidDomain)),
            (b"\xFF", Err(InvalidDomain)),
            ("ü".as_bytes(), Err(InvalidDomain)),
        ];

        for (input, expected) in test_cases {
            let result: Result<DomainRef, ParseError> = DomainRef::parse(input);
            assert_eq!(result, *expected, "parse input={:?}", input);

            let Ok(text) = std::str::from_utf8(input) else {
                continue;
            };

            let result: Result<DomainRef, ParseError> = DomainRef::try_from(text);
            assert_eq!(result, *expected, "try_from(&str) input={}", text);
        }
    }

    #[test]
    fn round_trip() {
        let canonical: &[&str] = &[
            "localhost",
            "example.com",
            "a-b.c--d.example",
            "xn--bcher-kva.example",
            "123.example",
            "a.b.c",
            "x",
        ];

        for input in canonical {
            let value: DomainRef = DomainRef::try_from(*input).unwrap();
            assert_eq!(value.to_string(), *input, "input={}", input);
        }
    }
}
