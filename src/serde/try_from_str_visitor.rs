use core::fmt::{Display, Formatter};
use core::marker::PhantomData;
use serde::de::{Error, Unexpected, Visitor};

/// A serde visitor that parses a borrowed string with `TryFrom<&str>`.
pub(in crate::serde) struct TryFromStrVisitor<'de, T> {
    expecting: &'static str,
    phantom: PhantomData<fn(&'de str) -> T>,
}

impl<'de, T> TryFromStrVisitor<'de, T> {
    //! Construction

    /// Creates a new visitor with the `expecting` message.
    pub(in crate::serde) const fn new(expecting: &'static str) -> Self {
        Self {
            expecting,
            phantom: PhantomData,
        }
    }
}

impl<'de, T> Visitor<'de> for TryFromStrVisitor<'de, T>
where
    T: TryFrom<&'de str>,
    T::Error: Display,
{
    type Value = T;

    fn expecting(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.expecting)
    }

    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        T::try_from(v).map_err(E::custom)
    }

    fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
    where
        E: Error,
    {
        match core::str::from_utf8(v) {
            Ok(s) => self.visit_borrowed_str(s),
            Err(_) => Err(E::invalid_value(Unexpected::Bytes(v), &self)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::DomainRef;
    use crate::serde::TryFromStrVisitor;
    use serde::Deserializer;
    use serde::de::value::{BorrowedBytesDeserializer, Error as ValueError};

    #[test]
    fn visit_borrowed_bytes() {
        let visitor: TryFromStrVisitor<DomainRef> =
            TryFromStrVisitor::new("a borrowed domain string");
        let deserializer: BorrowedBytesDeserializer<ValueError> =
            BorrowedBytesDeserializer::new(b"localhost");
        assert_eq!(
            deserializer.deserialize_str(visitor).unwrap(),
            DomainRef::LOCALHOST
        );

        let visitor: TryFromStrVisitor<DomainRef> =
            TryFromStrVisitor::new("a borrowed domain string");
        let deserializer: BorrowedBytesDeserializer<ValueError> =
            BorrowedBytesDeserializer::new(b"\xFF");
        assert!(deserializer.deserialize_str(visitor).is_err());
    }
}
