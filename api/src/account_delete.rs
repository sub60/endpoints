//! The `DELETE /accounts/{account_id}` endpoint.
//!
//! Deletes an org account.

use http::Method;
use sub60_types::body::{Json, WithMessage};
use sub60_types::response::{NoContent, WithStatusOf};
use sub60_types::{error, status};

use crate::account_get;

pub type Path = account_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_types::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    /// The account is a personal one, which can only be deleted by deleting its
    /// user.
    #[display("a personal account can only be deleted by deleting its user")]
    #[from(skip)]
    PersonalAccount(status::Conflict),
    #[display("the account has a subscription")]
    #[from(skip)]
    ActiveSubscription(status::Conflict),
    #[display("the account has unpaid invoices")]
    #[from(skip)]
    UnpaidInvoices(status::Conflict),
    Internal(error::Internal),
}

impl sub60_types::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Head = Path;
    type Body = ();
    type Response = NoContent;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
