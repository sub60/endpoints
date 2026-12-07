//! The `POST /accounts/{account_id}/billing/subscription` endpoint.
//!
//! Subscribes an account to a paid plan.

use http::Method;
use sub60_endpoints_common::body::{Json, WithMessage};
use sub60_endpoints_common::response::{Accepted, Created, WithStatusOf};
use sub60_endpoints_common::{error, status};

use crate::{ChargeConfirmation, DeclinedCharge, PaidPlan, Subscription};

pub type Path = crate::account_billing_subscription_get::Path;

#[derive(Debug, Copy, Clone)]
pub struct Endpoint;

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[schemars(rename = "CreateSubscriptionRequest")]
pub struct Request {
    pub plan: PaidPlan,
}

#[derive(Debug, Clone, PartialEq, Eq, sub60_endpoints_common::Alternatives)]
pub enum Response {
    /// The account was subscribed and the first period was paid.
    Created(Created<Json<Subscription>>),

    /// The first period's charge is waiting for the customer to confirm it.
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
    #[display("the account already has a subscription")]
    #[from(skip)]
    AlreadySubscribed(status::Conflict),
    /// The plan is set by hand, and accounts can't switch to it themselves.
    #[display("the plan isn't self-serve")]
    #[from(skip)]
    NotSelfServe(status::BadRequest),
    /// The account has overdue invoices that have to be paid before it can
    /// subscribe again.
    #[display("the account has overdue invoices")]
    #[from(skip)]
    PastDue(status::Conflict),
    /// The charge was declined.
    #[display("the payment failed: {}", _0.reason)]
    PaymentFailed(DeclinedCharge),
    Internal(error::Internal),
}

impl sub60_endpoints_common::Endpoint for Endpoint {
    const METHOD: Method = Method::POST;

    type Head = Path;
    type Body = Json<Request>;
    type Response = Response;
    type Error = WithStatusOf<Json<WithMessage<Error>>>;
}
