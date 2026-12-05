# Issues

This document lists the issues with code that already exists.

## Project

- Fix the `Cargo.toml` table order, key order & description.
    - The `[features]` table goes before the dependencies.
    - The `rust-version` key goes after `license`.
    - The description starts with `This library`.
- Add the `no-std` category to `Cargo.toml`.
- Decide if `NOTES.md` is excluded from the package like the other root documents.
- Document the MSRV policy.

## Addresses

- Rename `IPv6Address::to_v4`, since `IPAddress::to_v4` means something else.
    - `IPAddress::to_v4` checks the variant, so `::ffff:1.2.3.4` is an error.
    - `IPv6Address::to_v4` converts the embedded address, so `::1` is `0.0.0.1`.
    - `IPv4Address` already uses the explicit `to_v6_compatible` & `to_v6_mapped`.

## Parse

- Move `#[non_exhaustive]` above the derives on `ParseError`.
