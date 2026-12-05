pub(crate) use host_form::*;

mod host_form;

#[cfg(feature = "alloc")]
mod authority;
mod authority_ref;

#[cfg(feature = "idna")]
mod idna;
