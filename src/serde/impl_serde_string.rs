/// Implements `Serialize` for an owned type that serializes as its `Display` string.
#[cfg(feature = "alloc")]
macro_rules! impl_serialize_display {
    ($ty:ident) => {
        impl ::serde::Serialize for crate::$ty {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.collect_str(self)
            }
        }
    };
}

/// Implements `Serialize` for a reference type that serializes as its `Display` string.
macro_rules! impl_serialize_display_ref {
    ($ty:ident) => {
        impl<'a> ::serde::Serialize for crate::$ty<'a> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                serializer.collect_str(self)
            }
        }
    };
}

/// Implements `Deserialize` for an owned type that parses from a string.
#[cfg(feature = "alloc")]
macro_rules! impl_deserialize_string {
    ($ty:ident, $expecting:literal) => {
        impl<'de> ::serde::Deserialize<'de> for crate::$ty {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                deserializer.deserialize_string(crate::serde::FromStringVisitor::new($expecting))
            }
        }
    };
}

/// Implements `Deserialize` for a reference type that borrows from the input string.
macro_rules! impl_deserialize_string_ref {
    ($ty:ident, $owned:ident, $expecting:literal) => {
        impl<'de: 'a, 'a> ::serde::Deserialize<'de> for crate::$ty<'a> {
            #[doc = concat!(
                "The string is borrowed from the input, so domain names must be lowercase and ",
                "must not contain escape sequences. Use [`",
                stringify!($owned),
                "`](crate::",
                stringify!($owned),
                ") for normalization or escaped input."
            )]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                deserializer.deserialize_str(crate::serde::TryFromStrVisitor::new($expecting))
            }
        }
    };
}

#[cfg(feature = "alloc")]
impl_serialize_display!(Authority);
impl_serialize_display_ref!(AuthorityRef);

#[cfg(feature = "alloc")]
impl ::serde::Serialize for crate::Domain {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        ::serde::Serialize::serialize(&self.to_ref(), serializer)
    }
}

impl<'a> ::serde::Serialize for crate::DomainRef<'a> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.name())
    }
}

#[cfg(feature = "alloc")]
impl_serialize_display!(Endpoint);
impl_serialize_display_ref!(EndpointRef);

#[cfg(feature = "alloc")]
impl ::serde::Serialize for crate::Host {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        ::serde::Serialize::serialize(&self.to_ref(), serializer)
    }
}

impl<'a> ::serde::Serialize for crate::HostRef<'a> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        match self {
            Self::Domain(domain) => serializer.serialize_str(domain.name()),
            Self::IPAddress(ip) => serializer.collect_str(ip),
        }
    }
}

#[cfg(feature = "alloc")]
impl_deserialize_string!(Authority, "an authority string");
impl_deserialize_string_ref!(AuthorityRef, Authority, "a borrowed authority string");

#[cfg(feature = "alloc")]
impl_deserialize_string!(Domain, "a domain string");
impl_deserialize_string_ref!(DomainRef, Domain, "a borrowed domain string");

#[cfg(feature = "alloc")]
impl_deserialize_string!(Endpoint, "an endpoint string");
impl_deserialize_string_ref!(EndpointRef, Endpoint, "a borrowed endpoint string");

#[cfg(feature = "alloc")]
impl_deserialize_string!(Host, "a host string");
impl_deserialize_string_ref!(HostRef, Host, "a borrowed host string");

#[cfg(test)]
mod tests {
    #[cfg(feature = "alloc")]
    use crate::serde::test_util::{assert_json, assert_postcard};
    #[cfg(feature = "alloc")]
    use crate::{Authority, Domain, Endpoint, Host};
    use crate::{AuthorityRef, DomainRef, EndpointRef, HostRef, IPv4Address, IPv6Address};

    #[cfg(feature = "alloc")]
    #[test]
    fn json() {
        assert_json(Domain::localhost(), "\"localhost\"");
        assert_json(Domain::example(), "\"example.com\"");
        assert_json(Domain::localhost().into_endpoint(80), "\"localhost:80\"");
        assert_json(Domain::localhost().into_host(), "\"localhost\"");
        assert_json(IPv4Address::LOCALHOST.to_host(), "\"127.0.0.1\"");
        assert_json(
            Domain::localhost().into_host().into_authority(80),
            "\"localhost:80\"",
        );
        assert_json(
            IPv6Address::LOCALHOST.to_host().into_authority(80),
            "\"[::1]:80\"",
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn postcard() {
        let bytes: Vec<u8> = assert_postcard(Domain::localhost());
        assert_eq!(bytes.len(), 10, "a length prefix plus the 9 name bytes");

        assert_postcard(Domain::example().into_endpoint(443));
        assert_postcard(Domain::example().into_host());
        assert_postcard(IPv4Address::LOCALHOST.to_host().into_authority(80));
    }

    #[test]
    fn borrowed_refs() {
        let json: &str = "\"localhost\"";
        let domain: DomainRef = serde_json::from_str(json).unwrap();
        assert_eq!(domain, DomainRef::LOCALHOST);
        assert_eq!(serde_json::to_string(&domain).unwrap(), json);

        let json: &str = "\"localhost:80\"";
        let endpoint: EndpointRef = serde_json::from_str(json).unwrap();
        assert_eq!(endpoint, EndpointRef::new(DomainRef::LOCALHOST, 80));
        assert_eq!(serde_json::to_string(&endpoint).unwrap(), json);

        let json: &str = "\"127.0.0.1\"";
        let host: HostRef = serde_json::from_str(json).unwrap();
        assert_eq!(host, IPv4Address::LOCALHOST.to_host_ref());
        assert_eq!(serde_json::to_string(&host).unwrap(), json);

        let json: &str = "\"[::1]:443\"";
        let authority: AuthorityRef = serde_json::from_str(json).unwrap();
        assert_eq!(
            authority,
            IPv6Address::LOCALHOST.to_host_ref().to_authority_ref(443)
        );
        assert_eq!(serde_json::to_string(&authority).unwrap(), json);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn mixed_case() {
        let domain: Domain = serde_json::from_str("\"LocalHost\"").unwrap();
        assert_eq!(domain, Domain::localhost());

        let authority: Authority = serde_json::from_str("\"LocalHost:80\"").unwrap();
        assert_eq!(
            authority,
            Domain::localhost().into_host().into_authority(80)
        );
    }

    #[test]
    fn mixed_case_refs() {
        assert!(serde_json::from_str::<DomainRef>("\"LocalHost\"").is_err());
        assert!(serde_json::from_str::<AuthorityRef>("\"LocalHost:80\"").is_err());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn escaped_input() {
        let json: &str = "\"local\\u0068ost\"";

        let domain: Domain = serde_json::from_str(json).unwrap();
        assert_eq!(domain, Domain::localhost());

        let host: Host = serde_json::from_str(json).unwrap();
        assert_eq!(host, Domain::localhost().into_host());
    }

    #[test]
    fn escaped_input_refs() {
        let json: &str = "\"local\\u0068ost\"";

        assert!(serde_json::from_str::<DomainRef>(json).is_err());
        assert!(serde_json::from_str::<HostRef>(json).is_err());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn invalid_input() {
        assert!(serde_json::from_str::<Domain>("\"Local!Host\"").is_err());
        assert!(serde_json::from_str::<Endpoint>("\"localhost\"").is_err());
        assert!(serde_json::from_str::<Authority>("\"::1:80\"").is_err());
        assert!(serde_json::from_str::<Domain>("42").is_err());
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn expecting_message() {
        let error: String = serde_json::from_str::<Domain>("42")
            .unwrap_err()
            .to_string();
        assert!(error.contains("a domain string"), "error={}", error);
    }

    #[test]
    fn expecting_message_refs() {
        let error: String = serde_json::from_str::<AuthorityRef>("42")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("a borrowed authority string"),
            "error={}",
            error
        );

        let error: String = serde_json::from_str::<DomainRef>("\"local\\u0068ost\"")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("expected a borrowed domain string"),
            "error={}",
            error
        );
    }

    #[test]
    fn postcard_refs() {
        let domain: DomainRef = DomainRef::EXAMPLE;
        let bytes: Vec<u8> = postcard::to_allocvec(&domain).unwrap();
        let parsed: DomainRef = postcard::from_bytes(bytes.as_slice()).unwrap();
        assert_eq!(parsed, domain);

        let endpoint: EndpointRef = EndpointRef::new(DomainRef::EXAMPLE, 443);
        let bytes: Vec<u8> = postcard::to_allocvec(&endpoint).unwrap();
        let parsed: EndpointRef = postcard::from_bytes(bytes.as_slice()).unwrap();
        assert_eq!(parsed, endpoint);

        let host: HostRef = DomainRef::EXAMPLE.to_host_ref();
        let bytes: Vec<u8> = postcard::to_allocvec(&host).unwrap();
        let parsed: HostRef = postcard::from_bytes(bytes.as_slice()).unwrap();
        assert_eq!(parsed, host);

        let host: HostRef = IPv6Address::LOCALHOST.to_host_ref();
        let bytes: Vec<u8> = postcard::to_allocvec(&host).unwrap();
        let parsed: HostRef = postcard::from_bytes(bytes.as_slice()).unwrap();
        assert_eq!(parsed, host);

        let authority: AuthorityRef = IPv6Address::LOCALHOST.to_host_ref().to_authority_ref(443);
        let bytes: Vec<u8> = postcard::to_allocvec(&authority).unwrap();
        let parsed: AuthorityRef = postcard::from_bytes(bytes.as_slice()).unwrap();
        assert_eq!(parsed, authority);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn postcard_refs_match_owned() {
        let domain: DomainRef = DomainRef::EXAMPLE;
        let bytes: Vec<u8> = postcard::to_allocvec(&domain).unwrap();
        assert_eq!(bytes, postcard::to_allocvec(&domain.to_domain()).unwrap());

        let endpoint: EndpointRef = EndpointRef::new(DomainRef::EXAMPLE, 443);
        let bytes: Vec<u8> = postcard::to_allocvec(&endpoint).unwrap();
        assert_eq!(
            bytes,
            postcard::to_allocvec(&endpoint.to_endpoint()).unwrap()
        );

        let host: HostRef = DomainRef::EXAMPLE.to_host_ref();
        let bytes: Vec<u8> = postcard::to_allocvec(&host).unwrap();
        assert_eq!(bytes, postcard::to_allocvec(&host.to_host()).unwrap());

        let host: HostRef = IPv6Address::LOCALHOST.to_host_ref();
        let bytes: Vec<u8> = postcard::to_allocvec(&host).unwrap();
        assert_eq!(bytes, postcard::to_allocvec(&host.to_host()).unwrap());

        let authority: AuthorityRef = IPv6Address::LOCALHOST.to_host_ref().to_authority_ref(443);
        let bytes: Vec<u8> = postcard::to_allocvec(&authority).unwrap();
        assert_eq!(
            bytes,
            postcard::to_allocvec(&authority.to_authority()).unwrap()
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn zone() {
        let json: &str = "\"[fe80::1%7]:80\"";

        let result: Result<Authority, serde_json::Error> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn zone_refs() {
        let json: &str = "\"[fe80::1%7]:80\"";

        let result: Result<AuthorityRef, serde_json::Error> = serde_json::from_str(json);
        assert!(result.is_err());
    }
}
