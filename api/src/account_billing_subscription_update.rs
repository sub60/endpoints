//! The `PATCH /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Changes an account's [`Subscription`] and returns the updated version.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Accepted, Ok, WithStatusOf};
use sub60_endpoints_common::{error, status};

use crate::{ChargeConfirmation, DeclinedCharge, PaidPlan, Subscription};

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
    /// The plan to switch to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<PaidPlan>,
    /// The new maximum number of bytes that the account can store beyond its
    /// plan's included storage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_overage_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, sub60_endpoints_common::Alternatives)]
pub enum Response {
    Updated(Ok<Json<Subscription>>),
    /// An upgrade's charge is waiting for the customer to confirm it.
    ConfirmationRequired(Accepted<Json<ChargeConfirmation>>),
}

#[derive(
    Debug,
    derive_more::Display,
    derive_more::From,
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
    #[display(
        "max_overage_bytes can't be set on a subscription without storage \
         overage"
    )]
    #[from(skip)]
    NoStorageOverage(status::BadRequest),
    /// The account is on its base plan, without a subscription.
    #[display("the account has no subscription")]
    #[from(skip)]
    NoSubscription(status::Conflict),
    /// The plan is set by hand, and accounts can't switch to it themselves.
    #[display("the plan isn't self-serve")]
    #[from(skip)]
    NotSelfServe(status::BadRequest),
    /// `max_overage_bytes` is larger than [`i64::MAX`].
    #[display("max_overage_bytes is larger than 2^63 - 1")]
    #[from(skip)]
    OverageTooLarge(status::BadRequest),
    /// The account has overdue invoices that have to be paid before its plan
    /// can change.
    #[display("the account has overdue invoices")]
    #[from(skip)]
    PastDue(status::Conflict),
    /// The charge was declined.
    #[display("the payment failed: {}", _0.reason)]
    PaymentFailed(DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::PATCH;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Response;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
