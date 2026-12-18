//! The `DELETE /accounts/{account_id}` endpoint.
//!
//! Deletes an org account.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};

use crate::account_get;

pub type Path = account_get::Path;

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
    #[display("a personal account can only be deleted by deleting its user")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    PersonalAccount,
    #[display("the account has a subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    ActiveSubscription,
    #[display("the account has unpaid invoices")]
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
