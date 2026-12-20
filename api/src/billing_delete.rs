//! The `DELETE /billing/{billing_id}` endpoint.
//!
//! Deletes a billing profile once it no longer pays for any accounts and has no
//! active subscription or unpaid invoices.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};

pub type Path = crate::billing_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    #[display("accounts are still billed to this profile")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    AccountsAttached,
    #[display("the billing profile has a subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    ActiveSubscription,
    #[display("the billing profile has unpaid invoices")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    UnpaidInvoices,
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
