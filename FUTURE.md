# Future

This document lists the planned work that is not started yet.

## Project

- Add a `cargo semver-checks` CI job after 1.0.

## Addresses

- Add async DNS support after 1.0.

## Parse

- Modify the IP `parse` fns with `as_ascii()` or std's `parse_ascii`.
    - This is blocked on rust#110998 or rust#101035.
