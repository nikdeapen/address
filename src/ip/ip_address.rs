use crate::{IPv4Address, IPv6Address};

/// Either an [IPv4Address] or an [IPv6Address].
///
/// # Examples
/// ```
/// use address::{IPAddress, IPv4Address, IPv6Address};
///
/// let ip: IPAddress = "127.0.0.1".parse().unwrap();
/// assert!(ip.is_v4());
/// assert_eq!(ip.to_v4(), Ok(IPv4Address::LOCALHOST));
///
/// let ip: IPAddress = "::1".parse().unwrap();
/// assert!(ip.is_v6());
/// assert_eq!(ip.to_v6(), Ok(IPv6Address::LOCALHOST));
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub enum IPAddress {
    /// An [IPv4Address].
    V4(IPv4Address),

    /// An [IPv6Address].
    V6(IPv6Address),
}

impl From<[u8; 4]> for IPAddress {
    fn from(address: [u8; 4]) -> Self {
        Self::from(IPv4Address::from(address))
    }
}

impl From<(u8, u8, u8, u8)> for IPAddress {
    fn from(tuple: (u8, u8, u8, u8)) -> Self {
        Self::from(IPv4Address::from(tuple))
    }
}

impl From<[u8; 16]> for IPAddress {
    fn from(address: [u8; 16]) -> Self {
        Self::from(IPv6Address::from(address))
    }
}

impl From<[u16; 8]> for IPAddress {
    fn from(segments: [u16; 8]) -> Self {
        Self::from(IPv6Address::from(segments))
    }
}

impl IPAddress {
    //! Properties

    /// Gets the address. `(V4: [a, b, c, d], V6: [a-high, a-low, ..., h-high, h-low])`
    #[must_use]
    pub const fn address(&self) -> &[u8] {
        match self {
            Self::V4(ip) => &ip.address,
            Self::V6(ip) => &ip.address,
        }
    }
}

impl IPAddress {
    //! Matching

    /// Checks if the address is an IPv4 address.
    #[must_use]
    pub const fn is_v4(self) -> bool {
        matches!(self, Self::V4(_))
    }

    /// Checks if the address is an IPv6 address.
    #[must_use]
    pub const fn is_v6(self) -> bool {
        matches!(self, Self::V6(_))
    }
}

impl IPAddress {
    //! Predicates

    /// Checks if the address is an unspecified address. `(0.0.0.0 or ::)`
    #[must_use]
    pub const fn is_unspecified(self) -> bool {
        match self {
            Self::V4(ip) => ip.is_unspecified(),
            Self::V6(ip) => ip.is_unspecified(),
        }
    }

    /// Checks if the address is a loopback address. `(127.0.0.0/8 or ::1)`
    ///
    /// An IPv4-mapped IPv6 address is not a loopback address; see [`Self::to_canonical`].
    #[must_use]
    pub const fn is_loopback(self) -> bool {
        match self {
            Self::V4(ip) => ip.is_loopback(),
            Self::V6(ip) => ip.is_loopback(),
        }
    }

    /// Checks if the address is a multicast address. `(224.0.0.0/4 or ff00::/8)`
    #[must_use]
    pub const fn is_multicast(self) -> bool {
        match self {
            Self::V4(ip) => ip.is_multicast(),
            Self::V6(ip) => ip.is_multicast(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{IPAddress, IPv4Address, IPv6Address};
    use std::net::IpAddr;

    #[test]
    fn construction() {
        let expected: IPAddress = IPAddress::V4(IPv4Address::LOCALHOST);

        let ip: IPAddress = [127, 0, 0, 1].into();
        assert_eq!(ip, expected);

        let ip: IPAddress = (127, 0, 0, 1).into();
        assert_eq!(ip, expected);

        let expected: IPAddress = IPAddress::V6(IPv6Address::LOCALHOST);

        let ip: IPAddress = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1].into();
        assert_eq!(ip, expected);

        let ip: IPAddress = [0, 0, 0, 0, 0, 0, 0, 1].into();
        assert_eq!(ip, expected);
    }

    #[test]
    fn properties() {
        let ip: IPAddress = IPv4Address::LOCALHOST.into();
        assert_eq!(ip.address(), &[127, 0, 0, 1]);

        let ip: IPAddress = IPv6Address::LOCALHOST.into();
        assert_eq!(
            ip.address(),
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }

    #[test]
    fn matching() {
        let ip: IPAddress = IPAddress::V4(IPv4Address::LOCALHOST);
        assert!(ip.is_v4());
        assert!(!ip.is_v6());

        let ip: IPAddress = IPAddress::V6(IPv6Address::LOCALHOST);
        assert!(!ip.is_v4());
        assert!(ip.is_v6());
    }

    #[test]
    fn predicates() {
        let test_cases: &[IPAddress] = &[
            IPv4Address::UNSPECIFIED.to_ip(),
            IPv4Address::LOCALHOST.to_ip(),
            IPv4Address::BROADCAST.to_ip(),
            IPv4Address::new([127, 255, 255, 255]).to_ip(),
            IPv4Address::new([224, 0, 0, 1]).to_ip(),
            IPv4Address::new([8, 8, 8, 8]).to_ip(),
            IPv6Address::UNSPECIFIED.to_ip(),
            IPv6Address::LOCALHOST.to_ip(),
            IPv6Address::from_segments([0xFF02, 0, 0, 0, 0, 0, 0, 1]).to_ip(),
            IPv6Address::from_segments([0x2001, 0xDB8, 0, 0, 0, 0, 0, 1]).to_ip(),
            IPv4Address::LOCALHOST.to_v6_mapped().to_ip(),
        ];

        for ip in test_cases {
            let std: IpAddr = ip.to_std();
            assert_eq!(ip.is_unspecified(), std.is_unspecified(), "ip={}", ip);
            assert_eq!(ip.is_loopback(), std.is_loopback(), "ip={}", ip);
            assert_eq!(ip.is_multicast(), std.is_multicast(), "ip={}", ip);
        }
    }
}
