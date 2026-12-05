#![no_main]

use address::{Authority, Domain, Endpoint, Host, InvalidAddressError, ParseError};
use libfuzzer_sys::fuzz_target;
use std::fmt::Debug;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        check(text, Domain::parse(data));
        check(text, Endpoint::parse(data));
        check(text, Host::parse(data));
        check(text, Authority::parse(data));
    }
});

/// Checks that parsing the `text` as a [String] agrees with the `parsed` bytes.
///
/// The error must return the unmodified `text`.
fn check<T>(text: &str, parsed: Result<T, ParseError>)
where
    T: TryFrom<String, Error = InvalidAddressError<String>> + PartialEq + Debug,
{
    let result: Result<T, (ParseError, String)> =
        T::try_from(String::from(text)).map_err(|error| (error.error(), error.into_value()));
    assert_eq!(result, parsed.map_err(|error| (error, String::from(text))));
}
