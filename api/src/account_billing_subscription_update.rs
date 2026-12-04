//! The `PATCH /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Changes an account's [`Subscription`] and returns the updated version.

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
    Clone,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[schemars(rename = "UpdateSubscriptionRequest")]
pub struct Request {
    /// The new maximum number of bytes that the account can store beyond its
    /// plan's included storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_overage_bytes: Option<u64>,
}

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
    /// The account is on its base plan, without a subscription.
    #[display("the account has no subscription")]
    NoSubscription(status::Conflict),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Path = Path;
    type Request = Json<Request>;
    type Response = Ok<Json<Subscription>>;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
