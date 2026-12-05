# Issues

This document lists the issues with code that already exists.

## Parse

- Decide if the `idna` fns reject an `xn--` label that decodes to another `xn--` label.
    - `xn--xn--bcher-k7a` is `xn--bôcher` in `to_unicode`, which `parse_unicode` then rejects.
    - UTS 46 says that a label must not begin with `xn--` once it is decoded.
    - The `idna` crate accepts it, so the check would be made in this crate.
    - The `idna` fuzz target skips this case.
