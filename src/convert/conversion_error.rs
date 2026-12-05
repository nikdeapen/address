use core::fmt::{Display, Formatter};

/// An error converting an address.
///
/// # Examples
/// ```
/// use address::{ConversionError, HostRef};
///
/// let host: HostRef = HostRef::try_from("example.com").unwrap();
/// let error: ConversionError = host.to_ip().unwrap_err();
/// assert_eq!(error, ConversionError::NotIPAddress);
/// assert_eq!(error.to_string(), "not an IP address");
/// ```
#[non_exhaustive]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum ConversionError {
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

impl Display for ConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        let s: &str = match self {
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

impl core::error::Error for ConversionError {}

#[cfg(test)]
mod tests {
    use crate::ConversionError::{
        NotDomain, NotEndpoint, NotIPAddress, NotIPv4Address, NotIPv6Address, NotSocketAddress,
        NotSocketAddressV4, NotSocketAddressV6, NotUnicode,
    };
    use crate::{AuthorityRef, ConversionError, SocketAddress};

    #[test]
    fn display() {
        let test_cases: &[(ConversionError, &str)] = &[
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
            assert_eq!(error.to_string(), *expected, "error={:?}", error);
        }

        assert_eq!(format!("{:>16}", NotDomain), "    not a domain");
    }

    #[test]
    fn std_error() {
        let error: Box<dyn std::error::Error> = Box::new(NotDomain);
        assert_eq!(error.to_string(), "not a domain");
        assert!(error.source().is_none());
    }

    #[test]
    fn question_mark() {
        fn socket(text: &str) -> Result<SocketAddress, Box<dyn std::error::Error>> {
            let authority: AuthorityRef = AuthorityRef::try_from(text)?;
            Ok(authority.to_socket()?)
        }

        assert_eq!(socket("127.0.0.1:80").unwrap().to_string(), "127.0.0.1:80");

        let error: Box<dyn std::error::Error> = socket("localhost:80").unwrap_err();
        assert_eq!(error.to_string(), "not a socket address");
    }
}
