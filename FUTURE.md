# Future

This document lists the planned work that is not started yet.

## Project

- Add support for `no_std` + `alloc`.
    - Decide the feature layout before 1.0.
    - Gating existing items behind a new feature after 1.0 is a breaking change.
    - The only std-only use found is `std::io::Write` in `display/endpoint.rs`.
- Add `cargo fuzz` targets for the `parse` fns.
- Add a CI job that tests with the minimal dependency versions.
- Add a `cargo semver-checks` CI job after 1.0.
- Add a `CHANGELOG.md` file.
- Tag the releases in git.

## Addresses

- Add `IPAddress::to_canonical` & `IPv6Address::to_canonical` to mirror `std`.
- Add the IP predicates that mirror `std`. (`is_loopback`, `is_private`, ...)
- Add `idna` support to the `Host`, `Endpoint`, and `Authority` types.
- Add DNS support via implementing `std::net::ToSocketAddrs` as well as async support.

## Parse

- Modify the IP `parse` fns with `as_ascii()` or std's `parse_ascii`.
    - This is blocked on rust#110998 or rust#101035.
