#[cfg(feature = "alloc")]
use crate::Authority;
use crate::HostRef;

/// An [Authority] reference.
///
/// # Examples
/// ```
/// use address::AuthorityRef;
///
/// let authority: AuthorityRef = AuthorityRef::try_from("example.com:443").unwrap();
/// assert!(authority.is_endpoint());
/// assert_eq!(authority.port(), 443);
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AuthorityRef<'a> {
    host: HostRef<'a>,
    port: u16,
}

impl<'a> AuthorityRef<'a> {
    //! Construction

    /// Creates a new [AuthorityRef].
    pub const fn new(host: HostRef<'a>, port: u16) -> Self {
        Self { host, port }
    }
}

impl<'a, H: Into<HostRef<'a>>> From<(H, u16)> for AuthorityRef<'a> {
    fn from(tuple: (H, u16)) -> Self {
        Self::new(tuple.0.into(), tuple.1)
    }
}

impl<'a> From<AuthorityRef<'a>> for (HostRef<'a>, u16) {
    fn from(authority: AuthorityRef<'a>) -> Self {
        (authority.host, authority.port)
    }
}

#[cfg(feature = "alloc")]
impl<'a> PartialEq<Authority> for AuthorityRef<'a> {
    fn eq(&self, other: &Authority) -> bool {
        *self == other.to_ref()
    }
}

impl<'a> AuthorityRef<'a> {
    //! Properties

    /// Gets the host reference.
    pub const fn host(self) -> HostRef<'a> {
        self.host
    }

    /// Gets the port.
    #[must_use]
    pub const fn port(self) -> u16 {
        self.port
    }
}

impl<'a> AuthorityRef<'a> {
    //! Matching

    /// Checks if the authority is an endpoint.
    #[must_use]
    pub const fn is_endpoint(self) -> bool {
        self.host.is_domain()
    }

    /// Checks if the authority is a socket address.
    #[must_use]
    pub const fn is_socket(self) -> bool {
        self.host.is_ip()
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::{Authority, Domain, Host};
    use crate::{AuthorityRef, DomainRef, HostRef, IPv4Address};

    #[test]
    fn construction() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        assert_eq!(authority.host, HostRef::Domain(DomainRef::LOCALHOST));
        assert_eq!(authority.port, 80);

        let authority: AuthorityRef = (DomainRef::LOCALHOST, 80).into();
        assert_eq!(authority.host, HostRef::Domain(DomainRef::LOCALHOST));
        assert_eq!(authority.port, 80);
    }

    #[test]
    fn deconstruction() {
        let authority: AuthorityRef = (DomainRef::LOCALHOST, 80).into();
        let (host, port): (HostRef, u16) = authority.into();
        assert_eq!(host, HostRef::Domain(DomainRef::LOCALHOST));
        assert_eq!(port, 80);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn equality() {
        let owned: Authority = Authority::new(Host::Domain(Domain::localhost()), 80);
        assert_eq!(
            AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80),
            owned
        );
        assert_ne!(
            AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 81),
            owned
        );
    }

    #[test]
    fn properties() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        assert_eq!(authority.host(), HostRef::Domain(DomainRef::LOCALHOST));
        assert_eq!(authority.port(), 80);
    }

    #[test]
    fn matching() {
        let authority: AuthorityRef = AuthorityRef::new(HostRef::Domain(DomainRef::LOCALHOST), 80);
        assert!(authority.is_endpoint());
        assert!(!authority.is_socket());

        let authority: AuthorityRef = AuthorityRef::new(IPv4Address::LOCALHOST.to_host_ref(), 80);
        assert!(!authority.is_endpoint());
        assert!(authority.is_socket());
    }
}
