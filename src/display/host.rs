#[cfg(feature = "alloc")]
use crate::Host;
use crate::HostRef;
use core::fmt::{Debug, Display, Formatter};

#[cfg(feature = "alloc")]
impl Debug for Host {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

#[cfg(feature = "alloc")]
impl Display for Host {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.to_ref(), f)
    }
}

impl<'a> Debug for HostRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<'a> Display for HostRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Domain(domain) => Display::fmt(domain, f),
            Self::IPAddress(ip) => Display::fmt(ip, f),
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::{Domain, Host};
    use crate::{DomainRef, HostRef, IPv4Address, IPv6Address};
    use core::fmt::{Debug, Display};

    /// Asserts the `Display` output of the hosts, which must be `localhost`, `127.0.0.1` & `::1`.
    fn assert_display<T: Display>(domain: T, v4: T, v6: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("domain {}", format!("{}", domain), "localhost"),
            ("domain {:>12}", format!("{:>12}", domain), "   localhost"),
            ("domain {:.5}", format!("{:.5}", domain), "local"),
            ("v4 {}", format!("{}", v4), "127.0.0.1"),
            ("v4 {:>12}", format!("{:>12}", v4), "   127.0.0.1"),
            ("v6 {}", format!("{}", v6), "::1"),
            ("v6 {:>12}", format!("{:>12}", v6), "         ::1"),
        ];

        for (case, result, expected) in test_cases {
            assert_eq!(result, expected, "case={}", case);
        }
    }

    /// Asserts the `Debug` output of the hosts, which must be `localhost`, `127.0.0.1` & `::1`.
    fn assert_debug<T: Debug>(domain: T, v4: T, v6: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("domain {:?}", format!("{:?}", domain), "localhost"),
            ("domain {:>12?}", format!("{:>12?}", domain), "   localhost"),
            ("v4 {:?}", format!("{:?}", v4), "127.0.0.1"),
            ("v6 {:?}", format!("{:?}", v6), "::1"),
        ];

        for (case, result, expected) in test_cases {
            assert_eq!(result, expected, "case={}", case);
        }
    }

    #[test]
    fn display() {
        let domain: HostRef = DomainRef::LOCALHOST.to_host_ref();
        let v4: HostRef = IPv4Address::LOCALHOST.to_host_ref();
        let v6: HostRef = IPv6Address::LOCALHOST.to_host_ref();
        assert_display(domain, v4, v6);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display_owned() {
        let domain: Host = Domain::localhost().into_host();
        let v4: Host = IPv4Address::LOCALHOST.to_host();
        let v6: Host = IPv6Address::LOCALHOST.to_host();
        assert_display(domain, v4, v6);
    }

    #[test]
    fn debug() {
        let domain: HostRef = DomainRef::LOCALHOST.to_host_ref();
        let v4: HostRef = IPv4Address::LOCALHOST.to_host_ref();
        let v6: HostRef = IPv6Address::LOCALHOST.to_host_ref();
        assert_debug(domain, v4, v6);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn debug_owned() {
        let domain: Host = Domain::localhost().into_host();
        let v4: Host = IPv4Address::LOCALHOST.to_host();
        let v6: Host = IPv6Address::LOCALHOST.to_host();
        assert_debug(domain, v4, v6);
    }
}
