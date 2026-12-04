//! The `DELETE /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Ends an account's [`Subscription`] after the end of the current billing
//! cycle.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Ok, WithStatusOf};
use sub60_endpoints_common::{error, status};

use crate::Subscription;

pub type Path = crate::account_billing_subscription_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    derive_more::Display,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    sub60_endpoints_common::Statuses,
)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Error {
    Unauthorized(error::Unauthorized),
    Forbidden(error::Forbidden),
    NotFound(error::NotFound),
    #[display("the account has no subscription")]
    NoSubscription(status::Conflict),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::DELETE;

    type Path = Path;
    type Request = ();
    type Response = Ok<Json<Subscription>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
