#[cfg(feature = "alloc")]
use crate::Authority;
use crate::{AuthorityRef, EndpointRef, HostRef};
use core::fmt::{Debug, Display, Formatter};

#[cfg(feature = "alloc")]
impl Debug for Authority {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

#[cfg(feature = "alloc")]
impl Display for Authority {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.to_ref(), f)
    }
}

impl<'a> Debug for AuthorityRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<'a> Display for AuthorityRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self.host() {
            HostRef::Domain(domain) => Display::fmt(&EndpointRef::new(domain, self.port()), f),
            HostRef::IPAddress(ip) => Display::fmt(&ip.to_socket(self.port()), f),
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::{Authority, Domain};
    use crate::{AuthorityRef, DomainRef, IPv4Address, IPv6Address};
    use core::fmt::{Debug, Display};

    /// Asserts the `Display` output of the authorities.
    ///
    /// They must be `localhost:80`, `127.0.0.1:80` & `[::1]:80`.
    fn assert_display<T: Display>(domain: T, v4: T, v6: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("domain {}", format!("{}", domain), "localhost:80"),
            (
                "domain {:>16}",
                format!("{:>16}", domain),
                "    localhost:80",
            ),
            (
                "domain {:<16}",
                format!("{:<16}", domain),
                "localhost:80    ",
            ),
            ("domain {:.5}", format!("{:.5}", domain), "local"),
            ("v4 {}", format!("{}", v4), "127.0.0.1:80"),
            ("v4 {:>16}", format!("{:>16}", v4), "    127.0.0.1:80"),
            ("v6 {}", format!("{}", v6), "[::1]:80"),
            ("v6 {:>16}", format!("{:>16}", v6), "        [::1]:80"),
        ];

        for (case, result, expected) in test_cases {
            assert_eq!(result, expected, "case={}", case);
        }
    }

    /// Asserts the `Debug` output of the authorities.
    ///
    /// They must be `localhost:80`, `127.0.0.1:80` & `[::1]:80`.
    fn assert_debug<T: Debug>(domain: T, v4: T, v6: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("domain {:?}", format!("{:?}", domain), "localhost:80"),
            (
                "domain {:>16?}",
                format!("{:>16?}", domain),
                "    localhost:80",
            ),
            ("v4 {:?}", format!("{:?}", v4), "127.0.0.1:80"),
            ("v6 {:?}", format!("{:?}", v6), "[::1]:80"),
        ];

        for (case, result, expected) in test_cases {
            assert_eq!(result, expected, "case={}", case);
        }
    }

    #[test]
    fn display() {
        let domain: AuthorityRef = DomainRef::LOCALHOST.to_host_ref().to_authority_ref(80);
        let v4: AuthorityRef = IPv4Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        let v6: AuthorityRef = IPv6Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_display(domain, v4, v6);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display_owned() {
        let domain: Authority = Domain::localhost().into_host().into_authority(80);
        let v4: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        let v6: Authority = IPv6Address::LOCALHOST.to_host().into_authority(80);
        assert_display(domain, v4, v6);
    }

    #[test]
    fn debug() {
        let domain: AuthorityRef = DomainRef::LOCALHOST.to_host_ref().to_authority_ref(80);
        let v4: AuthorityRef = IPv4Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        let v6: AuthorityRef = IPv6Address::LOCALHOST.to_host_ref().to_authority_ref(80);
        assert_debug(domain, v4, v6);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn debug_owned() {
        let domain: Authority = Domain::localhost().into_host().into_authority(80);
        let v4: Authority = IPv4Address::LOCALHOST.to_host().into_authority(80);
        let v6: Authority = IPv6Address::LOCALHOST.to_host().into_authority(80);
        assert_debug(domain, v4, v6);
    }
}
