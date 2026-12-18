//! The `DELETE /users/{user_id}` endpoint.
//!
//! Deletes a user, along with their personal account and its caches.

use http::{Method, StatusCode};
use sub60_endpoint::format::JsonError;
use sub60_endpoint::{NoContent, error};
use sub60_types::AccountSummary;

use crate::user_get;

pub type Path = user_get::Path;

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
    /// The user is the only owner of some org accounts. Deleting the user would
    /// leave those accounts without an owner.
    LastOwner(OwnedAccounts),
    #[display("the user's personal account has a subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    ActiveSubscription,
    #[display("the user's personal account has unpaid invoices")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    UnpaidInvoices,
    Internal(error::Internal),
}

/// The org accounts a user is the only owner of.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoint::Body,
    sub60_endpoint::Status,
)]
#[body(JsonError, name = "last_owner")]
#[display("the user is the only owner of {} org accounts", accounts.len())]
#[status(StatusCode::CONFLICT)]
pub struct OwnedAccounts {
    pub accounts: Vec<AccountSummary>,
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = Result<NoContent, Error>;
}
