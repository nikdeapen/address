#![no_main]

use address::{SocketAddress, SocketAddressV4, SocketAddressV6};
use libfuzzer_sys::fuzz_target;
use std::net::{SocketAddrV4, SocketAddrV6};
use std::str::FromStr;

fuzz_target!(|data: &[u8]| {
    let v4: Option<SocketAddressV4> = SocketAddressV4::parse(data).ok();
    let expected: Option<SocketAddrV4> = std_parse(data);
    assert_eq!(v4.map(SocketAddressV4::to_std), expected);

    // The standard library accepts an IPv6 zone, which this crate rejects.
    let v6: Option<SocketAddressV6> = SocketAddressV6::parse(data).ok();
    let expected: Option<SocketAddrV6> = std_parse(data).filter(|_| !data.contains(&b'%'));
    assert_eq!(v6.map(SocketAddressV6::to_std), expected);

    let socket: Option<SocketAddress> = SocketAddress::parse(data).ok();
    let v4: Option<SocketAddress> = v4.map(SocketAddressV4::to_socket);
    let v6: Option<SocketAddress> = v6.map(SocketAddressV6::to_socket);
    assert_eq!(socket, v4.or(v6));

    if let Some(socket) = socket {
        let text: String = socket.to_string();
        assert_eq!(SocketAddress::parse(text.as_bytes()), Ok(socket));
    }
});

/// Parses the `data` with the standard library.
fn std_parse<T: FromStr>(data: &[u8]) -> Option<T> {
    std::str::from_utf8(data).ok()?.parse().ok()
}
