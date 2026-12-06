#[cfg(feature = "alloc")]
use crate::Domain;
use crate::DomainRef;
use core::borrow::Borrow;
use core::fmt::{Debug, Display, Formatter};

#[cfg(feature = "alloc")]
impl Debug for Domain {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

#[cfg(feature = "alloc")]
impl Display for Domain {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.to_ref(), f)
    }
}

#[cfg(feature = "alloc")]
impl AsRef<str> for Domain {
    fn as_ref(&self) -> &str {
        self.name()
    }
}

#[cfg(feature = "alloc")]
impl Borrow<str> for Domain {
    fn borrow(&self) -> &str {
        self.name()
    }
}

impl<'a> Debug for DomainRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(self, f)
    }
}

impl<'a> Display for DomainRef<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.pad(self.name())
    }
}

impl<'a> AsRef<str> for DomainRef<'a> {
    fn as_ref(&self) -> &str {
        self.name()
    }
}

impl<'a> Borrow<str> for DomainRef<'a> {
    fn borrow(&self) -> &str {
        self.name()
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::Domain;
    use crate::DomainRef;
    use core::fmt::{Debug, Display};
    use std::borrow::Borrow;
    use std::collections::BTreeMap;
    #[cfg(feature = "alloc")]
    use std::collections::HashMap;

    /// Asserts the `Display` output of the `domain`, which must be `example.com`.
    fn assert_display<T: Display>(domain: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("{}", format!("{}", domain), "example.com"),
            ("{:15}", format!("{:15}", domain), "example.com    "),
            ("{:>15}", format!("{:>15}", domain), "    example.com"),
            ("{:^15}", format!("{:^15}", domain), "  example.com  "),
            ("{:*<15}", format!("{:*<15}", domain), "example.com****"),
            ("{:.7}", format!("{:.7}", domain), "example"),
            ("{:>9.7}", format!("{:>9.7}", domain), "  example"),
        ];

        for (spec, result, expected) in test_cases {
            assert_eq!(result, expected, "spec={}", spec);
        }
    }

    /// Asserts the `Debug` output of the `domain`, which must be `example.com`.
    fn assert_debug<T: Debug>(domain: T) {
        let test_cases: &[(&str, String, &str)] = &[
            ("{:?}", format!("{:?}", domain), "example.com"),
            ("{:#?}", format!("{:#?}", domain), "example.com"),
            ("{:>15?}", format!("{:>15?}", domain), "    example.com"),
        ];

        for (spec, result, expected) in test_cases {
            assert_eq!(result, expected, "spec={}", spec);
        }
    }

    #[test]
    fn display() {
        assert_display(DomainRef::EXAMPLE);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display_owned() {
        assert_display(Domain::example());
    }

    #[test]
    fn debug() {
        assert_debug(DomainRef::EXAMPLE);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn debug_owned() {
        assert_debug(Domain::example());
    }

    #[test]
    fn as_ref() {
        let domain: DomainRef = DomainRef::EXAMPLE;
        let name: &str = domain.as_ref();
        assert_eq!(name, "example.com");
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn as_ref_owned() {
        let owned: Domain = Domain::example();
        let name: &str = owned.as_ref();
        assert_eq!(name, "example.com");
    }

    #[test]
    fn borrow() {
        let domain: DomainRef = DomainRef::EXAMPLE;
        let name: &str = domain.borrow();
        assert_eq!(name, "example.com");
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn borrow_owned() {
        let owned: Domain = Domain::example();
        let name: &str = owned.borrow();
        assert_eq!(name, "example.com");
    }

    #[test]
    fn borrow_lookup() {
        let mut ordered: BTreeMap<DomainRef, u16> = BTreeMap::default();
        ordered.insert(DomainRef::EXAMPLE, 443);
        ordered.insert(DomainRef::LOCALHOST, 80);
        assert_eq!(ordered.get("example.com"), Some(&443));
        assert_eq!(ordered.get("localhost"), Some(&80));
        assert_eq!(ordered.get("example.org"), None);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn borrow_lookup_owned() {
        let mut hashed: HashMap<Domain, u16> = HashMap::default();
        hashed.insert(Domain::example(), 443);
        hashed.insert(Domain::localhost(), 80);
        assert_eq!(hashed.get("example.com"), Some(&443));
        assert_eq!(hashed.get("localhost"), Some(&80));
        assert_eq!(hashed.get("example.org"), None);
    }
}
