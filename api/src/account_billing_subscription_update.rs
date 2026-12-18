//! The `PATCH /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Changes an account's [`Subscription`] and returns the updated version.

use http::{Method, StatusCode};
use sub60_endpoint::error;
use sub60_endpoint::format::{Json, JsonError};
use sub60_types::PaidPlan;

use crate::account_billing_subscription_get::Subscription;
use crate::invoice_pay::ChargeConfirmation;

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
    sub60_endpoint::Body,
)]
#[body(Json)]
#[schemars(rename = "UpdateSubscriptionRequest")]
pub struct Request {
    /// The plan to switch to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<PaidPlan>,
    /// The new maximum number of bytes that the account can store beyond its
    /// plan's included storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_overage_bytes: Option<u64>,
}

#[derive(
    Debug, Clone, PartialEq, Eq, sub60_endpoint::Body, sub60_endpoint::Status,
)]
#[body(Json)]
pub enum Response {
    #[status(StatusCode::OK)]
    Updated(Subscription),
    /// An upgrade's charge is waiting for the customer to confirm it.
    #[status(StatusCode::ACCEPTED)]
    ConfirmationRequired(ChargeConfirmation),
}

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
    #[display(
        "max_overage_bytes can't be set on a subscription without storage \
         overage"
    )]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NoStorageOverage,
    /// The account is on its base plan, without a subscription.
    #[display("the account has no subscription")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    NoSubscription,
    /// The plan is set by hand, and accounts can't switch to it themselves.
    #[display("the plan isn't self-serve")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    NotSelfServe,
    /// `max_overage_bytes` is larger than [`i64::MAX`].
    #[display("max_overage_bytes is larger than 2^63 - 1")]
    #[body(JsonError)]
    #[status(StatusCode::BAD_REQUEST)]
    OverageTooLarge,
    /// The account has overdue invoices that have to be paid before its plan
    /// can change.
    #[display("the account has overdue invoices")]
    #[body(JsonError)]
    #[status(StatusCode::CONFLICT)]
    PastDue,
    /// The charge was declined.
    PaymentFailed(error::DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_endpoint::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Request;
    type Response = Result<Response, Error>;
}
