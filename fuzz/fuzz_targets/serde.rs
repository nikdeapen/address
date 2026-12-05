#![no_main]

use address::{
    Authority, AuthorityRef, Domain, DomainRef, Endpoint, EndpointRef, Host, HostRef, IPAddress,
    IPv4Address, IPv6Address, SocketAddress, SocketAddressV4, SocketAddressV6,
};
use libfuzzer_sys::fuzz_target;
use serde::de::DeserializeOwned;
use serde::de::value::{
    BorrowedBytesDeserializer, BorrowedStrDeserializer, BytesDeserializer, Error as ValueError,
    StrDeserializer, StringDeserializer,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt::Debug;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddrV4, SocketAddrV6};

fuzz_target!(|data: &[u8]| {
    check_owned::<IPAddress>(data, ip);
    check_owned::<IPv4Address>(data, text);
    check_owned::<IPv6Address>(data, text);
    check_owned::<SocketAddress>(data, text);
    check_owned::<SocketAddressV4>(data, text);
    check_owned::<SocketAddressV6>(data, text);
    check_owned::<Domain>(data, text);
    check_owned::<Endpoint>(data, text);
    check_owned::<Host>(data, text);
    check_owned::<Authority>(data, text);

    check_ref::<DomainRef>(data);
    check_ref::<EndpointRef>(data);
    check_ref::<HostRef>(data);
    check_ref::<AuthorityRef>(data);

    check_binary_std::<IPv4Address, Ipv4Addr>(data);
    check_binary_std::<IPv6Address, Ipv6Addr>(data);
    check_binary_std::<SocketAddressV4, SocketAddrV4>(data);
    check_binary_std::<SocketAddressV6, SocketAddrV6>(data);
    check_binary_ip(data);
    check_buffered_ip(data);

    check_binary_string::<Domain>(data);
    check_binary_string::<DomainRef>(data);
    check_binary_string::<Endpoint>(data);
    check_binary_string::<EndpointRef>(data);
    check_binary_string::<Host>(data);
    check_binary_string::<HostRef>(data);
    check_binary_string::<Authority>(data);
    check_binary_string::<AuthorityRef>(data);
});

/// Reads a value from the `deserializer`.
fn read<'de, T, D>(deserializer: D) -> Option<T>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).ok()
}

/// Reads the `data` as a string by the rules of `parse`.
fn text<T>(data: &[u8]) -> Option<T>
where
    T: for<'a> TryFrom<&'a str>,
{
    let text: &str = std::str::from_utf8(data).ok()?;
    T::try_from(text).ok()
}

/// Checks that the owned type `T` reads the `data` as a string by the rules of `parse`.
///
/// - The `data` is read as a borrowed string & as an owned string.
/// - The `data` is read as bytes by the rules of the `bytes` fn.
fn check_owned<T>(data: &[u8], bytes: fn(&[u8]) -> Option<T>)
where
    T: for<'a> TryFrom<&'a str> + DeserializeOwned + Serialize + PartialEq + Debug,
{
    let expected: Option<T> = text(data);

    assert_eq!(
        read(BytesDeserializer::<ValueError>::new(data)),
        bytes(data)
    );
    if let Ok(text) = std::str::from_utf8(data) {
        assert_eq!(read(StrDeserializer::<ValueError>::new(text)), expected);
        let text: String = String::from(text);
        assert_eq!(read(StringDeserializer::<ValueError>::new(text)), expected);
    }
    if let Some(value) = expected {
        check_round_trip(value);
    }
}

/// Checks that the `value` is read back from the JSON & the postcard forms that it is written in.
fn check_round_trip<T>(value: T)
where
    T: DeserializeOwned + Serialize + PartialEq + Debug,
{
    let json: Option<String> = serde_json::to_string(&value).ok();
    let result: Option<T> = json.and_then(|json| serde_json::from_str(&json).ok());
    assert_eq!(result.as_ref(), Some(&value));

    let bytes: Option<Vec<u8>> = postcard::to_allocvec(&value).ok();
    let result: Option<T> = bytes.and_then(|bytes| postcard::from_bytes(&bytes).ok());
    assert_eq!(result.as_ref(), Some(&value));
}

/// Checks that the reference type `T` reads the `data` as a string by the rules of `parse`.
///
/// The `data` must be borrowed from the input, so it is an error when it is not.
fn check_ref<'de, T>(data: &'de [u8])
where
    T: TryFrom<&'de str> + Deserialize<'de> + PartialEq + Debug,
{
    let text: Option<&str> = std::str::from_utf8(data).ok();
    let expected: Option<T> = text.and_then(|text| T::try_from(text).ok());

    let borrowed: BorrowedBytesDeserializer<ValueError> = BorrowedBytesDeserializer::new(data);
    assert_eq!(read(borrowed), expected);
    assert_eq!(
        read::<T, _>(BytesDeserializer::<ValueError>::new(data)),
        None
    );
    if let Some(text) = text {
        let borrowed: BorrowedStrDeserializer<ValueError> = BorrowedStrDeserializer::new(text);
        assert_eq!(read(borrowed), expected);
        assert_eq!(read::<T, _>(StrDeserializer::<ValueError>::new(text)), None);
    }
}

/// Checks that the type `T` reads the postcard `data` as its standard library type `S` does.
fn check_binary_std<T, S>(data: &[u8])
where
    T: DeserializeOwned,
    S: From<T> + DeserializeOwned + PartialEq + Debug,
{
    let value: Option<T> = postcard::from_bytes(data).ok();
    let expected: Option<S> = postcard::from_bytes(data).ok();
    assert_eq!(value.map(S::from), expected);
}

/// Checks that the postcard `data` is read as an [IPAddress] by the length of its byte string.
///
/// A [SocketAddress] is read as the byte string of its IP address & its port.
fn check_binary_ip(data: &[u8]) {
    let bytes: Option<&[u8]> = postcard::from_bytes(data).ok();
    assert_eq!(postcard::from_bytes(data).ok(), bytes.and_then(ip));

    let socket: Option<(&[u8], u16)> = postcard::from_bytes(data).ok();
    let expected: Option<SocketAddress> =
        socket.and_then(|(bytes, port)| ip(bytes).map(|address| address.to_socket(port)));
    assert_eq!(postcard::from_bytes(data).ok(), expected);
}

/// A container that buffers its input, which reports a human-readable format to the value.
#[derive(PartialEq, Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum Buffered {
    /// The buffered value.
    Value(IPAddress),
}

/// Checks that the [IPAddress] of the `data` is read back from a container that buffers its input.
///
/// The format is CBOR, so the address is written in its binary form.
fn check_buffered_ip(data: &[u8]) {
    let addresses: [Option<IPAddress>; 2] = [ip(data), text(data)];
    for address in addresses.into_iter().flatten() {
        let mut bytes: Vec<u8> = Vec::default();
        let written: bool = ciborium::into_writer(&Buffered::Value(address), &mut bytes).is_ok();
        let result: Option<Buffered> = ciborium::from_reader(bytes.as_slice()).ok();
        assert!(written);
        assert_eq!(result, Some(Buffered::Value(address)));
    }
}

/// Converts the `bytes` to an [IPAddress], which has 4 or 16 of them.
fn ip(bytes: &[u8]) -> Option<IPAddress> {
    let v4: Option<[u8; 4]> = bytes.try_into().ok();
    let v6: Option<[u8; 16]> = bytes.try_into().ok();
    let v4: Option<IPAddress> = v4.map(|address| IPv4Address::new(address).to_ip());
    v4.or(v6.map(|address| IPv6Address::new(address).to_ip()))
}

/// Checks that the type `T` reads the string of the postcard `data` by the rules of `parse`.
fn check_binary_string<'de, T>(data: &'de [u8])
where
    T: TryFrom<&'de str> + Deserialize<'de> + PartialEq + Debug,
{
    let text: Option<&str> = postcard::from_bytes(data).ok();
    let expected: Option<T> = text.and_then(|text| T::try_from(text).ok());
    assert_eq!(postcard::from_bytes(data).ok(), expected);
}
