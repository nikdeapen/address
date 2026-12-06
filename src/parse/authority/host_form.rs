use crate::Error::{InvalidAuthority, InvalidHost};
use crate::{Error, IPAddress, IPv4Address, IPv6Address};

/// The host form of an authority.
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub(crate) enum HostForm {
    /// An IP address host, bracketed or not.
    IP(IPAddress),

    /// A domain name host. The domain must still be validated.
    Domain,
}

impl HostForm {
    //! Classification

    pub(crate) fn classify(host: &[u8]) -> Result<Self, Error> {
        if host.starts_with(b"[") {
            Ok(Self::IP(IPv6Address::parse_bracketed(host)?.to_ip()))
        } else if let Ok(ip) = IPv4Address::parse(host) {
            Ok(Self::IP(ip.to_ip()))
        } else {
            Ok(Self::Domain)
        }
    }

    /// Gets the error for an invalid domain `host`.
    pub(crate) fn domain_error(host: &[u8]) -> Error {
        if host.contains(&b':') {
            InvalidAuthority
        } else {
            InvalidHost
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::Error::{InvalidAuthority, InvalidHost, InvalidIPv6Address};
    use crate::{Error, HostForm, IPv4Address, IPv6Address};

    #[test]
    fn classify() {
        let test_cases: &[(&str, Result<HostForm, Error>)] = &[
            ("[::1]", Ok(HostForm::IP(IPv6Address::LOCALHOST.to_ip()))),
            ("[::1%1]", Err(InvalidIPv6Address)),
            ("[::1%eth0]", Err(InvalidIPv6Address)),
            ("[]", Err(InvalidIPv6Address)),
            ("[127.0.0.1]", Err(InvalidIPv6Address)),
            ("[::1", Err(InvalidIPv6Address)),
            (
                "127.0.0.1",
                Ok(HostForm::IP(IPv4Address::LOCALHOST.to_ip())),
            ),
            ("::1", Ok(HostForm::Domain)),
            ("localhost", Ok(HostForm::Domain)),
            ("", Ok(HostForm::Domain)),
            ("Local!Host", Ok(HostForm::Domain)),
            ("a..b", Ok(HostForm::Domain)),
            ("-a", Ok(HostForm::Domain)),
        ];

        for (input, expected) in test_cases {
            let result: Result<HostForm, Error> = HostForm::classify(input.as_bytes());
            assert_eq!(result, *expected, "input={input}");
        }
    }

    #[test]
    fn domain_error() {
        let test_cases: &[(&str, Error)] = &[
            ("::1", InvalidAuthority),
            ("fe80::1", InvalidAuthority),
            ("2001:db8::1", InvalidAuthority),
            ("a:b", InvalidAuthority),
            (":", InvalidAuthority),
            ("", InvalidHost),
            ("Local!Host", InvalidHost),
        ];

        for (input, expected) in test_cases {
            let result: Error = HostForm::domain_error(input.as_bytes());
            assert_eq!(result, *expected, "input={input}");
        }
    }
}
