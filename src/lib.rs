#![doc = include_str!("../README.md")]
#![cfg_attr(feature = "serde", doc = include_str!("serde/WIRE_CONTRACT.md"))]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, doc(auto_cfg))]
#![cfg_attr(not(test), no_std)]
// The docs of the `Ref` types link to the owned types, which need the `alloc` feature.
#![cfg_attr(not(feature = "alloc"), allow(rustdoc::broken_intra_doc_links))]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

pub use authority::*;
pub use convert::*;
pub use domain::*;
pub use endpoint::*;
pub use host::*;
pub use ip::*;
pub use parse::*;
pub use socket::*;

mod authority;
mod convert;
mod domain;
mod endpoint;
mod host;
mod ip;
mod parse;
mod socket;

mod display;

#[cfg(feature = "std")]
mod resolve;

#[cfg(feature = "serde")]
mod serde;
