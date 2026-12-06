# Contributing

## Pull Requests

- Each pull request is one coherent change.
- The build workflow must pass.

## Commits

A commit message is a tag & one sentence, with no description.

```text
[domain] Added support for IDNs.
```

The tag is the area of the change, like `[ip]`, `[parse]` or `[serde]`. It is `[cargo]` for the
project outside of `src/` & `[*]` for a change across many areas.

## Fuzzing

The `fuzz` directory has the `cargo fuzz` targets. They need nightly Rust.

```sh
cargo +nightly fuzz run authority -- -dict=fuzz/address.dict
```
