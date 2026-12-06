# Changelog

## Unreleased

### Breaking Changes: API

- Merged `ParseError` & `ConversionError` into `Error`, so `?` works across parsing & conversion.
    - The variants & their messages are unchanged.
- Merged `InvalidAddressError` & `InvalidConversionError` into `ValueError`.

### Other Changes

- Documented that `SocketAddress::to_std_with` ignores the `flow_info` & `scope_id` of an IPv4
  address.

## 0.28.0

### Breaking Changes: Parsing

- The `serde` impl of `IPAddress` reads a byte string as its 4 or 16 address bytes in every format,
  never as text:
    - A container that buffers its input, like a `flatten` or untagged one, had a binary
      `IPAddress` read as text, so `49.58.58.49` in CBOR was read back as `1::1`.
    - A byte string of UTF-8 text is no longer accepted as an `IPAddress`.

### Added

- Added the IP address predicates that mirror the standard library:
    - `IPAddress`: `is_unspecified`, `is_loopback`, & `is_multicast`.
    - `IPv4Address`: `is_unspecified`, `is_loopback`, `is_private`, `is_link_local`, `is_multicast`,
      `is_broadcast`, & `is_documentation`.
    - `IPv6Address`: `is_unspecified`, `is_loopback`, `is_unique_local`, `is_unicast_link_local`, &
      `is_multicast`.
- Added `IPAddress::to_canonical` & `IPv6Address::to_canonical` to convert an IPv4-mapped IPv6
  address to its IPv4 address.
- Added `parse_unicode` & `to_unicode` to `Host`, `Endpoint`, & `Authority` with the `idna` feature.
  Their `Ref` types have `to_unicode`.
- Added the `std::net::ToSocketAddrs` impls for the socket address, endpoint, & authority types with
  the `std` feature, so they can be passed to fns like `TcpStream::connect`.
- Added support for building without the `alloc` feature, so `default-features = false` builds:
    - The IP address, socket address, & `Ref` types build without it, as do their `serde` impls.
    - The owned types, the fns that return them, `InvalidAddressError`, & `InvalidConversionError`
      need it.
    - The `idna` feature turns it on.
- Added the validation fns & the length constants of `Domain` to `DomainRef`: `is_valid_label`,
  `is_valid_label_ignore_case`, `is_valid_name`, `is_valid_name_ignore_case`, `MAX_LABEL_LEN`, &
  `MAX_NAME_LEN`.

### Other Changes

- Made `DomainRef::new_unchecked`, the `to_ref` fns, `Endpoint::domain`, `Authority::host`, &
  `Domain::is_hostname` `const`.
- Documented that a domain name whose final label is a bare `0x` is rejected.

## 0.27.0

### Breaking Changes: Parsing

- An `xn--` label that decodes to another `xn--` label is invalid in the `idna` fns, by the
  [UTS 46](https://www.unicode.org/reports/tr46/#Validity_Criteria) rules:
    - `Domain::parse_unicode` rejects it, so `xn--xn--bcher-k7a` is an `InvalidDomain` error.
    - `to_unicode` returns a `NotUnicode` error for it. `Domain::parse` still accepts the name.

## 0.26.0

### Breaking Changes: API

- Renamed `IPv6Address::to_v4` to `to_v4_compatible`. It no longer converts an IPv4-mapped address,
  which is left to `to_v4_mapped`.

### Other Changes

- Documented the minimum Rust version policy.

## 0.25.0

### Breaking Changes: Parsing

- Underscores are accepted in domain names, so `my_service` & `_sip._tcp.example.com` are valid.
- A domain name whose final label is `0x` followed by hex digits is rejected, so `127.0.0.0x1` is
  not a domain. Resolvers read such a label as an IPv4 number.
- An IPv6 zone is rejected instead of dropped, so `[fe80::1%1]:80` is an `InvalidIPv6Address`
  error. The `serde` impls fail to read such text.
- Parsing a `SocketAddress` returns the error of the IPv4 or the IPv6 socket address parser.

### Breaking Changes: API

- Renamed the conversions that consume an owned `Domain`, `Endpoint`, `Host`, or `Authority` from
  `to_*` to `into_*`, like `Host::into_domain` & `Authority::into_socket`.
- Changed the errors of the fallible conversions, which were the unconverted address:
    - `Host::into_domain`, `Host::into_ip`, `Authority::into_endpoint`, & `Authority::into_socket`
      return the new `InvalidConversionError`, which holds the unconverted address.
    - The other fallible conversions return the new `ConversionError`.
    - The `TryFrom` impls between the address types have the same errors.
- Changed `to_unicode` to return `ConversionError::NotUnicode` instead of
  `ParseError::InvalidDomain`.
- Removed `ParseError::InvalidSocketAddress`.
- Removed the `From<u32>` & `From<u128>` impls of `IPAddress`. `IPv4Address` & `IPv6Address` keep
  theirs.
- Removed the `Domain::is_valid_*_str` fns. The `is_valid_label`, `is_valid_label_ignore_case`,
  `is_valid_name`, & `is_valid_name_ignore_case` fns take either bytes or a `str`.
- A build with `default-features = false` needs the `alloc` feature.
- Raised the minimum `serde` version to 1.0.121.

### Added

- Added `no_std` support with the `std` & `alloc` features. The `std` feature is on by default.
- Added `DomainRef::from_static`, a `const` constructor that panics on an invalid name.
- Added `Domain::is_hostname` & `DomainRef::is_hostname` to check for a name without underscores.

### Other Changes

- Added doc examples & the `serde` wire contract to the crate docs.
- Documented that `Domain::parse` does not decode `xn--` labels.

## 0.24.0 & Earlier

- These releases predate this file. Their changes are in the git history.
