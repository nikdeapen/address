#![no_main]

use address::ParseError::{InvalidIPAddress, InvalidIPv4Address, InvalidIPv6Address};
use address::{IPAddress, IPv4Address, IPv6Address, ParseError};
use libfuzzer_sys::fuzz_target;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

fuzz_target!(|data: &[u8]| {
    let v4: Result<IPv4Address, ParseError> = IPv4Address::parse(data);
    let expected: Option<IPv4Address> = std_parse::<Ipv4Addr>(data).map(IPv4Address::from);
    assert_eq!(v4, expected.ok_or(InvalidIPv4Address));

    let v6: Result<IPv6Address, ParseError> = IPv6Address::parse(data);
    let expected: Option<IPv6Address> = std_parse::<Ipv6Addr>(data).map(IPv6Address::from);
    assert_eq!(v6, expected.ok_or(InvalidIPv6Address));

    let ip: Result<IPAddress, ParseError> = IPAddress::parse(data);
    let v4: Option<IPAddress> = v4.ok().map(IPv4Address::to_ip);
    let v6: Option<IPAddress> = v6.ok().map(IPv6Address::to_ip);
    assert_eq!(ip, v4.or(v6).ok_or(InvalidIPAddress));

    if let Ok(ip) = ip {
        let text: String = ip.to_string();
        assert_eq!(IPAddress::parse(text.as_bytes()), Ok(ip));
    }
});

/// Parses the `data` with the standard library.
fn std_parse<T: FromStr>(data: &[u8]) -> Option<T> {
    std::str::from_utf8(data).ok()?.parse().ok()
}
