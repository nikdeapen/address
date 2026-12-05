/// Implements `FromStr` & `TryFrom<&str>` for an owned type, delegating to its byte-slice parser.
macro_rules! impl_parse {
    ($ty:ident) => {
        impl ::core::str::FromStr for crate::$ty {
            type Err = crate::ParseError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::parse(text.as_bytes())
            }
        }

        impl TryFrom<&str> for crate::$ty {
            type Error = crate::ParseError;

            fn try_from(text: &str) -> Result<Self, Self::Error> {
                Self::parse(text.as_bytes())
            }
        }
    };
}

/// Implements `TryFrom<String>` for an owned type, delegating to its string parser.
#[cfg(feature = "alloc")]
macro_rules! impl_parse_string {
    ($ty:ident) => {
        /// The `text` is returned unmodified in the error.
        impl TryFrom<::alloc::string::String> for crate::$ty {
            type Error = crate::InvalidAddressError<::alloc::string::String>;

            fn try_from(text: ::alloc::string::String) -> Result<Self, Self::Error> {
                Self::parse_string(text)
            }
        }
    };
}

/// Implements `TryFrom<&str>` for a reference type, delegating to its byte-slice parser.
macro_rules! impl_parse_ref {
    ($ty:ident) => {
        impl<'a> TryFrom<&'a str> for crate::$ty<'a> {
            type Error = crate::ParseError;

            fn try_from(text: &'a str) -> Result<Self, Self::Error> {
                Self::parse(text.as_bytes())
            }
        }
    };
}

pub(crate) use impl_parse;
pub(crate) use impl_parse_ref;
#[cfg(feature = "alloc")]
pub(crate) use impl_parse_string;
