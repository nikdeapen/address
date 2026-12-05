# Issues

This document lists the issues with code that already exists.

## Parse

- Resolve the `xn--a.example` asymmetry between `parse`, `parse_unicode`, & `to_unicode`.
    - `parse` accepts the name, but `parse_unicode` rejects it & `to_unicode` fails on it.
