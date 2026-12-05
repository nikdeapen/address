use crate::ConversionError;
use core::fmt::{Debug, Display, Formatter};

/// An error converting an address that preserves the owned `value`.
///
/// # Examples
/// ```
/// use address::{ConversionError, Host, InvalidConversionError};
///
/// let host: Host = "example.com".parse().unwrap();
/// let error: InvalidConversionError<Host> = host.into_ip().unwrap_err();
/// assert_eq!(error.error(), ConversionError::NotIPAddress);
/// assert_eq!(error.into_value().to_string(), "example.com");
/// ```
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct InvalidConversionError<T> {
    value: T,
    error: ConversionError,
}

impl<T> InvalidConversionError<T> {
    //! Construction

    /// Creates a new [InvalidConversionError].
    pub(crate) const fn new(value: T, error: ConversionError) -> Self {
        Self { value, error }
    }
}

impl<T> InvalidConversionError<T> {
    //! Properties

    /// Gets the unconverted address value.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Gets the conversion error.
    #[must_use]
    pub const fn error(&self) -> ConversionError {
        self.error
    }
}

impl<T> InvalidConversionError<T> {
    //! Deconstruction

    /// Converts the error back into the value.
    #[must_use]
    pub fn into_value(self) -> T {
        self.value
    }
}

impl<T> From<InvalidConversionError<T>> for ConversionError {
    fn from(error: InvalidConversionError<T>) -> Self {
        error.error
    }
}

impl<T> Display for InvalidConversionError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.error, f)
    }
}

impl<T: Debug> core::error::Error for InvalidConversionError<T> {}

#[cfg(test)]
mod tests {
    use crate::ConversionError::NotIPAddress;
    use crate::{Authority, ConversionError, Domain, Host, InvalidConversionError, SocketAddress};

    fn not_ip() -> InvalidConversionError<Host> {
        InvalidConversionError::new(Domain::localhost().into_host(), NotIPAddress)
    }

    #[test]
    fn properties() {
        let error: InvalidConversionError<Host> = not_ip();
        assert_eq!(*error.value(), Domain::localhost().into_host());
        assert_eq!(error.error(), NotIPAddress);
    }

    #[test]
    fn deconstruction() {
        let value: Host = not_ip().into_value();
        assert_eq!(value, Domain::localhost().into_host());

        let error: ConversionError = not_ip().into();
        assert_eq!(error, NotIPAddress);
    }

    #[test]
    fn display() {
        let error: InvalidConversionError<Host> = not_ip();
        assert_eq!(error.to_string(), "not an IP address");
        assert_eq!(format!("{:>20}", error), "   not an IP address");
    }

    #[test]
    fn std_error() {
        let error: Box<dyn std::error::Error> = Box::new(not_ip());
        assert_eq!(error.to_string(), "not an IP address");
        assert!(error.source().is_none());
    }

    #[test]
    fn question_mark() {
        fn socket(text: &str) -> Result<SocketAddress, Box<dyn std::error::Error>> {
            let authority: Authority = text.parse()?;
            Ok(authority.into_socket()?)
        }

        assert_eq!(socket("127.0.0.1:80").unwrap().to_string(), "127.0.0.1:80");

        let error: Box<dyn std::error::Error> = socket("localhost:80").unwrap_err();
        assert_eq!(error.to_string(), "not a socket address");
    }
}
