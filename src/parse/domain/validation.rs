use crate::{Domain, DomainRef};

impl Domain {
    //! Label Validation

    /// The maximum length of a domain label.
    pub const MAX_LABEL_LEN: usize = DomainRef::MAX_LABEL_LEN;

    /// Checks if the domain `label` is valid.
    ///
    /// See [`DomainRef::is_valid_label`] for the rules.
    #[must_use]
    pub fn is_valid_label<B: AsRef<[u8]>>(label: B) -> bool {
        DomainRef::is_valid_label(label)
    }

    /// Checks if the domain `label` is valid, accepting uppercase letters.
    ///
    /// See [`DomainRef::is_valid_label`] for the rules.
    #[must_use]
    pub fn is_valid_label_ignore_case<B: AsRef<[u8]>>(label: B) -> bool {
        DomainRef::is_valid_label_ignore_case(label)
    }
}

impl Domain {
    //! Domain Validation

    /// The maximum length of a domain name.
    pub const MAX_NAME_LEN: usize = DomainRef::MAX_NAME_LEN;

    /// Checks if the domain `name` is valid.
    ///
    /// See [`DomainRef::is_valid_name`] for the rules.
    ///
    /// # Examples
    /// ```
    /// use address::Domain;
    ///
    /// assert!(Domain::is_valid_name("www.example.com"));
    /// assert!(!Domain::is_valid_name("Example.com"));
    /// ```
    #[must_use]
    pub fn is_valid_name<B: AsRef<[u8]>>(name: B) -> bool {
        DomainRef::is_valid_name(name)
    }

    /// Checks if the domain `name` is valid, accepting uppercase letters.
    ///
    /// See [`DomainRef::is_valid_name`] for the rules.
    #[must_use]
    pub fn is_valid_name_ignore_case<B: AsRef<[u8]>>(name: B) -> bool {
        DomainRef::is_valid_name_ignore_case(name)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Domain, DomainRef};

    #[test]
    fn constants() {
        assert_eq!(Domain::MAX_LABEL_LEN, DomainRef::MAX_LABEL_LEN);
        assert_eq!(Domain::MAX_NAME_LEN, DomainRef::MAX_NAME_LEN);
    }

    #[test]
    fn is_valid_label() {
        let test_cases: &[(&str, bool, bool)] = &[
            ("", false, false),
            ("az", true, true),
            ("AZ", false, true),
            ("a_a", true, true),
            ("a!a", false, false),
        ];

        for (label, expected, expected_ignore_case) in test_cases {
            let result: bool = Domain::is_valid_label(label);
            assert_eq!(result, *expected, "label={}", label);

            let result: bool = Domain::is_valid_label_ignore_case(label);
            assert_eq!(result, *expected_ignore_case, "label={}", label);
        }
    }

    #[test]
    fn is_valid_name() {
        let test_cases: &[(&str, bool, bool)] = &[
            ("", false, false),
            ("a.a", true, true),
            ("A.a", false, true),
            ("a..a", false, false),
            ("127.0.0.1", false, false),
        ];

        for (name, expected, expected_ignore_case) in test_cases {
            let result: bool = Domain::is_valid_name(name);
            assert_eq!(result, *expected, "name={}", name);

            let result: bool = Domain::is_valid_name_ignore_case(name);
            assert_eq!(result, *expected_ignore_case, "name={}", name);
        }
    }
}
