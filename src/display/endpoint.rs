#[cfg(feature = "alloc")]
use crate::Endpoint;
use crate::{DomainRef, EndpointRef};
use core::fmt::{Debug, Display, Formatter, Write};

#[cfg(feature = "alloc")]
impl Debug for Endpoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

#[cfg(feature = "alloc")]
impl Display for Endpoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.to_ref(), f)
    }
}

impl<'a> Debug for EndpointRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<'a> Display for EndpointRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        const MAX_LEN: usize = DomainRef::MAX_NAME_LEN + 1 + "65535".len();
        if f.width().is_none() && f.precision().is_none() {
            write!(f, "{}:{}", self.domain(), self.port())
        } else {
            let mut bytes: [u8; MAX_LEN] = [0; MAX_LEN];
            let mut cursor: Cursor = Cursor {
                bytes: &mut bytes,
                len: 0,
            };
            write!(cursor, "{}:{}", self.domain(), self.port())?;
            let len: usize = cursor.len;
            f.pad(unsafe { core::str::from_utf8_unchecked(&bytes[..len]) })
        }
    }
}

/// A [Write] target that fills a byte slice.
struct Cursor<'a> {
    bytes: &'a mut [u8],
    len: usize,
}

impl<'a> Write for Cursor<'a> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end: usize = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Cursor;
    #[cfg(feature = "alloc")]
    use crate::{Domain, Endpoint};
    use crate::{DomainRef, EndpointRef};
    use core::fmt::{Debug, Display, Write};

    /// Asserts the `Display` output of the `endpoint`, which must be `example.com:443`.
    fn assert_display<T: Display>(endpoint: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("{}", format!("{}", endpoint), "example.com:443"),
            ("{:19}", format!("{:19}", endpoint), "example.com:443    "),
            ("{:>19}", format!("{:>19}", endpoint), "    example.com:443"),
            ("{:^19}", format!("{:^19}", endpoint), "  example.com:443  "),
            (
                "{:*<19}",
                format!("{:*<19}", endpoint),
                "example.com:443****",
            ),
            ("{:1}", format!("{:1}", endpoint), "example.com:443"),
            ("{:.7}", format!("{:.7}", endpoint), "example"),
            ("{:.13}", format!("{:.13}", endpoint), "example.com:4"),
            ("{:>9.7}", format!("{:>9.7}", endpoint), "  example"),
        ];

        for (spec, result, expected) in test_cases {
            assert_eq!(result, expected, "spec={}", spec);
        }
    }

    /// Asserts the `Display` output of the `endpoint`, which must be the `name` & the maximum port.
    fn assert_display_max_len<T: Display>(endpoint: T, name: &str) {
        let expected: String = format!("{}:65535", name);
        assert_eq!(format!("{}", endpoint), expected);
        assert_eq!(format!("{:1}", endpoint), expected);
        assert_eq!(format!("{:.300}", endpoint), expected);

        let padded: String = format!("{}{}", " ".repeat(300 - expected.len()), expected);
        assert_eq!(format!("{:>300}", endpoint), padded);
    }

    /// Asserts the `Debug` output of the `endpoint`, which must be `example.com:443`.
    fn assert_debug<T: Debug>(endpoint: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("{:?}", format!("{:?}", endpoint), "example.com:443"),
            ("{:#?}", format!("{:#?}", endpoint), "example.com:443"),
            (
                "{:>19?}",
                format!("{:>19?}", endpoint),
                "    example.com:443",
            ),
        ];

        for (spec, result, expected) in test_cases {
            assert_eq!(result, expected, "spec={}", spec);
        }
    }

    /// Creates a domain name of the maximum length.
    fn max_len_name() -> String {
        let label: String = "a".repeat(DomainRef::MAX_LABEL_LEN);
        let name: String = format!("{}.{}.{}.{}", label, label, label, "a".repeat(61));
        assert_eq!(name.len(), DomainRef::MAX_NAME_LEN);
        name
    }

    #[test]
    fn display() {
        assert_display(EndpointRef::new(DomainRef::EXAMPLE, 443));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display_owned() {
        assert_display(Endpoint::new(Domain::example(), 443));
    }

    #[test]
    fn display_max_len() {
        let name: String = max_len_name();
        let domain: DomainRef = DomainRef::try_from(name.as_str()).unwrap();
        assert_display_max_len(EndpointRef::new(domain, u16::MAX), name.as_str());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display_max_len_owned() {
        let name: String = max_len_name();
        let endpoint: Endpoint = Endpoint::new(name.parse().unwrap(), u16::MAX);
        assert_display_max_len(endpoint, name.as_str());
    }

    #[test]
    fn cursor() {
        let mut bytes: [u8; 4] = [0; 4];
        let mut cursor: Cursor = Cursor {
            bytes: &mut bytes,
            len: 0,
        };
        assert!(cursor.write_str("ab").is_ok());
        assert!(cursor.write_str("cd").is_ok());
        assert!(cursor.write_str("").is_ok());
        assert!(cursor.write_str("e").is_err());
        assert_eq!(cursor.len, 4);
        assert_eq!(&bytes, b"abcd");
    }

    #[test]
    fn debug() {
        assert_debug(EndpointRef::new(DomainRef::EXAMPLE, 443));
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn debug_owned() {
        assert_debug(Endpoint::new(Domain::example(), 443));
    }
}
