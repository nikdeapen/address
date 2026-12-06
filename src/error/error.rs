use core::fmt::{Display, Formatter};

/// An error parsing or converting an address.
///
/// The `Invalid*` variants are from parsing & the `Not*` variants are from converting.
///
/// # Examples
/// ```
/// use address::{Domain, Error, HostRef};
///
/// let error: Error = "bad name".parse::<Domain>().unwrap_err();
/// assert_eq!(error, Error::InvalidDomain);
/// assert_eq!(error.to_string(), "invalid domain");
///
/// let host: HostRef = HostRef::try_from("example.com").unwrap();
/// let error: Error = host.to_ip().unwrap_err();
/// assert_eq!(error, Error::NotIPAddress);
/// assert_eq!(error.to_string(), "not an IP address");
/// ```
#[non_exhaustive]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Error {
    /// The domain is invalid.
    InvalidDomain,

    /// The IP address is invalid. (neither IPv4 nor IPv6)
    InvalidIPAddress,

    /// The IPv4 address is invalid.
    InvalidIPv4Address,

    /// The IPv6 address is invalid.
    InvalidIPv6Address,

    /// The IPv6 socket address is invalid. (the IPv6 address must be bracketed)
    InvalidSocketAddressV6,

    /// The port is missing or invalid. (decimal, 0 to 65535, leading zeros allowed)
    InvalidPort,

    /// The host is invalid. (neither an IP address nor a domain)
    InvalidHost,

    /// The authority is invalid. (an IPv6 host must be bracketed)
    InvalidAuthority,

    /// The IP address is not an IPv4 address.
    NotIPv4Address,

    /// The IP address is not an IPv6 address.
    NotIPv6Address,

    /// The socket address is not an IPv4 socket address.
    NotSocketAddressV4,

    /// The socket address is not an IPv6 socket address.
    NotSocketAddressV6,

    /// The host is not a domain.
    NotDomain,

    /// The host is not an IP address.
    NotIPAddress,

    /// The authority is not an endpoint. (the host is not a domain)
    NotEndpoint,

    /// The authority is not a socket address. (the host is not an IP address)
    NotSocketAddress,

    /// The domain has no Unicode form. (an `xn--` label is invalid)
    NotUnicode,
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        let s: &str = match self {
            Self::InvalidDomain => "invalid domain",
            Self::InvalidIPAddress => "invalid IP address",
            Self::InvalidIPv4Address => "invalid IPv4 address",
            Self::InvalidIPv6Address => "invalid IPv6 address",
            Self::InvalidSocketAddressV6 => "invalid IPv6 socket address",
            Self::InvalidPort => "invalid port",
            Self::InvalidHost => "invalid host",
            Self::InvalidAuthority => "invalid authority",
            Self::NotIPv4Address => "not an IPv4 address",
            Self::NotIPv6Address => "not an IPv6 address",
            Self::NotSocketAddressV4 => "not an IPv4 socket address",
            Self::NotSocketAddressV6 => "not an IPv6 socket address",
            Self::NotDomain => "not a domain",
            Self::NotIPAddress => "not an IP address",
            Self::NotEndpoint => "not an endpoint",
            Self::NotSocketAddress => "not a socket address",
            Self::NotUnicode => "not a Unicode domain",
        };
        f.pad(s)
    }
}

impl core::error::Error for Error {}

#[cfg(test)]
mod tests {
    use crate::Error::{
        InvalidAuthority, InvalidDomain, InvalidHost, InvalidIPAddress, InvalidIPv4Address,
        InvalidIPv6Address, InvalidPort, InvalidSocketAddressV6, NotDomain, NotEndpoint,
        NotIPAddress, NotIPv4Address, NotIPv6Address, NotSocketAddress, NotSocketAddressV4,
        NotSocketAddressV6, NotUnicode,
    };
    use crate::{AuthorityRef, Error, SocketAddress};

    #[test]
    fn display() {
        let test_cases: &[(Error, &str)] = &[
            (InvalidDomain, "invalid domain"),
            (InvalidIPAddress, "invalid IP address"),
            (InvalidIPv4Address, "invalid IPv4 address"),
            (InvalidIPv6Address, "invalid IPv6 address"),
            (InvalidSocketAddressV6, "invalid IPv6 socket address"),
            (InvalidPort, "invalid port"),
            (InvalidHost, "invalid host"),
            (InvalidAuthority, "invalid authority"),
            (NotIPv4Address, "not an IPv4 address"),
            (NotIPv6Address, "not an IPv6 address"),
            (NotSocketAddressV4, "not an IPv4 socket address"),
            (NotSocketAddressV6, "not an IPv6 socket address"),
            (NotDomain, "not a domain"),
            (NotIPAddress, "not an IP address"),
            (NotEndpoint, "not an endpoint"),
            (NotSocketAddress, "not a socket address"),
            (NotUnicode, "not a Unicode domain"),
        ];

        for (error, expected) in test_cases {
            assert_eq!(error.to_string(), *expected, "error={error:?}");
        }

        assert_eq!(format!("{InvalidPort:>16}"), "    invalid port");
    }

    #[test]
    fn std_error() {
        let error: Box<dyn std::error::Error> = Box::new(InvalidPort);
        assert_eq!(error.to_string(), "invalid port");
        assert!(error.source().is_none());
    }

    #[test]
    fn question_mark() {
        fn socket(text: &str) -> Result<SocketAddress, Error> {
            let authority: AuthorityRef = AuthorityRef::try_from(text)?;
            authority.to_socket()
        }

        fn boxed(text: &str) -> Result<SocketAddress, Box<dyn std::error::Error>> {
            let authority: AuthorityRef = AuthorityRef::try_from(text)?;
            Ok(authority.to_socket()?)
        }

        assert_eq!(socket("127.0.0.1:80").unwrap().to_string(), "127.0.0.1:80");
        assert_eq!(socket("localhost:80"), Err(NotSocketAddress));
        assert_eq!(socket("localhost:x"), Err(InvalidPort));

        let error: Box<dyn std::error::Error> = boxed("localhost:80").unwrap_err();
        assert_eq!(error.to_string(), "not a socket address");
    }
}
