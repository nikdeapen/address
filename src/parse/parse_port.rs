use crate::Error;
use crate::Error::InvalidPort;

/// Parses the port from the `text`, returning `(text_before_port_colon, port)`.
///
/// # Notes
/// - The port must be decimal digits only, with no sign.
/// - Leading zeros are allowed, matching the standard library.
///
/// # Examples
/// - `localhost:80` -> `Ok(("localhost", 80))`
/// - `:80`          -> `Ok(("", 80))`
/// - `:080`         -> `Ok(("", 80))`
/// - `:0`           -> `Ok(("", 0))`
/// - `:8x`          -> `Err(InvalidPort)`
/// - `:+80`         -> `Err(InvalidPort)`
/// - `80`           -> `Err(InvalidPort)`
pub(crate) fn parse_port(text: &[u8]) -> Result<(&[u8], u16), Error> {
    let colon: usize = text.iter().rposition(|c| *c == b':').ok_or(InvalidPort)?;
    let port: u16 = parse_digits(&text[colon + 1..])
        .and_then(|port| u16::try_from(port).ok())
        .ok_or(InvalidPort)?;
    Ok((&text[..colon], port))
}

/// Parses the port from the Unicode `text`, returning `(text_before_port_colon, port)`.
///
/// See [`parse_port`] for the rules.
#[cfg(feature = "idna")]
pub(crate) fn parse_port_str(text: &str) -> Result<(&str, u16), Error> {
    let (before, port): (&[u8], u16) = parse_port(text.as_bytes())?;
    let (before, _): (&str, &str) = text.split_at(before.len());
    Ok((before, port))
}

/// Parses the unsigned decimal `text`.
///
/// # Notes
/// - The `text` must be decimal digits only, with no sign.
/// - Leading zeros are allowed.
fn parse_digits(text: &[u8]) -> Option<u32> {
    if text.is_empty() {
        return None;
    }
    let mut value: u32 = 0;
    for c in text {
        if !c.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u32::from(c - b'0'))?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::parse_digits;
    use crate::Error::InvalidPort;
    use crate::{Error, parse_port};

    type TestCase<'a> = (&'a str, Result<(&'a str, u16), Error>);

    #[test]
    fn ports() {
        let test_cases: &[TestCase] = &[
            ("", Err(InvalidPort)),
            ("80", Err(InvalidPort)),
            (":", Err(InvalidPort)),
            ("localhost:80", Ok(("localhost", 80))),
            (":80", Ok(("", 80))),
            (":0", Ok(("", 0))),
            (":8x", Err(InvalidPort)),
            (":+80", Err(InvalidPort)),
            (":-80", Err(InvalidPort)),
            (":080", Ok(("", 80))),
            (":00", Ok(("", 0))),
            (":00080", Ok(("", 80))),
            (":65535", Ok(("", 65535))),
            (":065535", Ok(("", 65535))),
            (":65536", Err(InvalidPort)),
            (":99999", Err(InvalidPort)),
            (":18446744073709551616", Err(InvalidPort)),
            ("a:b:80", Ok(("a:b", 80))),
            ("[::1]:80", Ok(("[::1]", 80))),
        ];

        for (input, expected) in test_cases {
            let result: Result<(&[u8], u16), Error> = parse_port(input.as_bytes());
            let expected: Result<(&[u8], u16), Error> = match expected {
                Ok((s, port)) => Ok((s.as_bytes(), *port)),
                Err(error) => Err(*error),
            };
            assert_eq!(result, expected, "input={input}");
        }
    }

    #[test]
    fn non_utf8_ports() {
        let test_cases: &[&[u8]] = &[b":\xFF", b":8\xFF", b"localhost:\xFF", b":\xC3\xA9"];

        for input in test_cases {
            let result: Result<(&[u8], u16), Error> = parse_port(input);
            assert_eq!(result, Err(InvalidPort), "input={input:?}");
        }
    }

    #[cfg(feature = "idna")]
    #[test]
    fn ports_str() {
        let test_cases: &[TestCase] = &[
            ("localhost:80", Ok(("localhost", 80))),
            ("bücher.example:443", Ok(("bücher.example", 443))),
            ("ü:ü:80", Ok(("ü:ü", 80))),
            (":80", Ok(("", 80))),
            ("", Err(InvalidPort)),
            ("ü", Err(InvalidPort)),
            ("ü:", Err(InvalidPort)),
            ("ü:８０", Err(InvalidPort)),
            ("ü：80", Err(InvalidPort)),
        ];

        for (input, expected) in test_cases {
            let result: Result<(&str, u16), Error> = crate::parse_port_str(input);
            assert_eq!(result, *expected, "input={input}");
        }
    }

    #[test]
    fn digits() {
        let test_cases: &[(&[u8], Option<u32>)] = &[
            (b"", None),
            (b"0", Some(0)),
            (b"00", Some(0)),
            (b"80", Some(80)),
            (b"080", Some(80)),
            (b"4294967295", Some(4_294_967_295)),
            (b"4294967296", None),
            (b"00000000000000000000080", Some(80)),
            (b"+1", None),
            (b"-1", None),
            (b" 1", None),
            (b"1 ", None),
            (b"1x", None),
            (b"\xFF", None),
        ];

        for (input, expected) in test_cases {
            let result: Option<u32> = parse_digits(input);
            assert_eq!(result, *expected, "input={input:?}");
        }
    }
}
