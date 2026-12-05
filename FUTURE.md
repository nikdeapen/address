# Future

This document lists the planned work that is not started yet.

## Project

- Add support for building without the `alloc` feature.
    - The owned types & the fns that return them would be gated behind `alloc`.
    - The `Ref` types use the validation fns on `Domain`, which need a home without `alloc`.
- Add a `cargo semver-checks` CI job after 1.0.

## Addresses

- Add `idna` support to the `Host`, `Endpoint`, and `Authority` types.
- Add DNS support via implementing `std::net::ToSocketAddrs` as well as async support.

## Parse

- Modify the IP `parse` fns with `as_ascii()` or std's `parse_ascii`.
    - This is blocked on rust#110998 or rust#101035.
