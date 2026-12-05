/// An IPv6 address. `(a:b:c:d:e:f:g:h)`
///
/// # Examples
/// ```
/// use address::IPv6Address;
///
/// let ip: IPv6Address = "::1".parse().unwrap();
/// assert_eq!(ip, IPv6Address::LOCALHOST);
/// assert_eq!(ip.segments(), [0, 0, 0, 0, 0, 0, 0, 1]);
/// assert_eq!(ip.to_string(), "::1");
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
pub struct IPv6Address {
    pub(super) address: [u8; 16],
}

impl IPv6Address {
    //! Special Addresses

    /// The unspecified address. `(::)`
    pub const UNSPECIFIED: Self = Self::from_segments([0, 0, 0, 0, 0, 0, 0, 0]);

    /// The localhost address. `(::1)`
    pub const LOCALHOST: Self = Self::from_segments([0, 0, 0, 0, 0, 0, 0, 1]);
}

impl IPv6Address {
    //! Construction

    /// Creates a new [IPv6Address]. `[a-high, a-low, b-high, b-low, ..., h-high, h-low]`
    pub const fn new(address: [u8; 16]) -> Self {
        Self { address }
    }

    /// Creates an [IPv6Address] from the `segments`. `[a, b, c, d, e, f, g, h]`
    pub const fn from_segments(segments: [u16; 8]) -> Self {
        Self {
            address: [
                (segments[0] >> 8) as u8,
                segments[0] as u8,
                (segments[1] >> 8) as u8,
                segments[1] as u8,
                (segments[2] >> 8) as u8,
                segments[2] as u8,
                (segments[3] >> 8) as u8,
                segments[3] as u8,
                (segments[4] >> 8) as u8,
                segments[4] as u8,
                (segments[5] >> 8) as u8,
                segments[5] as u8,
                (segments[6] >> 8) as u8,
                segments[6] as u8,
                (segments[7] >> 8) as u8,
                segments[7] as u8,
            ],
        }
    }
}

impl From<[u8; 16]> for IPv6Address {
    fn from(address: [u8; 16]) -> Self {
        Self::new(address)
    }
}

impl From<[u16; 8]> for IPv6Address {
    fn from(segments: [u16; 8]) -> Self {
        Self::from_segments(segments)
    }
}

/// The `value` is treated as big-endian. (`0x1` -> `::1`)
impl From<u128> for IPv6Address {
    fn from(value: u128) -> Self {
        Self::new(value.to_be_bytes())
    }
}

impl From<IPv6Address> for [u8; 16] {
    fn from(ip: IPv6Address) -> Self {
        ip.address()
    }
}

impl From<IPv6Address> for [u16; 8] {
    fn from(ip: IPv6Address) -> Self {
        ip.segments()
    }
}

/// The `ip` is converted to big-endian. (`::1` -> `0x1`)
impl From<IPv6Address> for u128 {
    fn from(ip: IPv6Address) -> Self {
        Self::from_be_bytes(ip.address())
    }
}

impl IPv6Address {
    //! Properties

    /// Gets the address. `[a-high, a-low, b-high, b-low, ..., h-high, h-low]`
    #[must_use]
    pub const fn address(self) -> [u8; 16] {
        self.address
    }

    /// Gets the segments. `[a, b, c, d, e, f, g, h]`
    #[must_use]
    pub const fn segments(self) -> [u16; 8] {
        [
            ((self.address[0] as u16) << 8) | (self.address[1] as u16),
            ((self.address[2] as u16) << 8) | (self.address[3] as u16),
            ((self.address[4] as u16) << 8) | (self.address[5] as u16),
            ((self.address[6] as u16) << 8) | (self.address[7] as u16),
            ((self.address[8] as u16) << 8) | (self.address[9] as u16),
            ((self.address[10] as u16) << 8) | (self.address[11] as u16),
            ((self.address[12] as u16) << 8) | (self.address[13] as u16),
            ((self.address[14] as u16) << 8) | (self.address[15] as u16),
        ]
    }
}

impl IPv6Address {
    //! Predicates

    /// Checks if the address is the unspecified address. `(::)`
    #[must_use]
    pub const fn is_unspecified(self) -> bool {
        u128::from_be_bytes(self.address) == 0
    }

    /// Checks if the address is the loopback address. `(::1)`
    #[must_use]
    pub const fn is_loopback(self) -> bool {
        u128::from_be_bytes(self.address) == 1
    }

    /// Checks if the address is a unique local address. `(fc00::/7)`
    #[must_use]
    pub const fn is_unique_local(self) -> bool {
        matches!(self.address, [0xFC..=0xFD, ..])
    }

    /// Checks if the address is a unicast link-local address. `(fe80::/10)`
    #[must_use]
    pub const fn is_unicast_link_local(self) -> bool {
        matches!(self.address, [0xFE, 0x80..=0xBF, ..])
    }

    /// Checks if the address is a multicast address. `(ff00::/8)`
    #[must_use]
    pub const fn is_multicast(self) -> bool {
        matches!(self.address, [0xFF, ..])
    }
}

#[cfg(test)]
mod tests {
    use crate::IPv6Address;
    use std::net::Ipv6Addr;

    #[test]
    fn default() {
        assert_eq!(IPv6Address::default(), IPv6Address::UNSPECIFIED);
    }

    #[test]
    fn specials() {
        assert_eq!(
            IPv6Address::UNSPECIFIED.address,
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            IPv6Address::LOCALHOST.address,
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
        );
    }

    #[test]
    fn construction() {
        let address: [u8; 16] = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB,
            0xCD, 0xEF,
        ];
        let segments: [u16; 8] = [
            0x0123, 0x4567, 0x89AB, 0xCDEF, 0x0123, 0x4567, 0x89AB, 0xCDEF,
        ];
        let value: u128 = 0x0123456789ABCDEF0123456789ABCDEF;

        let ip: IPv6Address = IPv6Address::new(address);
        assert_eq!(ip.address, address);

        assert_eq!(ip, IPv6Address::from_segments(segments));
        assert_eq!(ip, IPv6Address::from(address));
        assert_eq!(ip, IPv6Address::from(segments));
        assert_eq!(ip, IPv6Address::from(value));
    }

    #[test]
    fn deconstruction() {
        let address: [u8; 16] = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB,
            0xCD, 0xEF,
        ];
        let segments: [u16; 8] = [
            0x0123, 0x4567, 0x89AB, 0xCDEF, 0x0123, 0x4567, 0x89AB, 0xCDEF,
        ];
        let value: u128 = 0x0123456789ABCDEF0123456789ABCDEF;

        let ip: IPv6Address = IPv6Address::new(address);

        let result: [u8; 16] = ip.into();
        assert_eq!(result, address);

        let result: [u16; 8] = ip.into();
        assert_eq!(result, segments);

        let result: u128 = ip.into();
        assert_eq!(result, value);
    }

    #[test]
    fn properties() {
        let address: [u8; 16] = [
            0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x01, 0x23, 0x45, 0x67, 0x89, 0xAB,
            0xCD, 0xEF,
        ];
        let segments: [u16; 8] = [
            0x0123, 0x4567, 0x89AB, 0xCDEF, 0x0123, 0x4567, 0x89AB, 0xCDEF,
        ];

        let ip: IPv6Address = IPv6Address::new(address);
        assert_eq!(ip.address(), address);
        assert_eq!(ip.segments(), segments);
    }

    #[test]
    fn predicates() {
        let test_cases: &[[u16; 8]] = &[
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 0, 2],
            [1, 0, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0xFFFF, 0x7F00, 1],
            [0x2001, 0xDB8, 0, 0, 0, 0, 0, 1],
            [0xFBFF, 0xFFFF, 0, 0, 0, 0, 0, 1],
            [0xFC00, 0, 0, 0, 0, 0, 0, 0],
            [0xFDFF, 0xFFFF, 0, 0, 0, 0, 0, 1],
            [0xFE00, 0, 0, 0, 0, 0, 0, 0],
            [0xFE7F, 0xFFFF, 0, 0, 0, 0, 0, 1],
            [0xFE80, 0, 0, 0, 0, 0, 0, 0],
            [0xFEBF, 0xFFFF, 0, 0, 0, 0, 0, 1],
            [0xFEC0, 0, 0, 0, 0, 0, 0, 0],
            [0xFEFF, 0xFFFF, 0, 0, 0, 0, 0, 1],
            [0xFF00, 0, 0, 0, 0, 0, 0, 0],
            [0xFF02, 0, 0, 0, 0, 0, 0, 1],
            [0xFFFF; 8],
        ];

        for segments in test_cases {
            let ip: IPv6Address = IPv6Address::from_segments(*segments);
            let std: Ipv6Addr = ip.to_std();
            assert_eq!(ip.is_unspecified(), std.is_unspecified(), "ip={}", ip);
            assert_eq!(ip.is_loopback(), std.is_loopback(), "ip={}", ip);
            assert_eq!(ip.is_unique_local(), std.is_unique_local(), "ip={}", ip);
            assert_eq!(
                ip.is_unicast_link_local(),
                std.is_unicast_link_local(),
                "ip={}",
                ip
            );
            assert_eq!(ip.is_multicast(), std.is_multicast(), "ip={}", ip);
        }
    }
}
