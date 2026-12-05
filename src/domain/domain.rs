use crate::DomainRef;
use alloc::string::String;

/// A domain name.
///
/// The name is always valid & lowercase. (see [`DomainRef::is_valid_name`])
///
/// # Examples
/// ```
/// use address::Domain;
///
/// // Parsing validates the name & normalizes it to lowercase.
/// let domain: Domain = "WWW.Example.com".parse().unwrap();
/// assert_eq!(domain.name(), "www.example.com");
/// assert_eq!(domain.to_string(), "www.example.com");
///
/// assert!("example..com".parse::<Domain>().is_err());
/// ```
#[must_use]
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct Domain {
    name: String,
}

impl Domain {
    //! Special Domains

    /// Creates the `localhost` domain.
    pub fn localhost() -> Self {
        DomainRef::LOCALHOST.to_domain()
    }

    /// Creates the `example.com` domain.
    pub fn example() -> Self {
        DomainRef::EXAMPLE.to_domain()
    }
}

impl Domain {
    //! Construction

    /// Creates a new [Domain].
    ///
    /// # Safety
    /// The `name` must be valid and lowercase. See [`DomainRef::is_valid_name`].
    pub unsafe fn new_unchecked<S: Into<String>>(name: S) -> Self {
        let name: String = name.into();

        debug_assert!(Self::is_valid_name(name.as_str()));

        Self { name }
    }
}

impl From<Domain> for String {
    fn from(domain: Domain) -> Self {
        domain.name
    }
}

impl<'a> PartialEq<DomainRef<'a>> for Domain {
    fn eq(&self, other: &DomainRef<'a>) -> bool {
        self.to_ref() == *other
    }
}

impl Domain {
    //! Properties

    /// Gets the name.
    #[must_use]
    pub const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Checks if the domain is a hostname.
    ///
    /// # Notes
    /// - A hostname has no underscores.
    ///     - See [RFC 1123](https://www.rfc-editor.org/rfc/rfc1123#section-2.1).
    ///
    /// # Examples
    /// ```
    /// use address::Domain;
    ///
    /// let domain: Domain = "example.com".parse().unwrap();
    /// assert!(domain.is_hostname());
    ///
    /// let domain: Domain = "my_service".parse().unwrap();
    /// assert!(!domain.is_hostname());
    /// ```
    #[must_use]
    pub const fn is_hostname(&self) -> bool {
        self.to_ref().is_hostname()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Domain, DomainRef};

    #[test]
    fn specials() {
        assert_eq!(Domain::localhost().name, "localhost");
        assert_eq!(Domain::example().name, "example.com");
    }

    #[test]
    fn construction() {
        let domain: Domain = unsafe { Domain::new_unchecked("localhost") };
        assert_eq!(domain.name, "localhost");
    }

    #[test]
    fn deconstruction() {
        let domain: Domain = Domain::localhost();
        let result: String = domain.into();
        let expected: &str = "localhost";
        assert_eq!(result, expected);
    }

    #[test]
    fn equality() {
        let domain: Domain = Domain::localhost();
        assert_eq!(domain, DomainRef::LOCALHOST);
        assert_ne!(domain, DomainRef::EXAMPLE);
    }

    #[test]
    fn properties() {
        let domain: Domain = Domain::localhost();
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
            let domain: Domain = Domain::try_from(*name).unwrap();
            assert_eq!(domain.is_hostname(), *expected, "name={}", name);
        }
    }
}
