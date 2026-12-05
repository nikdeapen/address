#![no_main]

use address::{
    Authority, ConversionError, Domain, Endpoint, Host, IPAddress, ParseError, SocketAddress,
};
use libfuzzer_sys::fuzz_target;
use std::fmt::Debug;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let ascii: bool = text.is_ascii() && a_labels(text).next().is_none();
        check_domain(text, ascii);
        check_endpoint(text, ascii);
        check_host(text, ascii);
        check_authority(text, ascii);
    }
});

/// Gets the labels of the `name` that have the `xn--` prefix.
fn a_labels(name: &str) -> impl Iterator<Item = &str> {
    name.split('.').filter(|label| {
        let prefix: Option<&str> = label.get(..4);
        prefix.is_some_and(|prefix| prefix.eq_ignore_ascii_case("xn--"))
    })
}

/// A fn that converts an address to its Unicode form.
type ToUnicode<T> = fn(&T) -> Result<String, ConversionError>;

/// A fn that parses an address from its Unicode form.
type ParseUnicode<T> = fn(&str) -> Result<T, ParseError>;

/// Checks the `unicode` & the `ascii` address that were parsed from the same text.
///
/// - The addresses must be equal if the text `is_ascii` with no `xn--` labels.
/// - The `unicode` address must have a Unicode form.
/// - The Unicode form of either address must parse back to the address.
fn check<T>(
    unicode: Option<T>,
    ascii: Option<T>,
    is_ascii: bool,
    to: ToUnicode<T>,
    parse: ParseUnicode<T>,
) where
    T: PartialEq + Debug,
{
    if is_ascii {
        assert_eq!(unicode, ascii);
    }
    if let Some(address) = &unicode {
        assert!(to(address).is_ok());
    }
    for address in unicode.iter().chain(ascii.iter()) {
        if let Ok(text) = to(address) {
            assert_eq!(parse(&text).as_ref(), Ok(address));
        }
    }
}

/// Checks the [Domain] that is parsed from the Unicode `text`.
fn check_domain(text: &str, ascii: bool) {
    let unicode: Option<Domain> = Domain::parse_unicode(text).ok();
    if let Some(domain) = &unicode {
        let name: &[u8] = domain.name().as_bytes();
        assert_eq!(Domain::parse(name).as_ref(), Ok(domain));
    }

    let parsed: Option<Domain> = Domain::parse(text.as_bytes()).ok();
    check(
        unicode,
        parsed,
        ascii,
        Domain::to_unicode,
        Domain::parse_unicode,
    );
}

/// Checks that an [Endpoint] is parsed as a Unicode domain, a colon & a decimal port.
fn check_endpoint(text: &str, ascii: bool) {
    let unicode: Option<Endpoint> = Endpoint::parse_unicode(text).ok();
    assert_eq!(unicode, endpoint(text));

    let parsed: Option<Endpoint> = Endpoint::parse(text.as_bytes()).ok();
    check(
        unicode,
        parsed,
        ascii,
        Endpoint::to_unicode,
        Endpoint::parse_unicode,
    );
}

/// Parses the `text` by the documented rules: a Unicode domain, a colon & a decimal port.
fn endpoint(text: &str) -> Option<Endpoint> {
    let (name, port): (&str, &str) = text.rsplit_once(':')?;
    let digits: bool = !port.is_empty() && port.bytes().all(|c| c.is_ascii_digit());
    let port: u16 = port.parse().ok().filter(|_| digits)?;
    Some(Domain::parse_unicode(name).ok()?.into_endpoint(port))
}

/// Checks that a [Host] is parsed as an ASCII IP address or a Unicode domain.
fn check_host(text: &str, ascii: bool) {
    let ip: Option<Host> = IPAddress::parse(text.as_bytes())
        .ok()
        .map(IPAddress::to_host);
    let domain: Option<Host> = Domain::parse_unicode(text).ok().map(Domain::into_host);
    assert!(ip.is_none() || domain.is_none());

    let unicode: Option<Host> = Host::parse_unicode(text).ok();
    assert_eq!(unicode, ip.or(domain));

    let parsed: Option<Host> = Host::parse(text.as_bytes()).ok();
    check(
        unicode,
        parsed,
        ascii,
        Host::to_unicode,
        Host::parse_unicode,
    );
}

/// Checks that an [Authority] is parsed as an ASCII socket address or a Unicode endpoint.
fn check_authority(text: &str, ascii: bool) {
    let socket: Option<SocketAddress> = SocketAddress::parse(text.as_bytes()).ok();
    let socket: Option<Authority> = socket.map(SocketAddress::to_authority);
    let endpoint: Option<Authority> = endpoint(text).map(Endpoint::into_authority);
    assert!(socket.is_none() || endpoint.is_none());

    let unicode: Option<Authority> = Authority::parse_unicode(text).ok();
    assert_eq!(unicode, socket.or(endpoint));

    let parsed: Option<Authority> = Authority::parse(text.as_bytes()).ok();
    check(
        unicode,
        parsed,
        ascii,
        Authority::to_unicode,
        Authority::parse_unicode,
    );
}
