use crate::{IPAddress, IPv4Address, IPv6Address};
use core::fmt::Formatter;
use core::str::FromStr;
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

impl Serialize for IPAddress {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if serializer.is_human_readable() {
            serializer.collect_str(self)
        } else {
            serializer.serialize_bytes(self.address())
        }
    }
}

/// A serde visitor that reads an [IPAddress] from its 4 or 16 bytes.
struct IPAddressBytesVisitor;

impl<'de> Visitor<'de> for IPAddressBytesVisitor {
    type Value = IPAddress;

    fn expecting(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.write_str("a 4 or 16 byte IP address")
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: Error,
    {
        if let Ok(address) = <[u8; 4]>::try_from(v) {
            Ok(IPv4Address::new(address).to_ip())
        } else if let Ok(address) = <[u8; 16]>::try_from(v) {
            Ok(IPv6Address::new(address).to_ip())
        } else {
            Err(E::invalid_length(v.len(), &self))
        }
    }
}

/// A serde visitor that reads an [IPAddress] from its string or from its 4 or 16 bytes.
///
/// # Notes
/// - A byte string is the binary form & never text, since 4 or 16 bytes can spell an address.
///     - The bytes of `49.58.58.49` spell `1::1`.
/// - A container that buffers its input reports a human-readable format for a binary one.
///     - The `flatten` & `untagged` attributes of `serde` make such containers.
struct IPAddressStrVisitor;

impl<'de> Visitor<'de> for IPAddressStrVisitor {
    type Value = IPAddress;

    fn expecting(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.write_str("an IP address string")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        IPAddress::from_str(v).map_err(E::custom)
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: Error,
    {
        IPAddressBytesVisitor.visit_bytes(v)
    }
}

/// A byte string is read as the 4 or 16 address bytes in every format, never as text.
impl<'de> Deserialize<'de> for IPAddress {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            deserializer.deserialize_str(IPAddressStrVisitor)
        } else {
            deserializer.deserialize_bytes(IPAddressBytesVisitor)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IPAddressBytesVisitor;
    use crate::serde::test_util::{assert_json, assert_postcard};
    use crate::{IPAddress, IPv4Address, IPv6Address};
    use serde::de::IntoDeserializer;
    use serde::de::value::{
        BorrowedBytesDeserializer, BytesDeserializer, Error as ValueError, StrDeserializer,
    };
    use serde::{Deserialize, Deserializer};
    use std::net::IpAddr;

    #[test]
    fn json() {
        assert_json(IPv4Address::LOCALHOST.to_ip(), "\"127.0.0.1\"");
        assert_json(IPv6Address::LOCALHOST.to_ip(), "\"::1\"");
        assert_json(IPv4Address::BROADCAST.to_ip(), "\"255.255.255.255\"");
    }

    #[test]
    fn postcard() {
        let bytes: Vec<u8> = assert_postcard(IPv4Address::LOCALHOST.to_ip());
        assert_eq!(bytes.len(), 5, "a length prefix plus 4 address bytes");

        let bytes: Vec<u8> = assert_postcard(IPv6Address::LOCALHOST.to_ip());
        assert_eq!(bytes.len(), 17, "a length prefix plus 16 address bytes");
    }

    #[test]
    fn diverges_from_std() {
        let ip: IPAddress = IPv4Address::LOCALHOST.to_ip();
        let bytes: Vec<u8> = assert_postcard(ip);
        let std_bytes: Vec<u8> = postcard::to_allocvec(&ip.to_std()).unwrap();
        assert_ne!(bytes, std_bytes);
        assert!(postcard::from_bytes::<IpAddr>(&bytes).is_err());
        assert!(postcard::from_bytes::<IPAddress>(&std_bytes).is_err());
    }

    #[test]
    fn invalid_length() {
        let test_cases: &[&[u8]] = &[&[0], &[3, 1, 2, 3], &[5, 1, 2, 3, 4, 5]];

        for bytes in test_cases {
            let result: Result<IPAddress, postcard::Error> = postcard::from_bytes(bytes);
            assert!(result.is_err(), "bytes={:?}", bytes);
        }
    }

    #[test]
    fn visit_bytes() {
        let deserializer: BytesDeserializer<ValueError> = BytesDeserializer::new(&[127, 0, 0, 1]);
        let result: IPAddress = deserializer
            .deserialize_bytes(IPAddressBytesVisitor)
            .unwrap();
        assert_eq!(result, IPv4Address::LOCALHOST.to_ip());

        let bytes: [u8; 16] = IPv6Address::LOCALHOST.address();
        let deserializer: BytesDeserializer<ValueError> = BytesDeserializer::new(&bytes);
        let result: IPAddress = deserializer
            .deserialize_bytes(IPAddressBytesVisitor)
            .unwrap();
        assert_eq!(result, IPv6Address::LOCALHOST.to_ip());

        let deserializer: BytesDeserializer<ValueError> = BytesDeserializer::new(&[127, 0, 0]);
        let error: String = deserializer
            .deserialize_bytes(IPAddressBytesVisitor)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("a 4 or 16 byte IP address"),
            "error={}",
            error
        );
    }

    #[test]
    fn bytes_are_binary() {
        let text_v6: [u8; 16] = *b"1:2:3:4:5:6:7:89";
        let test_cases: &[(&[u8], Option<IPAddress>)] = &[
            (&[127, 0, 0, 1], Some(IPv4Address::LOCALHOST.to_ip())),
            (b"1::1", Some(IPv4Address::new([49, 58, 58, 49]).to_ip())),
            (&text_v6, Some(IPv6Address::new(text_v6).to_ip())),
            (b"", None),
            (b"::1", None),
            (b"127.0.0.1", None),
        ];

        for (bytes, expected) in test_cases {
            let deserializer: BytesDeserializer<ValueError> = BytesDeserializer::new(bytes);
            let result: Option<IPAddress> = IPAddress::deserialize(deserializer).ok();
            assert_eq!(result, *expected, "bytes={:?}", bytes);

            let deserializer: BorrowedBytesDeserializer<ValueError> =
                BorrowedBytesDeserializer::new(bytes);
            let result: Option<IPAddress> = IPAddress::deserialize(deserializer).ok();
            assert_eq!(result, *expected, "borrowed bytes={:?}", bytes);
        }
    }

    #[test]
    fn strings_are_text() {
        let text_v6: IPAddress =
            IPv6Address::new([0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]).to_ip();
        let test_cases: &[(&str, Option<IPAddress>)] = &[
            ("127.0.0.1", Some(IPv4Address::LOCALHOST.to_ip())),
            ("1::1", Some(text_v6)),
            ("", None),
            ("localhost", None),
        ];

        for (text, expected) in test_cases {
            let deserializer: StrDeserializer<ValueError> = (*text).into_deserializer();
            let result: Option<IPAddress> = IPAddress::deserialize(deserializer).ok();
            assert_eq!(result, *expected, "text={}", text);
        }
    }

    #[test]
    fn error_messages() {
        let deserializer: BytesDeserializer<ValueError> = BytesDeserializer::new(b"127.0.0.1");
        let error: String = IPAddress::deserialize(deserializer)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("a 4 or 16 byte IP address"),
            "error={}",
            error
        );

        let error: String = serde_json::from_str::<IPAddress>("42")
            .unwrap_err()
            .to_string();
        assert!(error.contains("an IP address string"), "error={}", error);
    }

    #[test]
    fn matches_std_json() {
        let test_cases: &[IPAddress] = &[
            IPv4Address::LOCALHOST.to_ip(),
            IPv4Address::BROADCAST.to_ip(),
            IPv6Address::LOCALHOST.to_ip(),
            IPv4Address::LOCALHOST.to_v6_mapped().to_ip(),
        ];

        for ip in test_cases {
            let json: String = serde_json::to_string(ip).unwrap();
            let std_json: String = serde_json::to_string(&ip.to_std()).unwrap();
            assert_eq!(json, std_json, "ip={}", ip);

            let parsed: IpAddr = serde_json::from_str(json.as_str()).unwrap();
            assert_eq!(parsed, ip.to_std(), "ip={}", ip);
        }
    }

    #[test]
    fn invalid_input() {
        let test_cases: &[&str] = &[
            "\"\"",
            "\"256.0.0.1\"",
            "\"127.0.0.01\"",
            "\"[::1]\"",
            "\"fe80::1%1\"",
            "\"localhost\"",
            "2130706433",
        ];

        for json in test_cases {
            let result: Result<IPAddress, serde_json::Error> = serde_json::from_str(json);
            assert!(result.is_err(), "json={}", json);
        }
    }
}
