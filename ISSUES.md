# Issues

This document lists the issues with code that already exists.

## Addresses

- Decide if the conversion errors should implement `Error`.
    - `Result<T, Self>` & `TryFrom::Error = Host` cannot use `?` into `Box<dyn Error>`.

## Parse

- Decide if underscores & the trailing root dot stay rejected before 1.0.
    - `my_service:8080` is a common Docker name that cannot be parsed.
- Decide if an IPv6 zone is rejected or kept rather than dropped.
    - `[fe80::1%2]:80` & `[fe80::1%3]:80` parse as equal socket addresses.
    - The `From<SocketAddr>` & `From<SocketAddrV6>` impls drop the `scope_id` the same way.
- Resolve the `xn--a.example` asymmetry between `parse`, `parse_unicode`, & `to_unicode`.
    - `parse` accepts the name, but `parse_unicode` rejects it & `to_unicode` fails on it.
- Reduce the 8 `is_valid_*` fns to 4 by taking `impl AsRef<[u8]>`.

## Docs

- Add `# Errors` sections to the fallible public fns.
- Split the wrapped doc comments into bullets or paragraphs.
    - Most are in `parse/domain/validation.rs`.
