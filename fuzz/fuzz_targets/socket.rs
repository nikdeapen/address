#![no_main]

use address::{Error, SocketAddress, SocketAddressV4, SocketAddressV6};
use libfuzzer_sys::fuzz_target;
use std::net::{SocketAddrV4, SocketAddrV6};
use std::str::FromStr;

fuzz_target!(|data: &[u8]| {
    let v4: Result<SocketAddressV4, Error> = SocketAddressV4::parse(data);
    let expected: Option<SocketAddrV4> = std_parse(data);
    assert_eq!(v4.ok().map(SocketAddressV4::to_std), expected);

    // The standard library accepts an IPv6 zone, which this crate rejects.
    let v6: Result<SocketAddressV6, Error> = SocketAddressV6::parse(data);
    let expected: Option<SocketAddrV6> = std_parse(data).filter(|_| !data.contains(&b'%'));
    assert_eq!(v6.ok().map(SocketAddressV6::to_std), expected);

    let socket: Result<SocketAddress, Error> = SocketAddress::parse(data);
    let expected: Result<SocketAddress, Error> = if is_v6_form(data) {
        v6.map(SocketAddressV6::to_socket)
    } else {
        v4.map(SocketAddressV4::to_socket)
    };
    assert_eq!(socket, expected);

    if let Ok(socket) = socket {
        let text: String = socket.to_string();
        assert_eq!(SocketAddress::parse(text.as_bytes()), Ok(socket));
    }
});

/// Checks if the address before the port colon of the `data` is bracketed or has a colon.
///
/// Such an address takes the error of the IPv6 parser, & any other takes the IPv4 one.
fn is_v6_form(data: &[u8]) -> bool {
    let address: Option<&[u8]> = data.rsplitn(2, |c| *c == b':').nth(1);
    address.is_some_and(|address| address.starts_with(b"[") || address.contains(&b':'))
}

/// Parses the `data` with the standard library.
fn std_parse<T: FromStr>(data: &[u8]) -> Option<T> {
    std::str::from_utf8(data).ok()?.parse().ok()
}
