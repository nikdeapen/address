#[cfg(feature = "alloc")]
use crate::Domain;
use crate::NameClass;

/// A [Domain] reference.
///
/// # Examples
/// ```
/// use address::DomainRef;
///
/// let domain: DomainRef = DomainRef::try_from("example.com").unwrap();
/// assert_eq!(domain.name(), "example.com");
///
/// // The name is borrowed, so it must already be lowercase.
/// assert!(DomainRef::try_from("Example.com").is_err());
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct DomainRef<'a> {
    name: &'a str,
}

impl<'a> DomainRef<'a> {
    //! Special Domains

    /// The `localhost` domain.
    pub const LOCALHOST: Self = Self { name: "localhost" };

    /// The `example.com` domain.
    pub const EXAMPLE: Self = Self {
        name: "example.com",
    };
}

impl<'a> DomainRef<'a> {
    //! Construction

    /// Creates a new [DomainRef].
    ///
    /// # Safety
    /// The `name` must be valid and lowercase. See [`Self::is_valid_name`].
    pub const unsafe fn new_unchecked(name: &'a str) -> Self {
        debug_assert!(matches!(
            Self::classify_name(name.as_bytes()),
            NameClass::Lowercase
        ));

        Self { name }
    }

    /// Creates a new [DomainRef] from the static `name`.
    ///
    /// # Panics
    /// The `name` must be valid and lowercase. See [`Self::is_valid_name`].
    ///
    /// # Examples
    /// ```
    /// use address::{DomainRef, EndpointRef};
    ///
    /// const DOMAIN: DomainRef = DomainRef::from_static("api.example.com");
    /// const ENDPOINT: EndpointRef = DOMAIN.to_endpoint_ref(443);
    /// assert_eq!(DOMAIN.name(), "api.example.com");
    /// assert_eq!(ENDPOINT.to_string(), "api.example.com:443");
    /// ```
    ///
    /// An invalid `name` in a `const` fails to compile:
    /// ```compile_fail
    /// use address::DomainRef;
    ///
    /// const DOMAIN: DomainRef = DomainRef::from_static("API.example.com");
    /// ```
    pub const fn from_static(name: &'static str) -> DomainRef<'static> {
        assert!(
            matches!(Self::classify_name(name.as_bytes()), NameClass::Lowercase),
            "the domain name must be valid and lowercase"
        );

        DomainRef { name }
    }
}

#[cfg(feature = "alloc")]
impl<'a> PartialEq<Domain> for DomainRef<'a> {
    fn eq(&self, other: &Domain) -> bool {
        *self == other.to_ref()
    }
}

impl<'a> DomainRef<'a> {
    //! Properties

    /// Gets the name.
    #[must_use]
    pub const fn name(self) -> &'a str {
        self.name
    }

    /// Checks if the domain is a hostname.
    ///
    /// # Notes
    /// - A hostname has no underscores.
    ///     - See [RFC 1123](https://www.rfc-editor.org/rfc/rfc1123#section-2.1).
    #[must_use]
    pub const fn is_hostname(self) -> bool {
        let name: &[u8] = self.name.as_bytes();
        let mut i: usize = 0;
        while i < name.len() {
            if name[i] == b'_' {
                return false;
            }
            i += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::Domain;
    use crate::DomainRef;

    #[test]
    fn specials() {
        assert_eq!(DomainRef::LOCALHOST.name, "localhost");
        assert_eq!(DomainRef::EXAMPLE.name, "example.com");
    }

    #[test]
    fn construction() {
        const DOMAIN: DomainRef = unsafe { DomainRef::new_unchecked("localhost") };
        assert_eq!(DOMAIN.name, "localhost");
    }

    #[test]
    fn from_static() {
        const DOMAIN: DomainRef = DomainRef::from_static("www.example.com");
        assert_eq!(DOMAIN.name, "www.example.com");

        let domain: DomainRef = DomainRef::from_static("localhost");
        assert_eq!(domain, DomainRef::LOCALHOST);

        const SERVICE: DomainRef = DomainRef::from_static("my_service");
        assert_eq!(SERVICE.name, "my_service");
    }

    #[test]
    fn from_static_invalid() {
        let test_cases: &[&str] = &[
            "",
            "Example.com",
            "example.com.",
            "example..com",
            "local!host",
            "127.0.0.1",
            "127.0.0.0x1",
        ];

        for name in test_cases {
            let result: std::thread::Result<DomainRef> =
                std::panic::catch_unwind(|| DomainRef::from_static(name));
            assert!(result.is_err(), "name={}", name);
        }
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn equality() {
        let owned: Domain = Domain::localhost();
        assert_eq!(DomainRef::LOCALHOST, owned);
        assert_ne!(DomainRef::EXAMPLE, owned);
    }

    #[test]
    fn properties() {
        let domain: DomainRef = DomainRef::LOCALHOST;
        assert_eq!(domain.name(), "localhost");
    }

    #[test]
    fn is_hostname() {
        let test_cases: &[(&str, bool)] = &[
            ("localhost", true),
            ("a-b.example.com", true),
            ("my_service", false),
            ("_sip._tcp.example.com", false),
        ];

        for (name, expected) in test_cases {
            let domain: DomainRef = DomainRef::try_from(*name).unwrap();
            assert_eq!(domain.is_hostname(), *expected, "name={}", name);
        }
    }
}
