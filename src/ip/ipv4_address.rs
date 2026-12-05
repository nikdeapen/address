/// An IPv4 address. `(a.b.c.d)`
///
/// # Examples
/// ```
/// use address::IPv4Address;
///
/// let ip: IPv4Address = "127.0.0.1".parse().unwrap();
/// assert_eq!(ip, IPv4Address::LOCALHOST);
/// assert_eq!(ip.address(), [127, 0, 0, 1]);
/// assert_eq!(ip.to_string(), "127.0.0.1");
/// ```
#[must_use]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
pub struct IPv4Address {
    pub(super) address: [u8; 4],
}

impl IPv4Address {
    //! Special Addresses

    /// The unspecified address. `(0.0.0.0)`
    pub const UNSPECIFIED: Self = Self::new([0, 0, 0, 0]);

    /// The localhost address. `(127.0.0.1)`
    pub const LOCALHOST: Self = Self::new([127, 0, 0, 1]);

    /// The broadcast address. `(255.255.255.255)`
    pub const BROADCAST: Self = Self::new([255, 255, 255, 255]);
}

impl IPv4Address {
    //! Construction

    /// Creates a new [IPv4Address]. `[a, b, c, d]`
    pub const fn new(address: [u8; 4]) -> Self {
        Self { address }
    }
}

impl From<[u8; 4]> for IPv4Address {
    fn from(address: [u8; 4]) -> Self {
        Self::new(address)
    }
}

impl From<(u8, u8, u8, u8)> for IPv4Address {
    fn from(tuple: (u8, u8, u8, u8)) -> Self {
        Self::new([tuple.0, tuple.1, tuple.2, tuple.3])
    }
}

/// The `value` is treated as big-endian. (`0x7F000001` -> `127.0.0.1`)
impl From<u32> for IPv4Address {
    fn from(value: u32) -> Self {
        Self::new(value.to_be_bytes())
    }
}

impl From<IPv4Address> for [u8; 4] {
    fn from(ip: IPv4Address) -> Self {
        ip.address()
    }
}

impl From<IPv4Address> for (u8, u8, u8, u8) {
    fn from(ip: IPv4Address) -> Self {
        ip.bytes()
    }
}

/// The `ip` is converted to big-endian. (`127.0.0.1` -> `0x7F000001`)
impl From<IPv4Address> for u32 {
    fn from(ip: IPv4Address) -> Self {
        Self::from_be_bytes(ip.address())
    }
}

impl IPv4Address {
    //! Properties

    /// Gets the address. `[a, b, c, d]`
    #[must_use]
    pub const fn address(self) -> [u8; 4] {
        self.address
    }

    /// Gets the bytes. `(a, b, c, d)`
    #[must_use]
    pub const fn bytes(self) -> (u8, u8, u8, u8) {
        (
            self.address[0],
            self.address[1],
            self.address[2],
            self.address[3],
        )
    }
}

impl IPv4Address {
    //! Predicates

    /// Checks if the address is the unspecified address. `(0.0.0.0)`
    #[must_use]
    pub const fn is_unspecified(self) -> bool {
        matches!(self.address, [0, 0, 0, 0])
    }

    /// Checks if the address is a loopback address. `(127.0.0.0/8)`
    #[must_use]
    pub const fn is_loopback(self) -> bool {
        matches!(self.address, [127, ..])
    }

    /// Checks if the address is a private address.
    ///
    /// # Notes
    /// - The private ranges are `10.0.0.0/8`, `172.16.0.0/12` & `192.168.0.0/16`.
    ///     - See [RFC 1918](https://www.rfc-editor.org/rfc/rfc1918#section-3).
    #[must_use]
    pub const fn is_private(self) -> bool {
        matches!(self.address, [10, ..] | [172, 16..=31, ..] | [192, 168, ..])
    }

    /// Checks if the address is a link-local address. `(169.254.0.0/16)`
    #[must_use]
    pub const fn is_link_local(self) -> bool {
        matches!(self.address, [169, 254, ..])
    }

    /// Checks if the address is a multicast address. `(224.0.0.0/4)`
    #[must_use]
    pub const fn is_multicast(self) -> bool {
        matches!(self.address, [224..=239, ..])
    }

    /// Checks if the address is the broadcast address. `(255.255.255.255)`
    #[must_use]
    pub const fn is_broadcast(self) -> bool {
        matches!(self.address, [255, 255, 255, 255])
    }

    /// Checks if the address is a documentation address.
    ///
    /// # Notes
    /// - The documentation ranges are `192.0.2.0/24`, `198.51.100.0/24` & `203.0.113.0/24`.
    ///     - See [RFC 5737](https://www.rfc-editor.org/rfc/rfc5737#section-3).
    #[must_use]
    pub const fn is_documentation(self) -> bool {
        matches!(
            self.address,
            [192, 0, 2, _] | [198, 51, 100, _] | [203, 0, 113, _]
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::IPv4Address;
    use std::net::Ipv4Addr;

    #[test]
    fn default() {
        assert_eq!(IPv4Address::default(), IPv4Address::UNSPECIFIED);
    }

    #[test]
    fn specials() {
        assert_eq!(IPv4Address::UNSPECIFIED.address, [0, 0, 0, 0]);
        assert_eq!(IPv4Address::LOCALHOST.address, [127, 0, 0, 1]);
        assert_eq!(IPv4Address::BROADCAST.address, [255, 255, 255, 255]);
    }

    #[test]
    fn construction() {
        let address: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
        let bytes: (u8, u8, u8, u8) = (0x12, 0x34, 0x56, 0x78);
        let value: u32 = 0x12345678;

        let ip: IPv4Address = IPv4Address::new(address);
        assert_eq!(ip.address, address);

        assert_eq!(ip, IPv4Address::from(address));
        assert_eq!(ip, IPv4Address::from(bytes));
        assert_eq!(ip, IPv4Address::from(value));
    }

    #[test]
    fn deconstruction() {
        let address: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
        let bytes: (u8, u8, u8, u8) = (0x12, 0x34, 0x56, 0x78);
        let value: u32 = 0x12345678;

        let ip: IPv4Address = IPv4Address::new(address);

        let result: [u8; 4] = ip.into();
        assert_eq!(result, address);

        let result: (u8, u8, u8, u8) = ip.into();
        assert_eq!(result, bytes);

        let result: u32 = ip.into();
        assert_eq!(result, value);
    }

    #[test]
    fn properties() {
        let ip: IPv4Address = IPv4Address::LOCALHOST;
        assert_eq!(ip.address(), [127, 0, 0, 1]);
        assert_eq!(ip.bytes(), (127, 0, 0, 1));
    }

    #[test]
    fn predicates() {
        let test_cases: &[[u8; 4]] = &[
            [0, 0, 0, 0],
            [0, 0, 0, 1],
            [8, 8, 8, 8],
            [9, 255, 255, 255],
            [10, 0, 0, 0],
            [10, 255, 255, 255],
            [11, 0, 0, 0],
            [126, 255, 255, 255],
            [127, 0, 0, 0],
            [127, 0, 0, 1],
            [127, 255, 255, 255],
            [128, 0, 0, 0],
            [169, 253, 255, 255],
            [169, 254, 0, 0],
            [169, 254, 255, 255],
            [169, 255, 0, 0],
            [172, 15, 255, 255],
            [172, 16, 0, 0],
            [172, 31, 255, 255],
            [172, 32, 0, 0],
            [192, 0, 1, 255],
            [192, 0, 2, 0],
            [192, 0, 2, 255],
            [192, 0, 3, 0],
            [192, 167, 255, 255],
            [192, 168, 0, 0],
            [192, 168, 255, 255],
            [192, 169, 0, 0],
            [198, 51, 99, 255],
            [198, 51, 100, 0],
            [198, 51, 101, 0],
            [203, 0, 112, 255],
            [203, 0, 113, 255],
            [203, 0, 114, 0],
            [223, 255, 255, 255],
            [224, 0, 0, 0],
            [239, 255, 255, 255],
            [240, 0, 0, 0],
            [255, 255, 255, 254],
            [255, 255, 255, 255],
        ];

        for address in test_cases {
            let ip: IPv4Address = IPv4Address::new(*address);
            let std: Ipv4Addr = ip.to_std();
            assert_eq!(ip.is_unspecified(), std.is_unspecified(), "ip={}", ip);
            assert_eq!(ip.is_loopback(), std.is_loopback(), "ip={}", ip);
            assert_eq!(ip.is_private(), std.is_private(), "ip={}", ip);
            assert_eq!(ip.is_link_local(), std.is_link_local(), "ip={}", ip);
            assert_eq!(ip.is_multicast(), std.is_multicast(), "ip={}", ip);
            assert_eq!(ip.is_broadcast(), std.is_broadcast(), "ip={}", ip);
            assert_eq!(ip.is_documentation(), std.is_documentation(), "ip={}", ip);
        }
    }
}
