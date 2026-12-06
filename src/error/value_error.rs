use crate::Error;
use core::fmt::{Debug, Display, Formatter};

/// An error parsing or converting an address that preserves the owned `value`.
///
/// # Examples
/// ```
/// use address::{Domain, Error, Host, ValueError};
///
/// let text: String = String::from("bad name");
/// let error: ValueError<String> = Domain::try_from(text).unwrap_err();
/// assert_eq!(error.error(), Error::InvalidDomain);
/// assert_eq!(error.into_value(), "bad name");
///
/// let host: Host = "example.com".parse().unwrap();
/// let error: ValueError<Host> = host.into_ip().unwrap_err();
/// assert_eq!(error.error(), Error::NotIPAddress);
/// assert_eq!(error.into_value().to_string(), "example.com");
/// ```
#[derive(Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub struct ValueError<T> {
    value: T,
    error: Error,
}

impl<T> ValueError<T> {
    //! Construction

    pub(crate) const fn new(value: T, error: Error) -> Self {
        Self { value, error }
    }
}

impl<T> ValueError<T> {
    //! Properties

    /// Gets the value that failed to parse or convert.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Gets the error.
    #[must_use]
    pub const fn error(&self) -> Error {
        self.error
    }
}

impl<T> ValueError<T> {
    //! Deconstruction

    /// Converts the error back into the value.
    #[must_use]
    pub fn into_value(self) -> T {
        self.value
    }
}

impl<T> From<ValueError<T>> for Error {
    fn from(error: ValueError<T>) -> Self {
        error.error
    }
}

impl<T> Display for ValueError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.error, f)
    }
}

impl<T: Debug> core::error::Error for ValueError<T> {}

#[cfg(test)]
mod tests {
    use crate::Error::{InvalidDomain, NotIPAddress};
    use crate::{Authority, Domain, Error, Host, SocketAddress, ValueError};

    fn invalid_domain() -> ValueError<String> {
        ValueError::new(String::from("bad name"), InvalidDomain)
    }

    fn not_ip() -> ValueError<Host> {
        ValueError::new(Domain::localhost().into_host(), NotIPAddress)
    }

    #[test]
    fn properties() {
        let error: ValueError<String> = invalid_domain();
        assert_eq!(error.value().as_str(), "bad name");
        assert_eq!(error.error(), InvalidDomain);

        let error: ValueError<Host> = not_ip();
        assert_eq!(*error.value(), Domain::localhost().into_host());
        assert_eq!(error.error(), NotIPAddress);
    }

    #[test]
    fn deconstruction() {
        let value: String = invalid_domain().into_value();
        assert_eq!(value, "bad name");

        let value: Host = not_ip().into_value();
        assert_eq!(value, Domain::localhost().into_host());

        let error: Error = invalid_domain().into();
        assert_eq!(error, InvalidDomain);

        let error: Error = not_ip().into();
        assert_eq!(error, NotIPAddress);
    }

    #[test]
    fn display() {
        let error: ValueError<String> = invalid_domain();
        assert_eq!(error.to_string(), "invalid domain");
        assert_eq!(format!("{error:>16}"), "  invalid domain");

        let error: ValueError<Host> = not_ip();
        assert_eq!(error.to_string(), "not an IP address");
        assert_eq!(format!("{error:>20}"), "   not an IP address");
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
