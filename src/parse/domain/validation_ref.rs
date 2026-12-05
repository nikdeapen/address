use crate::{DomainRef, NameClass};

impl<'a> DomainRef<'a> {
    //! Label Validation

    /// The maximum length of a domain label.
    pub const MAX_LABEL_LEN: usize = 63;

    /// Classifies the domain `label`.
    ///
    /// # Notes
    /// - The accepted bytes are ASCII, so a non-`Invalid` class proves the `label` is valid UTF-8.
    /// - The parse impls rely on that to convert classified bytes without re-validating.
    /// - Widening the byte set here would make those conversions unsound.
    const fn classify_label(label: &[u8]) -> NameClass {
        if (label.is_empty() || label.len() > Self::MAX_LABEL_LEN)
            || (label[0] == b'-' || label[label.len() - 1] == b'-')
        {
            NameClass::Invalid
        } else {
            let mut class: NameClass = NameClass::Lowercase;
            let mut i: usize = 0;
            while i < label.len() {
                let c: u8 = label[i];
                if c.is_ascii_uppercase() {
                    class = NameClass::MixedCase;
                } else if !matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_') {
                    return NameClass::Invalid;
                }
                i += 1;
            }
            class
        }
    }

    /// Checks if the domain `label` is valid.
    ///
    /// # Notes
    /// - A label is 1 to [`Self::MAX_LABEL_LEN`] bytes.
    /// - The bytes are ASCII lowercase letters, digits, dashes & underscores.
    /// - A label cannot start or end with a dash.
    /// - Uppercase letters are only valid with [`Self::is_valid_label_ignore_case`].
    /// - The syntax is the preferred name syntax, relaxed to allow a leading digit & underscores.
    ///     - See [RFC 1035](https://www.rfc-editor.org/rfc/rfc1035#section-2.3.1) for the syntax.
    ///     - See [RFC 1123](https://www.rfc-editor.org/rfc/rfc1123#section-2.1) for the digit.
    ///     - See [RFC 2181](https://www.rfc-editor.org/rfc/rfc2181#section-11) for the underscores.
    /// - See [`Self::is_valid_name`] for how the crate diverges from those documents.
    #[must_use]
    pub fn is_valid_label<B: AsRef<[u8]>>(label: B) -> bool {
        Self::classify_label(label.as_ref()) == NameClass::Lowercase
    }

    /// Checks if the domain `label` is valid, accepting uppercase letters.
    ///
    /// See [`Self::is_valid_label`] for the rules.
    #[must_use]
    pub fn is_valid_label_ignore_case<B: AsRef<[u8]>>(label: B) -> bool {
        Self::classify_label(label.as_ref()) != NameClass::Invalid
    }
}

impl<'a> DomainRef<'a> {
    //! Domain Validation

    /// The maximum length of a domain name.
    pub const MAX_NAME_LEN: usize = 253;

    /// Splits the first label from the domain `name`, returning `(label, name_after_dot)`.
    const fn split_label(name: &[u8]) -> (&[u8], Option<&[u8]>) {
        let mut dot: usize = 0;
        while dot < name.len() && name[dot] != b'.' {
            dot += 1;
        }
        if dot == name.len() {
            (name, None)
        } else {
            let (label, rest): (&[u8], &[u8]) = name.split_at(dot);
            (label, Some(rest.split_at(1).1))
        }
    }

    const fn final_label(name: &[u8]) -> &[u8] {
        let mut start: usize = name.len();
        while start > 0 && name[start - 1] != b'.' {
            start -= 1;
        }
        name.split_at(start).1
    }

    /// Checks if the domain `label` is numeric: all digits, or `0x` followed by hex digits.
    ///
    /// A bare `0x` is numeric.
    const fn is_numeric_label(label: &[u8]) -> bool {
        let (digits, hex): (&[u8], bool) = match label {
            [b'0', b'x' | b'X', digits @ ..] => (digits, true),
            _ => (label, false),
        };
        let mut i: usize = 0;
        while i < digits.len() {
            let c: u8 = digits[i];
            if !(c.is_ascii_digit() || (hex && c.is_ascii_hexdigit())) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub(crate) const fn classify_name(name: &[u8]) -> NameClass {
        if name.is_empty()
            || name.len() > Self::MAX_NAME_LEN
            || Self::is_numeric_label(Self::final_label(name))
        {
            NameClass::Invalid
        } else {
            let mut class: NameClass = NameClass::Lowercase;
            let mut rest: Option<&[u8]> = Some(name);
            while let Some(name) = rest {
                let (label, after): (&[u8], Option<&[u8]>) = Self::split_label(name);
                match Self::classify_label(label) {
                    NameClass::Invalid => return NameClass::Invalid,
                    NameClass::MixedCase => class = NameClass::MixedCase,
                    NameClass::Lowercase => {}
                }
                rest = after;
            }
            class
        }
    }

    /// Checks if the domain `name` is valid.
    ///
    /// # Notes
    /// - A name is 1 to [`Self::MAX_NAME_LEN`] bytes of dot-separated valid labels.
    ///     - The limit is the presentation form of the 255-octet wire limit.
    ///     - See [RFC 1035](https://www.rfc-editor.org/rfc/rfc1035#section-2.3.4) for the limits.
    /// - The syntax is the preferred name syntax, relaxed to allow a leading digit & underscores.
    ///     - See [RFC 1035](https://www.rfc-editor.org/rfc/rfc1035#section-2.3.1) for the syntax.
    ///     - See [RFC 1123](https://www.rfc-editor.org/rfc/rfc1123#section-2.1) for the digit.
    ///     - See [RFC 2181](https://www.rfc-editor.org/rfc/rfc2181#section-11) for the underscores.
    /// - An underscore allows service labels, but such a name is not a hostname.
    ///     - See [RFC 2782](https://www.rfc-editor.org/rfc/rfc2782) for the service labels.
    ///     - See [`Self::is_hostname`] for the hostname check.
    /// - A label cannot be empty, so leading, trailing & consecutive dots are invalid.
    /// - The final label cannot be all-numeric, so `9999.com` is a name but `999.1.1.1` is not.
    ///     - See [RFC 1123](https://www.rfc-editor.org/rfc/rfc1123#section-2.1).
    ///     - See [RFC 3696](https://www.rfc-editor.org/rfc/rfc3696#section-2).
    /// - A name is ASCII, so it is always valid UTF-8.
    /// - Unicode must first be converted to its A-label form.
    ///     - See [RFC 5890](https://www.rfc-editor.org/rfc/rfc5890).
    /// - An `xn--` label is not decoded, so `xn--a.example` is valid with invalid punycode.
    ///     - The `parse_unicode` & `to_unicode` fns of the `idna` feature do decode it.
    ///
    /// # Divergences
    /// - Case is canonicalized rather than matched case-insensitively.
    ///     - Lowercase is required here; [`Self::is_valid_name_ignore_case`] accepts either case.
    ///     - See [RFC 4343](https://www.rfc-editor.org/rfc/rfc4343).
    /// - The trailing root dot of a fully-qualified name is rejected.
    /// - A final label of `0x` followed by hex digits is rejected, so `127.0.0.0x1` is not a name.
    ///     - Resolvers read such a label as an IPv4 number.
    ///     - A bare `0x` is rejected too, so `example.0x` is not a name.
    ///
    /// # Examples
    /// ```
    /// use address::DomainRef;
    ///
    /// assert!(DomainRef::is_valid_name("www.example.com"));
    /// assert!(DomainRef::is_valid_name(b"www.example.com"));
    /// assert!(DomainRef::is_valid_name(b"my_service"));
    /// assert!(!DomainRef::is_valid_name(b"Example.com"));
    /// assert!(!DomainRef::is_valid_name(b"example.com."));
    /// assert!(!DomainRef::is_valid_name(b"127.0.0.1"));
    /// ```
    #[must_use]
    pub fn is_valid_name<B: AsRef<[u8]>>(name: B) -> bool {
        Self::classify_name(name.as_ref()) == NameClass::Lowercase
    }

    /// Checks if the domain `name` is valid, accepting uppercase letters.
    ///
    /// See [`Self::is_valid_name`] for the rules.
    #[must_use]
    pub fn is_valid_name_ignore_case<B: AsRef<[u8]>>(name: B) -> bool {
        Self::classify_name(name.as_ref()) != NameClass::Invalid
    }
}

#[cfg(test)]
mod tests {
    use crate::DomainRef;

    #[test]
    fn is_valid_label() {
        let test_cases: &[(&str, bool, bool)] = &[
            ("", false, false),
            ("09", true, true),
            ("az", true, true),
            ("AZ", false, true),
            ("-a", false, false),
            ("a-", false, false),
            ("a--a", true, true),
            ("a-a", true, true),
            ("a-a-a", true, true),
            ("_", true, true),
            ("_a", true, true),
            ("a_", true, true),
            ("a_a", true, true),
            ("A_Z", false, true),
            ("a!a", false, false),
        ];

        for (label, expected, expected_ignore_case) in test_cases {
            let result: bool = DomainRef::is_valid_label(label);
            assert_eq!(result, *expected, "label={}", label);

            let result: bool = DomainRef::is_valid_label_ignore_case(label);
            assert_eq!(result, *expected_ignore_case, "label={}", label);
        }
    }

    #[test]
    fn input_types() {
        assert!(DomainRef::is_valid_label("example"));
        assert!(DomainRef::is_valid_label(b"example"));
        assert!(DomainRef::is_valid_label_ignore_case("Example"));
        assert!(DomainRef::is_valid_label_ignore_case(b"Example"));

        assert!(DomainRef::is_valid_name("example.com"));
        assert!(DomainRef::is_valid_name(b"example.com"));
        assert!(DomainRef::is_valid_name(b"example.com".as_slice()));
        assert!(DomainRef::is_valid_name(String::from("example.com")));
        assert!(DomainRef::is_valid_name_ignore_case("Example.com"));
        assert!(DomainRef::is_valid_name_ignore_case(b"Example.com"));
    }

    #[test]
    fn label_length_boundaries() {
        let test_cases: &[(usize, bool)] = &[
            (DomainRef::MAX_LABEL_LEN, true),
            (DomainRef::MAX_LABEL_LEN + 1, false),
        ];

        for (len, expected) in test_cases {
            let label: String = "a".repeat(*len);
            let result: bool = DomainRef::is_valid_label(label.as_str());
            assert_eq!(result, *expected, "len={}", len);
        }
    }

    #[test]
    fn is_valid_name() {
        let test_cases: &[(&str, bool, bool)] = &[
            ("", false, false),
            ("09", false, false),
            ("az", true, true),
            ("AZ", false, true),
            (".a", false, false),
            ("a.", false, false),
            ("a..a", false, false),
            ("a.a", true, true),
            ("a.a.a", true, true),
            ("a-a.a-a.a-a", true, true),
            ("xn--a.example", true, true),
            ("a_a", true, true),
            ("_a._a.a", true, true),
            ("A_A.a", false, true),
            ("a!a.a", false, false),
        ];

        for (name, expected, expected_ignore_case) in test_cases {
            let result: bool = DomainRef::is_valid_name(name);
            assert_eq!(result, *expected, "name={}", name);

            let result: bool = DomainRef::is_valid_name_ignore_case(name);
            assert_eq!(result, *expected_ignore_case, "name={}", name);
        }
    }

    #[test]
    fn final_label_not_all_numeric() {
        let test_cases: &[(&str, bool)] = &[
            ("9999.com", true),
            ("123.example.com", true),
            ("example.1-2", true),
            ("example.1_2", true),
            ("1.1", false),
            ("999.1.1.1", false),
            ("127.0.0.1", false),
            ("123", false),
            ("example.123", false),
        ];

        for (name, expected) in test_cases {
            let result: bool = DomainRef::is_valid_name(name);
            assert_eq!(result, *expected, "name={}", name);
        }
    }

    #[test]
    fn final_label_not_hex() {
        let test_cases: &[(&str, bool, bool)] = &[
            ("0x7f.com", true, true),
            ("example.0xyz", true, true),
            ("example.x7f", true, true),
            ("0x7f000001", false, false),
            ("127.0.0.0x1", false, false),
            ("0x7f.0x0.0x0.0x1", false, false),
            ("example.0x", false, false),
            ("example.0X7F", false, false),
        ];

        for (name, expected, expected_ignore_case) in test_cases {
            let result: bool = DomainRef::is_valid_name(name);
            assert_eq!(result, *expected, "name={}", name);

            let result: bool = DomainRef::is_valid_name_ignore_case(name);
            assert_eq!(result, *expected_ignore_case, "name={}", name);
        }
    }

    #[test]
    fn name_length_boundaries() {
        let test_cases: &[(usize, usize, bool)] = &[
            (61, DomainRef::MAX_NAME_LEN, true),
            (62, DomainRef::MAX_NAME_LEN + 1, false),
        ];

        for (tail_len, expected_len, expected) in test_cases {
            let label: String = "a".repeat(DomainRef::MAX_LABEL_LEN);
            let name: String = format!("{}.{}.{}.{}", label, label, label, "a".repeat(*tail_len));
            assert_eq!(name.len(), *expected_len, "tail_len={}", tail_len);

            let result: bool = DomainRef::is_valid_name(name.as_str());
            assert_eq!(result, *expected, "tail_len={}", tail_len);
        }
    }
}
