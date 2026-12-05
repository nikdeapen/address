#![no_main]

use address::Domain;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let unicode: Option<Domain> = Domain::parse_unicode(text).ok();
        let ascii: Option<Domain> = Domain::parse(data).ok();
        if text.is_ascii() && a_labels(text).next().is_none() {
            assert_eq!(unicode, ascii);
        }
        if let Some(domain) = &unicode {
            let name: &[u8] = domain.name().as_bytes();
            assert_eq!(Domain::parse(name).as_ref(), Ok(domain));
            assert!(domain.to_unicode().is_ok());
        }
        unicode.iter().chain(ascii.iter()).for_each(check_unicode);
    }
});

/// Gets the labels of the `name` that have the `xn--` prefix.
fn a_labels(name: &str) -> impl Iterator<Item = &str> {
    name.split('.').filter(|label| {
        let prefix: Option<&str> = label.get(..4);
        prefix.is_some_and(|prefix| prefix.eq_ignore_ascii_case("xn--"))
    })
}

/// Checks that the Unicode form of the `domain` parses back to the `domain`.
///
/// A Unicode form with a non-ASCII `xn--` label is skipped, since it is known not to parse back.
fn check_unicode(domain: &Domain) {
    if let Ok(unicode) = domain.to_unicode() {
        let known: bool = a_labels(&unicode).any(|label| !label.is_ascii());
        if !known {
            assert_eq!(Domain::parse_unicode(&unicode).as_ref(), Ok(domain));
        }
    }
}
