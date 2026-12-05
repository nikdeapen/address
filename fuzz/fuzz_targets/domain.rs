#![no_main]

use address::{Domain, DomainRef};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let lowercase: bool = !data.iter().any(u8::is_ascii_uppercase);

    let label: bool = is_label(data);
    assert_eq!(Domain::is_valid_label_ignore_case(data), label);
    assert_eq!(Domain::is_valid_label(data), label && lowercase);

    let name: bool = is_name(data);
    assert_eq!(Domain::is_valid_name_ignore_case(data), name);
    assert_eq!(Domain::is_valid_name(data), name && lowercase);

    let domain: Option<Domain> = Domain::parse(data).ok();
    assert_eq!(domain.is_some(), name);
    assert_eq!(DomainRef::parse(data).is_ok(), name && lowercase);
    if let Some(domain) = domain {
        check_domain(data, &domain);
    }
});

/// Checks if the `label` follows the documented rules, accepting uppercase letters.
fn is_label(label: &[u8]) -> bool {
    (1..=Domain::MAX_LABEL_LEN).contains(&label.len())
        && !label.starts_with(b"-")
        && !label.ends_with(b"-")
        && label
            .iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

/// Checks if the `label` reads as a number: all digits, or `0x` followed by hex digits.
fn is_numeric(label: &[u8]) -> bool {
    match label {
        [b'0', b'x' | b'X', hex @ ..] => hex.iter().all(u8::is_ascii_hexdigit),
        _ => label.iter().all(u8::is_ascii_digit),
    }
}

/// Checks if the `name` follows the documented rules, accepting uppercase letters.
fn is_name(name: &[u8]) -> bool {
    let labels: Vec<&[u8]> = name.split(|c| *c == b'.').collect();
    (1..=Domain::MAX_NAME_LEN).contains(&name.len())
        && labels.iter().all(|label| is_label(label))
        && !labels.last().is_some_and(|label| is_numeric(label))
}

/// Checks the properties of the `domain` that was parsed from the `data`.
fn check_domain(data: &[u8], domain: &Domain) {
    let name: &[u8] = domain.name().as_bytes();
    assert_eq!(name, data.to_ascii_lowercase());
    assert_eq!(DomainRef::parse(name), Ok(domain.to_ref()));
    assert_eq!(domain.is_hostname(), !data.contains(&b'_'));

    let labels: Vec<&str> = domain.labels().collect();
    assert_eq!(labels.join("."), domain.name());
    assert!(labels.iter().all(Domain::is_valid_label));

    let mut reversed: Vec<&str> = domain.labels().rev().collect();
    reversed.reverse();
    assert_eq!(reversed, labels);
}
