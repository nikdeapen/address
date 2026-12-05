use crate::ParseError::InvalidIPv6Address;
use crate::{IPv6Address, ParseError, impl_parse};
use core::net::Ipv6Addr;
use core::str::FromStr;

impl IPv6Address {
    //! Parse

    /// Parses an [IPv6Address] from the `text`.
    ///
    /// # Notes
    /// - The embedded IPv4 form is accepted. (`::ffff:1.2.3.4`)
    /// - Brackets are not accepted; see [SocketAddressV6](crate::SocketAddressV6).
    /// - A zone is not accepted. (`fe80::1%1` is invalid)
    pub fn parse(text: &[u8]) -> Result<Self, ParseError> {
        const MAX_STR_LEN: usize = "ffff:ffff:ffff:ffff:ffff:ffff:255.255.255.255".len();
        if text.len() > MAX_STR_LEN || !text.is_ascii() {
            return Err(InvalidIPv6Address);
        }
        let text: &str = unsafe { core::str::from_utf8_unchecked(text) };
        Ok(Ipv6Addr::from_str(text)
            .map_err(|_| InvalidIPv6Address)?
            .into())
    }

    /// Parses an [IPv6Address] from the bracketed `text`.
    pub(crate) fn parse_bracketed(text: &[u8]) -> Result<Self, ParseError> {
        let text: &[u8] = text
            .strip_prefix(b"[")
            .and_then(|text| text.strip_suffix(b"]"))
            .ok_or(InvalidIPv6Address)?;
        Self::parse(text)
    }
}

impl_parse!(IPv6Address);

#[cfg(test)]
mod tests {
    use crate::ParseError::InvalidIPv6Address;
    use crate::{IPv6Address, ParseError};
    use std::str::FromStr;

    type TestCase<'a> = (&'a [u8], Result<IPv6Address, ParseError>);
    const MAX_STR_LEN: usize = "ffff:ffff:ffff:ffff:ffff:ffff:255.255.255.255".len();

    #[test]
    fn parse() {
        let over_max: Vec<u8> = vec![b'0'; MAX_STR_LEN + 1];
        let test_cases: &[TestCase] = &[
            (b"", Err(InvalidIPv6Address)),
            (b"::", Ok(IPv6Address::UNSPECIFIED)),
            (b"::1", Ok(IPv6Address::LOCALHOST)),
            (
                b"::ffff:1.2.3.4",
                Ok(IPv6Address::from([0, 0, 0, 0, 0, 0xFFFF, 0x0102, 0x0304])),
            ),
            (
                b"ffff:ffff:ffff:ffff:ffff:ffff:255.255.255.255",
                Ok(IPv6Address::from(u128::MAX)),
            ),
            (b" ::1", Err(InvalidIPv6Address)),
            (b"::1 ", Err(InvalidIPv6Address)),
            (b"127.0.0.1", Err(InvalidIPv6Address)),
            (b"[::1]", Err(InvalidIPv6Address)),
            (b"[fe80::1]", Err(InvalidIPv6Address)),
            (b"[fe80::1%1]", Err(InvalidIPv6Address)),
            (b"fe80::1%1", Err(InvalidIPv6Address)),
            (b"fe80::1%0", Err(InvalidIPv6Address)),
            (b"::\xFF", Err(InvalidIPv6Address)),
            (b"\xFF\xFF", Err(InvalidIPv6Address)),
            (over_max.as_slice(), Err(InvalidIPv6Address)),
        ];

        for (input, expected) in test_cases {
            let result: Result<IPv6Address, ParseError> = IPv6Address::parse(input);
            assert_eq!(result, *expected, "parse input={:?}", input);

            let Ok(text) = std::str::from_utf8(input) else {
                continue;
            };

            let result: Result<IPv6Address, ParseError> = IPv6Address::from_str(text);
            assert_eq!(result, *expected, "from_str input={}", text);

            let result: Result<IPv6Address, ParseError> = IPv6Address::try_from(text);
            assert_eq!(result, *expected, "try_from(&str) input={}", text);
        }
    }

    #[test]
    fn parse_bracketed() {
        let test_cases: &[(&str, Result<IPv6Address, ParseError>)] = &[
            ("[::1]", Ok(IPv6Address::LOCALHOST)),
            ("[::1%1]", Err(InvalidIPv6Address)),
            ("[::1%0]", Err(InvalidIPv6Address)),
            ("[::1%]", Err(InvalidIPv6Address)),
            ("[::1%eth0]", Err(InvalidIPv6Address)),
            ("[]", Err(InvalidIPv6Address)),
            ("[127.0.0.1]", Err(InvalidIPv6Address)),
            ("::1", Err(InvalidIPv6Address)),
            ("[::1", Err(InvalidIPv6Address)),
            ("::1]", Err(InvalidIPv6Address)),
        ];

        for (input, expected) in test_cases {
            let result: Result<IPv6Address, ParseError> =
                IPv6Address::parse_bracketed(input.as_bytes());
            assert_eq!(result, *expected, "input={}", input);
        }
    }

    #[test]
    fn round_trip() {
        let canonical: &[&str] = &[
            "::",
            "::1",
            "1::",
            "1::1",
            "1:0:0:1::",
            "1:2:3:4:5:6:7:8",
            "fe80::1",
            "::ffff:1.2.3.4",
            "2001:db8::8a2e:370:7334",
            "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
        ];

        for input in canonical {
            let value: IPv6Address = input.parse().unwrap();
            assert_eq!(value.to_string(), *input, "input={}", input);
        }
    }
}
