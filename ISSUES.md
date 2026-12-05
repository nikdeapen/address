# Issues

This document lists the issues with code that already exists.

## Project

- Decide if `[resolve]` joins the commit tags in `CONTRIBUTING.md`.
    - The commit of the `ToSocketAddrs` impls used it, but the list does not have it.
- Fix the unresolved links in the docs that are built without the `alloc` feature.
    - The docs of the `Ref` types link to the owned types.
- Make the unit tests compile without the `alloc` feature.
    - The tests of the `Ref` types use the owned types, so `cargo test --no-default-features` fails.
- Decide if the `ToSocketAddrs` tests that resolve `localhost` are ignored by default.
    - They fail on a machine where the system resolver has no `localhost`.
- Remove the doc comments on non-public fns that repeat the name & the type.
    - The `new` fns of `InvalidAddressError` & `InvalidConversionError` have them.
    - The private `parse_string` fns of the owned types have them.

## Addresses

- Fix the wrapped doc comment on `IPv4Address::to_v6_compatible`.

## Parse

- Document that a final label of a bare `0x` is rejected.
    - The docs of `DomainRef::is_valid_name` only mention `0x` followed by hex digits.

## Serde

- Fix the `IPAddress` `Deserialize` impl reading its binary form as text in a buffered container.
    - A `flatten` or untagged container buffers the value & reports a human-readable format.
    - The bytes of `49.58.58.49` spell `1::1`, so a CBOR round trip returns the wrong address.
    - The other binary forms fail to read there, as the `std` types do.
