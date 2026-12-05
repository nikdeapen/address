pub(crate) use name_class::*;

mod name_class;

#[cfg(feature = "alloc")]
mod domain;
mod domain_ref;
#[cfg(feature = "alloc")]
mod validation;
mod validation_ref;

#[cfg(feature = "idna")]
mod idna;
