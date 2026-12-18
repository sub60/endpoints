#![cfg_attr(doctest, doc = include_str!("../tests/status.md"))]

pub use sub60_endpoint_macros::Status;

use crate::{Body, WithStatuses};

/// Assigns an HTTP status to a body or to each of its alternatives.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no response status",
    note = "specify #[status(...)] on the variant or delegate to a type that \
            implements Status"
)]
pub trait Status: Body<Repr: WithStatuses<Self::Codes>> {
    type Codes;

    fn statuses() -> Self::Codes;
}
