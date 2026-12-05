#[cfg(feature = "alloc")]
use crate::Host;
use crate::{DomainRef, IPAddress};

/// A [Host] reference.
///
/// # Examples
/// ```
/// use address::HostRef;
///
/// let host: HostRef = HostRef::try_from("example.com").unwrap();
/// assert!(host.is_domain());
///
/// let host: HostRef = HostRef::try_from("127.0.0.1").unwrap();
/// assert!(host.is_ip());
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub enum HostRef<'a> {
    /// A [DomainRef].
    Domain(DomainRef<'a>),

    /// An [IPAddress].
    IPAddress(IPAddress),
}

#[cfg(feature = "alloc")]
impl<'a> PartialEq<Host> for HostRef<'a> {
    fn eq(&self, other: &Host) -> bool {
        *self == other.to_ref()
    }
}

impl<'a> HostRef<'a> {
    //! Matching

    /// Checks if the host is a domain.
    #[must_use]
    pub const fn is_domain(self) -> bool {
        matches!(self, Self::Domain(_))
    }

    /// Checks if the host is an IP address.
    #[must_use]
    pub const fn is_ip(self) -> bool {
        matches!(self, Self::IPAddress(_))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::{Domain, Host};
    use crate::{DomainRef, HostRef, IPv4Address};

    #[cfg(feature = "alloc")]
    #[test]
    fn equality() {
        let owned: Host = Domain::localhost().into();
        assert_eq!(HostRef::Domain(DomainRef::LOCALHOST), owned);
        assert_ne!(IPv4Address::LOCALHOST.to_host_ref(), owned);
    }

    #[test]
    fn matching() {
        let host: HostRef = DomainRef::LOCALHOST.into();
        assert!(host.is_domain());
        assert!(!host.is_ip());

        let host: HostRef = IPv4Address::LOCALHOST.into();
        assert!(!host.is_domain());
        assert!(host.is_ip());
    }
}
