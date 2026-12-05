#[cfg(feature = "alloc")]
pub use invalid_address_error::*;
pub use parse_error::*;

#[cfg(feature = "alloc")]
mod invalid_address_error;
mod parse_error;

pub(crate) use authority::*;
pub(crate) use domain::*;
pub(crate) use impl_parse::*;
pub(crate) use parse_digits::*;
pub(crate) use parse_port::*;

mod authority;
mod domain;
mod impl_parse;
mod parse_digits;
mod parse_port;

mod endpoint;
mod host;
mod ip;
mod socket;
